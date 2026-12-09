# 0007. The dashboard writes the configuration and provider keys

- Status: accepted
- Date: 2026-12-09

## Context
The owner wants every setting, including LLM providers and their keys, editable
in the web dashboard. Until now `sintra.toml` was edited by hand and keys lived
only in environment variables, which a browser cannot set.

## Decision
- `PUT /api/v1/config` validates the whole configuration, writes `sintra.toml`
  through a temporary file and a rename, and swaps the live copy. TOML is
  rendered from the schema, so comments in the file are lost.
- Keys entered in the dashboard go to `sintra.secrets.toml` beside the
  configuration (or `--secrets`), written the same way with mode 0600. The API
  accepts keys but never returns them; `/config` reports only where each key
  was found.
- A process environment variable wins over the file, so a deployment can pin a
  key the dashboard cannot change.
- Provider presets are compiled in; their models come from models.dev at run
  time and are cached for six hours.

## Consequences
- The dashboard is now a full configuration tool, guarded by the gateway token
  only. Keep the gateway on localhost or behind TLS.
- Whoever holds the token decides where each key is sent: a provider's
  `base_url` can point anywhere, so a stolen token exposes the provider keys
  (and any other environment variable a provider names as its key). Sintra's
  own variables (`SINTRA_*`, including the gateway token) can never be used as
  a provider key. Binding keys to hosts is possible later if this proves too
  loose.
- Hand-written comments in `sintra.toml` disappear after the first save from
  the dashboard; the example file keeps the documentation.
- Keys at rest are plain text protected by file mode, like `.env` files.
  Encryption with `age` can follow without changing the API.
- The model list needs internet access on first use; offline, models are typed
  by hand.
