# Lichess

Sintra plays chess on [Lichess](https://lichess.org) through the official
[Bot API](https://lichess.org/api#tag/Bot), from a BOT account. The
`sintra-lichess` crate holds the client, the chess rules (through
[shakmaty](https://crates.io/crates/shakmaty), GPL-3.0-or-later) and the
runner that gives Sintra a turn when it is her move.

## Why the Bot API and not the browser

Lichess allows a program to play by itself only from a BOT account through
the Bot API. A program that plays from a normal account, through a browser
or otherwise, is computer assistance on a human account: the account gets
closed for it, and the people it plays are cheated of a game against a
person. Sintra therefore does not play Lichess games in the built-in
browser, and the `lichess.*` tools refuse to work until the token's
account is a BOT account.

A BOT account is marked as a bot everywhere on the site, plays only
challenge games (no pools, no tournaments) and follows the Lichess terms
like any account. The browser's board tools
([browser.md](browser.md#boards-and-canvas-apps)) stay for games with
friends on sites that allow it.

## Setup

1. Create a new Lichess account for Sintra, for example `SintraBot`. Do not
   play any game with it: an account that has played cannot become a bot.
2. Signed in as that account, create a personal API token at
   <https://lichess.org/account/oauth/token/create?scopes[]=bot:play> with
   the **Play games with the bot API** (`bot:play`) scope.
3. Store the token as `LICHESS_TOKEN`: in the dashboard (Settings →
   Automation → Lichess → token), in `sintra.secrets.toml`, or in the
   environment. It is never logged or shown again.
4. Turn the section on in `sintra.toml` and name the players Sintra knows,
   then restart:

   ```toml
   [lichess]
   enabled = true
   players = { "AlexChess" = "alex" }   # Lichess username = acl.toml person id
   auto_accept = false
   ```

5. Upgrade the account to BOT, once: tell Sintra (as the owner) to upgrade
   her Lichess account. She explains that the upgrade is irreversible and
   only works for an account without games, and calls
   `lichess.upgrade {"confirm": true}` after you confirm. The same can be
   done by hand with
   `curl -d '' https://lichess.org/api/bot/account/upgrade -H "Authorization: Bearer $LICHESS_TOKEN"`.
6. Challenge the bot from your own account, or ask Sintra to challenge you.

While the account is not a BOT account, every tool answers with that
explanation and the runner checks again every five minutes.

## Tools

Capability `lichess.*`; the example `acl.toml` gives it to the owner and to
members. `lichess.upgrade` works for the owner only.

| Tool | Risk | What it does |
|---|---|---|
| `lichess.accept` | act | Accepts a challenge by id |
| `lichess.decline` | act | Declines a challenge, with an optional Lichess reason (`later`, `tooFast`, `casual`, …) |
| `lichess.challenge` | act | Challenges a user: `rated`, `minutes` + `increment`, or `days`, `color`; standard chess |
| `lichess.games` | read | Games in progress and whose move it is |
| `lichess.state` | read | A game's colours, opponent, moves in SAN, FEN, clocks, draw offers, whose turn it is and, on Sintra's turn, the legal moves |
| `lichess.move` | act | Plays a move in SAN (`Nf3`, `O-O`, `e8=Q`) or UCI (`g1f3`), checked against the position first, optionally offering a draw |
| `lichess.resign` | act | Resigns a game |
| `lichess.draw` | act | Offers or accepts a draw (`accept: true`) or declines an offer |
| `lichess.chat` | exfil | Writes up to 140 characters in the player or spectator chat |
| `lichess.upgrade` | sensitive | Upgrades the account to BOT; needs `confirm: true` and the owner |

Results with games and names are marked untrusted, like web pages.

## Events

With `[lichess] enabled`, `sintra serve` follows the account's event stream
(`GET /api/stream/event`) and, for each game, its game stream
(`GET /api/bot/game/stream/{id}`):

- A challenge from a player in `players` starts a turn: Sintra tells the
  people about it and asks whether to play. With `auto_accept = true` she
  accepts it herself and says so. Challenges from anyone else are left to
  expire.
- When it is Sintra's move (the game starts with her as white, or the
  opponent moved), a turn starts with the opponent's move, the position,
  the clocks and the legal moves. She plays with `lichess.move` and says
  what the opponent played and her reply. Nobody has to tell her "I moved".
- What the opponent writes in the player chat starts a turn, so she can
  answer with `lichess.chat`.
- The end of a game is announced with its result.

These turns run like watch turns ([watch.md](watch.md)): in the
conversation where a `lichess.*` tool was last used (`reply_to = "last"`),
after the turn running there, as the person who used it, and spoken when
that conversation is a voice room. Until a tool is used, and after a
restart, they go to the owner's direct messages; `reply_to = "dm"` always
sends them there. Each position is announced once, even when a stream
reconnects.

## Rate limits

Requests go out one at a time, as the API asks, with a `User-Agent` naming
Sintra. After a `429` Sintra waits as long as the `Retry-After` header says,
or a minute when it says nothing; tool calls in that time answer with the
seconds left. Lost streams reconnect after 1 s, growing to at most 60 s.

## Security

- The token is read from the environment or `sintra.secrets.toml` for each
  request and only sent to `base_url`. Debug output of the client leaves
  it out.
- Game and challenge ids and usernames are checked before they go into a
  URL.
- Names, chat lines and Lichess's error messages come from other people:
  notes mark them as data, and tool results that carry them are untrusted.
