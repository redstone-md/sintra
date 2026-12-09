# Chat channels

`sintra serve` connects to chat platforms listed in `[channels]` of
`sintra.toml` ([configuration.md](configuration.md#channels)). Who may talk to
Sintra is set in `acl.toml` ([configuration.md](configuration.md#acltoml)).
Every channel works the same way:

- private messages are always answered;
- in a group, Sintra answers a message that mentions the bot, replies to one of
  its messages, or calls it by one of the names in `voice.names` ("Синтра,
  который час?", "what time is it, Sintra?"). The mention or the name is
  removed before the text reaches the model;
- messages from bots, and from accounts `acl.toml` does not list, are ignored;
- long replies are split at paragraph, line or space boundaries.

The adapters are cargo features of the `sintra` binary, on by default. Build
without one with `cargo build -p sintra --no-default-features`; an enabled
channel without its adapter then reports `error` in `/api/v1/status`.

## Telegram

The adapter (feature `telegram`) uses long polling, so Sintra needs no public
address or open port, only outbound HTTPS to `api.telegram.org`.

1. In Telegram, open [@BotFather](https://t.me/BotFather), send `/newbot` and
   choose a name and a username ending in `bot`. BotFather replies with a token
   shaped `123456789:AA...`.
2. Give Sintra the token as `TELEGRAM_BOT_TOKEN`, in the environment or in the
   dashboard (Settings, secrets), which stores it in `sintra.secrets.toml`.
   Never put it in `sintra.toml`. Anyone holding the token controls the bot; if
   it leaks, send `/revoke` to BotFather and set the new one.
3. Switch the channel on:

   ```toml
   [channels.telegram]
   enabled = true
   ```

4. Run `sintra serve` with `SINTRA_LOG=info`. The log shows
   `telegram bot authorized`, and `/api/v1/status` shows `telegram` as
   `connected`. A wrong token shows `error` with
   "Telegram rejected TELEGRAM_BOT_TOKEN"; the token itself is never logged.

### Your Telegram id

`acl.toml` lists people by numeric user id, not by username, because a
username can be changed or taken over:

```toml
[[people]]
id = "alex"
roles = ["owner"]
accounts = ["telegram:123456789"]
```

To find the id, write anything to the bot while Sintra runs with
`SINTRA_LOG=info`. Sintra ignores the message and logs only the account:

```
INFO ignoring a message from an account acl.toml does not list account=telegram:123456789
```

Copy `telegram:123456789` into `accounts` and restart `sintra serve`;
`acl.toml` is read at start.

### Groups

Add the bot to the group. By default BotFather turns privacy mode on, and then
Telegram delivers to the bot only some group messages, such as replies to it
and commands. To be answered when you mention the bot or call it by name, turn
privacy mode off (BotFather, `/setprivacy`, choose the bot, `Disable`) or make
the bot a group admin. Telegram applies the change only after the bot is
removed from the group and added again.

In a group each sender is checked against `acl.toml` separately. The reply's
audience is the group's member count, read from Telegram and cached for ten
minutes; if Telegram does not report it, the audience is 2, so tools limited
to private chats stay off.

### Limits

- Text messages only; photos, voice notes, stickers and captions are ignored,
  and so are edits of earlier messages.
- Replies are plain text up to 4096 characters per message; Markdown from the
  model is sent as is.
- In a forum group, replies go to the General topic.
- One process may poll a bot at a time. A second Sintra, or another program,
  using the same token makes Telegram end the first poll; the channel then
  reports `error` and retries after 30 seconds.
- After six failed polls in a row (about a minute without Telegram), the
  channel reports `error`, and the supervisor reconnects it.
