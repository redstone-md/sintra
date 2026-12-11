# Dashboard UX audit

Date: 2026-12-10. Every page was opened with Playwright at 1440 and 390 px wide, in Russian and English, against a real `sintra serve` with the example `acl.toml`. The list below names concrete defects, where they are, and whether they are fixed.

## Fixed

| Page | Defect | Fix |
| --- | --- | --- |
| Users | There was no page for people, roles or accounts: `acl.toml` could only be edited by hand and needed a restart. | New Users page and `/api/v1/users`, see [users.md](users.md). |
| Skills | Skills could not be created or edited; builtin and installed skills had no way to be changed. | Skill editor with preview; read-only skills offer "Copy to workspace to edit". See [skills.md](skills.md). |
| Skills | Removing a skill happened on the first click, and only user-tier skills had a remove button. | Remove asks first and works for workspace and installed skills. |
| MCP servers | Removing a server happened on the first click. | Remove asks first (`ConfirmAction`). |
| All side sheets | `sheet.tsx` sets `data-[side=right]:w-3/4` and `sm:max-w-sm`, which beat the `w-full sm:max-w-lg` passed by pages: sheets took 75 % of a phone screen and were capped at 384 px on desktop, so forms wrapped badly. | Provider, MCP server, skill and person sheets pass the `data-[side=right]:` variants, so they are full width on phones and 512–672 px on desktop. |
| Memory | The person picker showed only raw ids from `acl.toml`. | Shows the person's name next to the id when `acl.toml` has one. |
| Chat | The suggestion chips were hard-coded: two in Russian and one in English, whatever the dashboard language. | Moved to `chat.{en,ru}.json`; the chips follow the dashboard language. |
| Memory | "Forget" on a fact deleted it on the first click. | Asks first (`ConfirmAction`) and quotes the fact. |
| Schedule | Cancelling a job or a watch happened on the first click. | Asks first (`ConfirmAction`) with the job's text or the watch's label. |
| Soundpad | Removing a sound happened on the first click. | Asks first (`ConfirmAction`). |
| Settings → Keys | "Remove key" deleted the secret on the first click. | Asks first (`ConfirmAction`) and says the key cannot be read back; the same for bot tokens. |
| Soundpad | The native file input said "Choose File / No file chosen" in English in the Russian dashboard. | The native input is hidden; a translated "Choose file" button opens it and the field shows the chosen name. |
| Overview | The speech tile subtitle was cut off at 1440 px ("На этой ма…"). | Tile subtitles wrap to two lines, are clamped after that and show the whole text on hover. |
| Layout | Page headers put actions below the description on phones, so the primary button moved with text length. | The actions share the first row with the title at every width and wrap on the right; the description takes the next row. |

## Open

None.
