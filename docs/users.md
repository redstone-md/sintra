# Users and roles

People and their permissions live in `acl.toml` beside `sintra.toml` (or the
file `--acl` names). The format is described in
[configs/acl.example.toml](../configs/acl.example.toml); this page covers
editing it from the dashboard and how changes apply.

## The Users page

- **People**: id, display name, roles, linked accounts (`telegram:<id>`,
  `discord:<id>`), reply language and time zone. Add and edit in a side form;
  remove after a confirmation. The id is fixed once created, because memory,
  reminders and notes are stored under it. The display name is also what
  Sintra calls the person in shared voice rooms.
- **Unknown accounts**: senders that wrote to Sintra but are not listed, so
  their messages were ignored. Each shows the platform display name, the
  account, how many messages and when. **Add as person** opens the form with
  the account and a suggested id; **Link to…** adds the account to an
  existing person. The list keeps the 50 most recent accounts in memory, never
  the message text, and empties on restart. With `[guests]` on, strangers are
  answered as guests and no longer appear here.
- **Guests**: whether unknown senders are answered, and with which roles.
- **Roles and access**: one card per role with the people holding it and the
  decision for every built-in tool plus `command.model`, `remind.others` and
  `message.others` (allowed, needs confirmation, denied), as the live gate
  decides for a verified account in a private chat. Below, the ordered rules:
  roles, capability globs, weakest identity, confirmation and most listeners.
  The first matching rule decides; no match means deny.

## How a save applies

Every save:

1. edits `acl.toml` in place with `toml_edit`, changing only the values that
   differ, so comments and layout around them stay;
2. validates the whole file as at start-up (accounts, repeated ids, globs,
   time zones); a rejected change leaves the file untouched;
3. refuses a change that leaves nobody with the `owner` role when someone had
   it, because the dashboard and voice auto-join act as the owner;
4. copies the previous file to `acl.toml.bak` and writes the new one
   atomically;
5. swaps the people directory and the rule policy the channel host,
   scheduler, watches, memory and tool gate share, so the next message uses
   them. No restart.

Without `acl.toml` the first save creates it with an owner rule
(`roles = ["owner"]`, `allow = ["*"]`), so the owner keeps every tool.

After editing the file by hand, **Reload file** (`POST /api/v1/users/reload`)
applies it the same way. Discord voice auto-join reads the owner's accounts
at start, so a new owner account is followed after a restart.

Rules keep their place by index: a comment written above the third rule stays
above the third rule when the list is reordered. Long capability lists are
written one per line.

## API

All under `/api/v1`, with the dashboard token.

| Method and path | Body | Answer |
|---|---|---|
| `GET /users` | | `{ path, exists, people, guests, roles, unknown }` |
| `POST /users/people` | person | `201` and the list |
| `PUT /users/people/{id}` | person; `id` is ignored | the list |
| `DELETE /users/people/{id}` | | the list |
| `PUT /users/guests` | `{ "roles": ["guest"] }` or `null` | the list |
| `POST /users/reload` | | the list |
| `DELETE /users/unknown/{account}` | | `204` |
| `GET /users/roles` | | `{ rules, roles, capabilities }` |
| `PUT /users/roles` | `{ "rules": [...] }` | the same |

A person is
`{ "id", "name", "roles", "locale": "ru" | "en" | null, "timezone", "accounts": ["telegram:123"] }`.
A rule is
`{ "roles", "allow", "min_assurance": "room" | "voiceprint" | "account", "confirm": "none" | "inline" | "owner", "max_audience" }`.
An unknown account is
`{ "account", "channel", "name", "first_seen", "last_seen", "messages" }`.
Each role in `GET /users/roles` is
`{ "name", "people", "guests", "access": [{ "capability", "decision": "allow" | "confirm" | "deny" }] }`.

Errors: `422` for an invalid id (new ids are 1 to 32 lowercase letters,
digits, `-` or `_`), role, account, time zone or glob, or an account listed
twice; `404` for an unknown person; `409` when the change would remove the
last owner; `500` when the file cannot be read or written.
