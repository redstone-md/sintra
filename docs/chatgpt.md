# ChatGPT (Codex) account

A ChatGPT Plus or Pro subscription can serve as an LLM provider instead of an
API key. Sintra signs in the way the official Codex CLI does and sends requests
to the Codex backend; usage counts against the plan's Codex limits.

## Sign in

On the machine that runs Sintra, next to `sintra.toml`:

```sh
sintra auth login chatgpt            # device code: works on a headless Pi or server
sintra auth login chatgpt --browser  # browser on this machine
sintra auth status
sintra auth logout chatgpt
sintra auth import-codex             # reuse ~/.codex/auth.json of the Codex CLI
```

- **Device code** (default): Sintra prints `https://auth.openai.com/codex/device`
  and a one-time code. Open the page on any device, sign in and enter the code
  within 15 minutes. Device-code sign-in may have to be enabled in the ChatGPT
  security settings first.
- **Browser** (`--browser`): Sintra prints an authorize URL and waits for the
  redirect on `http://localhost:1455/auth/callback`. If the browser runs on
  another machine, the redirect page fails to load; paste its address into
  the terminal instead.
- **Dashboard:** Settings → Providers → add the "ChatGPT (Codex) account"
  preset → "Sign in with ChatGPT" shows the link and the code, then the signed-in
  email and plan with a Sign out button.
- **Import:** reads `$CODEX_HOME/auth.json` or `~/.codex/auth.json`. Refresh
  tokens are single-use, so after one program refreshes them the other may have
  to sign in again. A Codex CLI that keeps its tokens in the system keyring has
  none in the file.

Then add the provider (the dashboard preset does this):

```toml
[[llm.providers]]
name = "chatgpt"
preset = "chatgpt"
kind = "chatgpt"
base_url = "https://chatgpt.com/backend-api/codex"
model = "gpt-6.2-sol"
```

## Tokens

The access token, refresh token, expiry, account id, email and plan are kept in
`chatgpt-auth.json` beside `sintra.toml`, mode 0600, never in `sintra.toml` and
never returned by the API or written to logs. The file is read on every
request, so a sign-in from the CLI applies to a running `sintra serve` at once.
The access token is refreshed five minutes before it expires and after an
HTTP 401; concurrent turns wait for one refresh, because a refresh token works
only once. When the refresh token is rejected, the provider reports
`misconfigured` and the chain moves on until someone signs in again.

## Protocol

Values are taken from openai/codex (`codex-rs/login`, `codex-rs/core`,
`codex-rs/codex-api`) as of December 2026.

| | Value |
|---|---|
| Issuer | `https://auth.openai.com` |
| Client id | `app_EMoamEEZ73f0CkXaXp7hrann` (the Codex CLI's public client) |
| Browser flow | PKCE S256, `/oauth/authorize`, scopes `openid profile email offline_access`, redirect `http://localhost:1455/auth/callback` |
| Device flow | `POST /api/accounts/deviceauth/usercode`, then poll `POST /api/accounts/deviceauth/token` (403 and 404 mean pending); the returned code and verifier are exchanged with redirect `https://auth.openai.com/deviceauth/callback` |
| Tokens | `POST /oauth/token` (`authorization_code`, `refresh_token`) |
| Account id | `chatgpt_account_id` in the `https://api.openai.com/auth` claim of the ID token; claims are read without verifying the signature |
| Requests | `POST https://chatgpt.com/backend-api/codex/responses`, Responses API, streamed, `store: false`, `instructions` from the system prompt; headers `Authorization: Bearer`, `chatgpt-account-id`, `OpenAI-Beta: responses=experimental`, `originator: sintra` |

The model list in the preset is shipped with Sintra: the backend's own
`/models` list depends on the Codex CLI version asking for it. The backend does
not accept `max_output_tokens`, so voice replies are not capped by tokens.
