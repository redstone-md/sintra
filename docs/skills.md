# Skills

A skill is a directory with a `SKILL.md`: instructions the agent loads when a
request needs them. The format is the one of Claude, OpenClaw and picoclaw
skills, so their skills work unchanged. The loader is `sintra-skills`.

## Format

```markdown
---
name: weather-report
description: Write a short weather report for a city. Use when asked about the weather.
---

# Weather report

1. ...
```

- `name`: ASCII letters and digits in groups joined by single hyphens, at most
  64 characters. Without it the directory name is used.
- `description`: up to 1024 characters. Without it the first paragraph of the
  body is used. The prompt shows the first 200 characters.
- `enabled: false` switches the skill off: the prompt does not list it,
  `skills.read` refuses it and, where it was on, it stops applying. A
  switched-off workspace copy also hides a builtin or installed skill of the
  same name. Missing means on.
- Other keys (`license`, `allowed-tools`, `metadata`) are ignored, and kept
  when the dashboard saves the skill. JSON frontmatter is accepted too.
- Other files in the directory (scripts, references) stay on disk; `skills.read`
  tells the model the directory path.

## Where skills are found

The first directory that has a skill of a given name wins:

| Tier | Directory |
|---|---|
| Workspace | `skills/` beside `sintra.toml` |
| User | `$XDG_DATA_HOME/sintra/skills`, else `~/.local/share/sintra/skills` |
| Builtin | Inside the binary: `skill-creator` |

Directories are read again on every turn, so a skill copied in by hand is
available at once.

## How the agent uses them

- The system prompt lists up to 40 skills by name and description, when the
  asker may use `skills.read`.
- `skills.read` (capability `skills.read`, risk `read`) returns the full
  `SKILL.md` body and switches the skill on in the conversation (see
  [Active skills](#active-skills)). Guests need `skills.read` allowed in
  `acl.toml`.
- `/use <skill> [request]` in the dashboard chat, `sintra chat` or a channel
  tells the agent to load that skill first and apply it to the request.

## Active skills

A skill the agent loads with `skills.read` stays on in that conversation:
"включи режим X", `/use X` or any request that makes the model read it.
Without this, a skill lived only as a tool result in the history, so a
persona or mode was forgotten as soon as the history was trimmed or
summarized, often after a few replies in a busy voice room.

- The names are kept per conversation (its history key, such as
  `discord:<channel>` or `dashboard:<session>`) in the `runtime_state` table
  of `sintra.db` (scope `skills.active`), so they survive a restart. At most
  three are on at once; switching on a fourth drops the oldest.
- Every turn of the conversation gets the active skills' instructions in a
  system message (`<active-skills>`), not in the history, so trimming and
  summaries cannot drop them. They apply to whoever speaks there, like the
  history they used to live in. Together they are cut to
  `agent.active_skills_chars` (6000) characters; a shortened skill ends with
  a note telling the model to call `skills.read` for the rest. A skill
  removed from disk is skipped.
- `skills.deactivate` (capability `skills.deactivate`, risk `act`) switches
  one skill off, or all without a name. The model calls it when someone asks
  ("выключи режим X", "stop being X") or when a skill for a one-off task is
  done.
- `/clear` switches off every skill of the conversation with its history.
- The dashboard's Skills page lists the skills on in each conversation and
  switches them off (`GET /api/v1/skills/active`,
  `POST /api/v1/skills/active/deactivate` with `conversation` and an optional
  `name`).

Switching a skill on needs `skills.read`, switching it off `skills.deactivate`;
the default `acl.toml` gives both only to the owner.

## Writing and editing skills on the dashboard

The Skills page creates, edits, duplicates and deletes workspace skills
(`skills/` beside `sintra.toml`). The editor has the name, the description,
an on/off switch and the instructions with a Markdown preview. A save is
validated with the same rules as loading, so a saved skill always loads; it
is written atomically and applies from the next reply, the active-skill block
included, because the directories are read on every turn. A new name renames
the directory; the name must be free in every tier, and `install` and
`active` are reserved for API paths.

Builtin and installed skills open read-only. "Copy to workspace to edit"
copies the whole directory under the same name; the copy wins because the
workspace is looked up first, and deleting it brings the original back.
Duplicate copies a skill under `<name>-copy`.

## Installing from GitHub

Only the owner installs skills, from the CLI or the dashboard; the model
cannot. A source is one of:

- `owner/repo/path/to/skill`, optionally `@ref` (branch, tag or commit);
- `https://github.com/owner/repo/tree/<ref>/path/to/skill`;
- `https://github.com/owner/repo/blob/<ref>/path/to/skill/SKILL.md`.

The installer downloads the directory through the GitHub contents API (at
most 200 files, 5 MiB, 6 levels; dot-files are skipped), validates
`SKILL.md`, and shows a preview: name, description, file count, size and the
SHA-256 of the files. After confirmation it writes exactly the previewed
files to the user directory and records the source and hash in `skills.lock`
there. A `GITHUB_TOKEN` from the environment or `sintra.secrets.toml` raises
the API rate limit and reaches private repositories.

```bash
sintra skills install anthropics/skills/skills/pdf      # asks y/N
sintra skills install --yes https://github.com/owner/repo/tree/main/skills/x
sintra skills list      # tier, source and lock state
sintra skills remove pdf
```

`sintra skills list` marks a locked skill `verified` when its files still match
the hash and `modified` when they were changed by hand. `remove` deletes only
skills in the user directory.

The dashboard's Skills page installs from a source with a confirmation dialog
that shows the hash, and removes installed ones after a confirmation. The
dashboard sends the previewed hash back; if the files changed on GitHub in
between, the install is refused and must be previewed again.

Not supported yet: ClawHub, searching for skills.
