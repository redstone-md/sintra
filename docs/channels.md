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
- messages of one chat are answered one at a time in the order they came; at
  most 3 wait, and people other than the owner are rate-limited
  ([configuration.md](configuration.md#acltoml));
- long replies are split at paragraph, line or space boundaries.

| | Telegram | Discord |
|---|---|---|
| Cargo feature | `telegram` | `discord` |
| Token | `TELEGRAM_BOT_TOKEN` | `DISCORD_BOT_TOKEN` |
| `acl.toml` account | `telegram:<user id>` | `discord:<user id>` |
| Reply limit | 4096 UTF-16 units (an emoji counts as 2) | 2000 characters |

The adapters are cargo features of the `sintra` binary, on by default. Build
without one with `cargo build -p sintra --no-default-features`; an enabled
channel without its adapter then reports `error` in `/api/v1/status`.

## Commands

Messages that start with one of these commands are answered by Sintra itself,
before the language model, in the person's language (`locale` in `acl.toml`,
otherwise the language of the message). Any other `/word` goes to the model
as ordinary text. Commands follow the same rules as messages: accounts
`acl.toml` does not list are ignored, rate limits apply, and in groups the bot
must be addressed (Telegram's `/help@your_bot` counts). The dashboard chat
accepts the same commands.

| Command | What it does |
|---|---|
| `/start` | Greeting and the command list |
| `/help` | The command list |
| `/clear` | Forgets this conversation's history and switches off its skills |
| `/stop` | Cancels the answer in progress and drops the messages waiting behind it; the cancelled turn adds nothing to the history |
| `/context` | Stored messages, estimated tokens, whether older messages are summarized, and the model the next answer tries first |
| `/btw <question>` | Answers with the conversation in view but saves neither the question nor the answer |
| `/model` | The conversation's model and the configured providers |
| `/model <name>` | Puts the named provider from `[[llm.providers]]` first for this conversation; the others stay as fallbacks. Needs the `command.model` capability in `acl.toml` |
| `/status` | Version, uptime, model, how many providers are not cooling down, and whether an answer is in progress here |
| `/reminders` | Your timers, alarms, reminders and scheduled tasks, numbered |
| `/reminders <number>` | Cancels that job ([scheduler.md](scheduler.md)) |
| `/memory` | What Sintra remembers about you, numbered |
| `/memory forget <number>` | Forgets that item ([memory.md](memory.md)) |
| `/profile` | Your profile: city, time zone, name to use, tone, reply length |

Timer phrases («поставь таймер на 5 минут», "set a timer for 10 minutes",
«сколько осталось на таймере», «отмени таймер») are answered the same way,
without the model, when `acl.toml` allows the `timer.*` capability.
Reminders and alarms set in a chat are delivered to that chat or topic;
Sintra can also write in direct messages, which needs the person to have
written to the bot first on Telegram and to share a server with it on
Discord.

`/stop`, `/help`, `/start`, `/context`, `/model`, `/status`, `/reminders`,
`/memory` and `/profile` run as soon as they arrive; `/clear` and `/btw` wait for the conversation's running turn like
any message. A `/model` choice lives in memory: a restart, or removing the
provider from the configuration, returns the conversation to the configured
order. Choosing the configured first provider clears the choice.

## Telegram

The adapter (feature `telegram`) uses long polling, so Sintra needs no public
address or open port, only outbound HTTPS to `api.telegram.org`.

1. In Telegram, open [@BotFather](https://t.me/BotFather), send `/newbot` and
   choose a name and a username ending in `bot`. BotFather replies with a token
   shaped `123456789:AA...`.
2. Give Sintra the token as `TELEGRAM_BOT_TOKEN`, in the environment or in the
   dashboard (Settings, Channels), which stores it in `sintra.secrets.toml`.
   Never put it in `sintra.toml`. Anyone holding the token controls the bot; if
   it leaks, send `/revoke` to BotFather and set the new one.
3. Switch the channel on, with the Connect switch in Settings, Channels or in
   `sintra.toml`:

   ```toml
   [channels.telegram]
   enabled = true
   ```

4. Run `sintra serve` with `SINTRA_LOG=info`. The log shows
   `telegram bot authorized`, and `/api/v1/status` and the dashboard show
   `telegram` as `connected`. A wrong token shows `error` with
   "Telegram rejected TELEGRAM_BOT_TOKEN"; the token itself is never logged.

On connect the adapter sets the bot's command menu with `setMyCommands`, in
English for every client language and in Russian for Russian clients (see
[Commands](#commands)). If Telegram refuses, the log shows a warning and typed
commands still work. In groups Telegram sends `/help@your_bot`; the mention is
removed like any other.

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
minutes; a failed lookup is retried with the next message. While Telegram
does not report it, the audience counts as unlimited, so every tool with a
`max_audience` limit stays off. The count is fetched only for senders
`acl.toml` resolves.

### Limits

- Text messages only; photos, voice notes, stickers and captions are ignored,
  and so are edits of earlier messages.
- When Telegram's flood control asks to wait up to 30 seconds, the reply is
  sent after the wait; a longer wait drops the reply and logs a warning.
- Replies are plain text up to 4096 UTF-16 units per message, as Telegram
  counts them (most emoji take two); Markdown from the model is sent as is.
- In a forum group, each topic is a separate conversation with its own
  history, and replies go to the topic the message came from.
- One process may poll a bot at a time. A second Sintra, or another program,
  using the same token makes Telegram end the first poll; the channel then
  reports `error` and retries after 30 seconds.
- After six failed polls in a row (about a minute without Telegram), the
  channel reports `error`, and the supervisor reconnects it. The reconnected
  channel resumes after the last update it handled, so no message is answered
  twice; restarting `sintra serve` starts from what Telegram has confirmed.

## Discord

The adapter (feature `discord`) connects to the Discord gateway through
serenity over rustls. Like Telegram, it needs only outbound HTTPS and
WebSocket connections to `discord.com` and `gateway.discord.gg`; no public
address or open port. It reads text in guild channels, threads and direct
messages, and with `[channels.discord] voice = true` (the default) it joins
voice channels, listens and plays music ([voice](#voice)).

1. Open the [Discord developer portal](https://discord.com/developers/applications),
   choose **New Application** and name it.
2. On the **Bot** page, choose **Reset Token** and copy the token. Under
   **Privileged Gateway Intents** switch on **Message Content Intent**: Sintra
   asks for it to read message text, and without it Discord refuses the
   connection; the channel then reports `error` with "enable the Message
   Content intent".
3. Invite the bot: on **OAuth2**, URL Generator, tick the scopes `bot` and
   `applications.commands` and the
   permissions **Send Messages** and **Read Message History** (add **Send
   Messages in Threads** to be answered in threads, and **Connect** and
   **Speak** for voice), open the generated URL and
   pick your server. The bot needs to see the channel too, so check
   **View Channels** if the channel is private.
4. Give Sintra the token as `DISCORD_BOT_TOKEN`, in the environment or in the
   dashboard (Settings, Channels), which stores it in `sintra.secrets.toml`.
   Never put it in `sintra.toml`. If it leaks, reset it in the portal and set
   the new one.
5. Switch the channel on, with the Connect switch in Settings, Channels or in
   `sintra.toml`:

   ```toml
   [channels.discord]
   enabled = true
   ```

6. Run `sintra serve` with `SINTRA_LOG=info`. The log shows
   `discord bot authorized` and `discord gateway ready`, and `/api/v1/status`
   and the dashboard show `discord` as `connected`. A wrong token shows `error` with
   "Discord rejected DISCORD_BOT_TOKEN"; the token itself is never logged.

When the gateway is ready, the adapter replaces the application's global
slash commands with the [command](#commands) menu, with Russian descriptions
for Russian clients (`/start` is left out). A picked command is acknowledged
at once (Discord shows "thinking"), passed to Sintra as `/<name> <argument>`,
and the answer replaces the "thinking" note; a long answer continues in
follow-up messages. Slash commands from accounts `acl.toml` does not list get
no answer, so Discord shows them that the application did not respond.

### Voice

Setup on top of the steps above:

1. Intents: with voice on, the adapter also asks for `GUILDS` and
   `GUILD_VOICE_STATES`. Neither is privileged, so there is nothing to switch
   on in the portal; only Message Content stays required.
2. Permissions: the bot needs **View Channels**, **Connect** and **Speak** in
   the voice channel. An invite URL with the chat and voice permissions
   (View Channels, Send Messages, Read Message History, Connect, Speak):
   `https://discord.com/oauth2/authorize?client_id=<application id>&scope=bot+applications.commands&permissions=3214336`.
   For a bot already in the server, give its role Connect and Speak in the
   channel's permissions.
3. Speech: download the models once with `sintra-speech models download`
   and check them with `sintra voice-test` ([voice.md](voice.md#running-on-a-raspberry-pi)).
   `sintra serve` then starts `sintra-speech` itself; the log shows
   `sintra-speech started` and `speech engine ready`. Without models, set
   `voice.speech_loopback = true` to try joining and music first.
4. Music from YouTube, SoundCloud and links needs `yt-dlp` on PATH (or
   `music.ytdlp`); internet radio needs nothing.

The adapter registers these commands next to the chat menu:

| Command | Does |
|---|---|
| `/join`, `/leave` | Join your voice channel, leave it |
| `/play <query>` | Play a genre (internet radio), artist, track or link (Spotify links too); joins your channel if needed |
| `/pause`, `/resume`, `/skip`, `/stopmusic` | Transport; `/stopmusic` clears the queue (`/stop` stays "stop the answer") |
| `/np`, `/queue` | What is playing, the queue |
| `/volume <level>` | `40`, `+10`, `-10`, `mute`, `unmute`; capped by `voice.volume_ceiling` |
| `/sound <name>` | Play a [soundpad](soundpad.md) sound over whatever is playing; joins your channel if needed |
| `/sounds` | List the soundpad |

The same commands typed as messages (`/play джаз`) work in any text channel
or direct message: Sintra finds the voice channel you sit in. They run at
once, without the LLM, and only for accounts `acl.toml` allows the matching
capability (`voice.join`, `music.play`, ...) with a plain allow; strangers
get no answer. A play request in plain words addressed to Sintra («Синтра,
включи джаз», "@Sintra play lofi") runs the same way. `/play` answers at once
and posts a notice in the same channel when the track starts or is not found
([music.md](music.md#requests-run-in-the-background)). The LLM has the same
actions as tools.

In the voice channel Sintra listens to each person separately. Speakers
`acl.toml` does not list are ignored and never streamed to the speech
engine. A phrase that calls Sintra by name («Синтра, включи джаз»), or
follows the wake word or a bare «Синтра», goes through the fast path
(music, volume, transport) or becomes an agent turn whose reply is spoken.
Music is ducked to a quarter while Sintra speaks, and talking over the
reply stops it.

Sintra leaves a voice channel after `voice_idle_minutes` (default 5) with
nobody but bots in it. With `voice_auto_join = true` it follows people with
the `owner` role in `acl.toml` into the voice channel they join.

With `voice.speech_loopback = true` a stand-in replaces the speech engine: it
logs who is streamed and answers each reply with a short tone, so joining,
music and commands can be tried before the local models are installed. If
speech synthesis is unavailable, a spoken reply is sent by direct message to
the person who asked; it is never posted in the voice channel's chat, which
people outside the voice channel can read. Music and voice commands act only
on the voice channel you sit in.

### Your Discord id

`acl.toml` lists Discord people by numeric user id:

```toml
[[people]]
id = "alex"
roles = ["owner"]
accounts = ["discord:987654321098765432"]
```

Write to the bot in a direct message while Sintra runs with `SINTRA_LOG=info`;
the log shows `account=discord:<id>`. Or switch on **Developer Mode** in
Discord (User Settings, Advanced), right-click your name and choose
**Copy User ID**. Restart `sintra serve` after editing `acl.toml`.

### Servers

In a server channel or thread Sintra answers a message that mentions the bot
(`@Sintra`), replies to one of its messages, or calls it by one of the names in
`voice.names` (at the start or the end of the message). Each sender is checked against `acl.toml` separately. The
reply's audience is the server's approximate member count, read from Discord
and cached for ten minutes; while Discord does not report it, the audience
counts as unlimited, so every tool with a `max_audience` limit stays off.
A server channel is usually smaller than the server, so the count errs on the
side of keeping private tools off.

### Limits

- Text messages only; attachments, stickers, embeds, edits and system
  messages are ignored, and so are messages from bots and webhooks.
- Replies are plain text up to 2000 characters per message; longer replies are
  split. Discord renders the model's Markdown.
- Mentions of a role the bot has, `@everyone` and `@here` do not count as
  addressing the bot.
- Replies never ping: `@everyone`, `@here`, role and user mentions in the
  model's text are shown but notify no one.
- Requests to Discord's REST API (replies, typing, member counts) give up
  after 20 seconds.
- serenity reconnects on its own after network trouble. A rejected token or a
  missing intent stops the channel with `error`, and the supervisor retries
  after 30 seconds.
