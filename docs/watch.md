# Watches

A watch is a hook the agent sets on itself: it polls a public web address at
an interval, extracts the part that matters and, when that part changes, runs
an agent turn in the conversation where the watch was asked. In a Discord
voice room the answer is spoken after whatever is being said there; in a
chat it is written. Nobody has to say "I moved" any more.

Code: `crates/sintra-scheduler/src/watch/` (domain, use cases, runner),
`crates/sintra-tools/src/builtin/watch/` (tools, reader, extraction),
`crates/sintra-host/src/application/host/watch.rs` (turns in conversations),
`crates/sintra-agent/src/infrastructure/sqlite_watches.rs` (storage).

## Tools

| Tool | Capability | Risk | What it does |
|---|---|---|---|
| `watch.create` | `watch.create` | act | Reads the address once (a wrong address or path fails at once), saves the watch and returns its id and current value |
| `watch.list` | `watch.list` | read | The caller's active watches |
| `watch.cancel` | `watch.cancel` | act | Stops one of the caller's watches by id |
| `http.request` | `http.request` | exfil | GET, POST, PUT, PATCH or DELETE to a public API with headers and a JSON or text body; returns the status and text answer |

`watch.create` takes `url` (or `tab`, below), `label`, `instruction` and optionally one of
`json_pointer` (RFC 6901, e.g. `/match/moves`), `selector` (CSS) or `regex`
(first match, or its first group), `headers` (e.g. `Authorization`),
`interval` and `lifetime` as ISO 8601 durations (`PT15S`, `PT2H`). Without an
extraction the page's readable text is compared. A part that is absent reads
as empty, so a watch can wait for something to appear.

With the built-in browser on, `tab` (such as `t1`) replaces `url`: the watch
reads that open tab of the conversation as it is now, through the DevTools
protocol, instead of fetching. The selector and regex apply to the tab's
current HTML; without them the visible text is compared. Use it for browser
games and pages behind a sign-in ([browser.md](browser.md#watching-a-tab)).

The example `acl.toml` gives members none of these: `watch.*` and
`http.request` are not covered by `web.*`, so only the owner (`*`) has them
until a rule names them. `http.request` sends data out on the owner's behalf;
grant it with care.

## What happens on a change

1. The runner wakes when the earliest check is due, reads every due watch side
   by side through the guarded client of `web.fetch` (same address guard, size
   cap and `tools.web.timeout_secs`) and compares a SHA-256 of the extracted,
   whitespace-normalized value with the last one.
2. The watch is saved before anything else, so a crash never repeats a turn.
3. On a change the agent gets a note in the conversation where the watch was
   asked: the label, the address without its query, the old and new value (cut
   at 1,500 characters each), marked as page data, and the instruction. The
   note is queued in that conversation's lane, after the turn running there,
   as the creator: their roles are read again from `acl.toml`, so a revoked
   grant applies. Tools work as in any turn.
4. In a voice room the note shows in the room's history as `[watch #3] …`;
   the reply streams to the room like any spoken reply, so a listener can
   talk over it. A watch made from the dashboard or the CLI has no
   conversation: its answer goes to the creator's direct messages.

A watch ends silently when its lifetime is over. After `max_failures` failed
checks in a row it stops, and the agent says in one sentence that it no
longer follows it. People cancel watches with `watch.cancel` or on the dashboard's
Schedule page. Ended watches stay listed for a week.

## Example: online chess in a voice room

[chess.yuki-lab.com](https://chess.yuki-lab.com/en/online/) loads the game by
script; its page never changes. The API behind it:

| Call | Purpose |
|---|---|
| `POST /api/rooms/{code}/join` `{"uid": "<any id>"}` | Takes the free seat; answers with a `token`, `yourSide` and the `match` |
| `GET /api/rooms/{code}/state` with `Authorization: Bearer <token>` | `{"match": {"revision", "moves": [{"from", "to", "promotion"}], "game_over", "server_now", …}}` |
| `POST /api/rooms/{code}/move` `{"expectedRevision", "move": {"from", "to"}}` | Makes a move |
| `wss://…/api/rooms/{code}/ws?token=` | Pushes `{"type": "state", "match"}`; not used, polling is enough |

Without a token the state answers `unauthorized`, so the agent joins first:

1. «Синтра, сыграем: https://chess.yuki-lab.com/en/online/?room=FW5UVP95UJ,
   следи за доской и говори, когда я похожу».
2. The agent calls `http.request` POST `…/join` and gets its token and colour.
3. It calls `watch.create` with `url` `…/api/rooms/FW5UVP95UJ/state`,
   `headers` `{"Authorization": "Bearer …"}`, `json_pointer` `/match/moves`
   (not the whole answer: `server_now` changes on every poll),
   `interval` `PT10S` and an instruction such as "we play chess, I am black;
   on a new move make mine with http.request and say it with a short comment".
4. Each move of the person starts a turn: the agent posts its move and says it
   aloud in the room.

Without `http.request` (a member without the grant) the agent can still
watch a page that needs no login and talk about each change.

## Limits

- Polling only: no WebSocket or server-sent events. The interval is at least
  `min_interval_seconds` (10 s by default).
- GET only for watches; header values (tokens) are kept in `sintra.db`
  (owner-only file), never logged, and neither the tools nor the dashboard
  show them, nor the address's query.
- Pages that render by script need their JSON API; `web.fetch` and watches do
  not run JavaScript.
- Only changes are reported, not events that leave the value as it was.

## Settings

`[watch]` in `sintra.toml`, read at start:

| Key | Default | Range | Meaning |
|---|---|---|---|
| `enabled` | `true` | | Accept and check watches |
| `min_interval_seconds` | `10` | 2-3600 | Shortest time between checks; shorter requests are raised to it |
| `default_interval_seconds` | `30` | min-86400 | Interval when the request names none |
| `max_active` | `5` | 1-100 | Active watches per person |
| `default_ttl_minutes` | `120` | 1-max | Lifetime when the request names none |
| `max_ttl_minutes` | `720` | 1-10080 | Longest lifetime; longer requests are cut to it |
| `max_failures` | `5` | 1-100 | Failed checks in a row that stop a watch |

## Follow-up

Event hooks inside Sintra ("when Sam joins the voice room", "when the music
queue ends") would fit the same note-and-turn path with a different trigger
than polling; they are not built yet.
