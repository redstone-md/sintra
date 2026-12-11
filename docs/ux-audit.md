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

## Open

| Page | Defect | Suggestion |
| --- | --- | --- |
| Chat | The suggestion chips are hard-coded: two in Russian and one in English, whatever the dashboard language. | Move them to the chat i18n file. |
| Memory | "Forget" on a fact deletes it on the first click. | Wrap in `ConfirmAction` or offer undo in the toast. |
| Schedule | Cancelling a job or a watch happens on the first click. | `ConfirmAction` with the job's text in the description. |
| Soundpad | Removing a sound happens on the first click. | `ConfirmAction`. |
| Settings → Keys | "Remove key" deletes the secret on the first click. | `ConfirmAction`; the key cannot be read back. |
| Soundpad | The native file input says "Choose File / No file chosen" in English in the Russian dashboard. | A button that opens a hidden input and shows the chosen name. |
| Overview | The speech tile subtitle is cut off at 1440 px ("На этой ма…"). | Let it wrap to two lines or shorten the text. |
| Layout | Page headers put actions below the description on phones, so the primary button moves with text length. | Keep the header actions on one row with the title on narrow screens. |
