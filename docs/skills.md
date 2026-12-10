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
- Other keys (`license`, `allowed-tools`, `metadata`) are ignored. JSON
  frontmatter is accepted too.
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
  `SKILL.md` body. Guests need `skills.read` allowed in `acl.toml`.
- `/use <skill> [request]` in the dashboard chat, `sintra chat` or a channel
  tells the agent to load that skill first and apply it to the request.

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

The dashboard's Skills page lists the skills, installs from a source with a
confirmation dialog that shows the hash, and removes installed ones. The
dashboard sends the previewed hash back; if the files changed on GitHub in
between, the install is refused and must be previewed again.

Not supported yet: ClawHub, searching for skills.
