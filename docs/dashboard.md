# Web dashboard

A single-page app in `web/`, served by `sintra serve` from the same address as
the API. Node.js is needed only to build it; the Pi runs the Rust binary alone.

## Screens

| Screen | Shows |
|---|---|
| Sign in | Asks for `SINTRA_GATEWAY_TOKEN` in a two-panel card (form beside a short note on what the dashboard does); the token is kept in the browser's localStorage. Language and theme can be switched before signing in |
| Overview | A strip of five counters (chat channels, LLM providers with a key, MCP servers, active jobs, installed voices), then a bento grid: the gateway as the wide hero tile (online, version, profile, uptime, channels and MCP servers connected, the live state of each chat channel and a link to Channels), live CPU and voice delay sparklines, the next active scheduled jobs, the LLM fallback chain with key status, MCP servers with their state, quick actions (ask, connect an MCP server, write a skill, record a room), speech (installed voices, speaking rate, who writes final transcripts), soundpad (sounds stored, Freesound), browser (running, tabs in use), active watches, and listening modes, names, volume ceiling and music sources. Everything but the status and the configuration is optional: if a request fails its tile is left out or shows "Not available". Other features can add live tiles through `features/overview/live-tiles.ts` |
| Chat | Suggestion chips on an empty chat; on wide screens a session rail with replies, tool calls, tokens, average reply time and the last provider and model. Talks to the agent through `/api/v1/chat` as the owner: Markdown replies, provider, model, tokens and time under each reply, tool calls with their status, arguments and result; New chat forgets the session |
| Schedule | Four counters (active jobs, next run, active watches, scheduler on or off), then every timer, alarm, reminder and agent task from `/api/v1/schedule`: kind, text and repeat rule, recipient and who made it, next run in the job's zone, where it reports, state; active jobs can be cancelled. A notice shows when `[scheduler] enabled` is off. Below, the Watches card from `/api/v1/watches`: label, browser tab, address and path, interval and changes, the instruction, owner and where it speaks, end time and state; active watches can be stopped |
| Channels | Telegram and Discord as wide tiles with their live state and the error reason, counters (connected, switched on, errors), and below the same setup cards as Settings → Channels with their own save bar. See [channels.md](channels.md) |
| Memory | Counters, then a list of people from `acl.toml` and anyone with stored memory (a select on phones); for the chosen person, the facts beside the profile (name to use, home city, time zone with the `acl.toml` zone as a hint, tone, language, «ты»/«вы», reply length) saved with its own button, and the facts with key, source and date, pin and forget, and a row to add one. See [memory.md](memory.md) |
| Monitoring | Live load and latency over server-sent events ([metrics.md](metrics.md#dashboard)): turns and voice rooms now, top consumers, live events; CPU and memory by process group; voice delay and any stage as p50/p90/p99; LLM providers, tools, the stages of the voice wait, calls running at once, speech engine busy time, errors and fallbacks; waterfalls of the last turns. A 15 min / 1 hour / 24 hours switch; it pauses while the tab is hidden and reconnects with backoff |
| Settings | Eight categories, described below |
| Phrase playground | Sends a phrase to `/api/v1/parse` and shows whether it was addressed and which fast command it triggers; the last eight runs are listed beside it |
| Browser | The built-in browser from `/api/v1/browser`: running or not, engine (Chrome or Firefox), headless or headed, tabs in use of `max_tabs`; a field to open a page in a new tab; every tab with its id, title, address, owning conversation and idle time, with Live view and Close; the live view of the chosen tab (a screenshot per second while the page is visible, pause button) where a click on the frame clicks the page, keys and the wheel go to the page while the frame has focus, and a field types longer text. A notice shows when `[browser] enabled` is off. See [browser.md](browser.md) |
| MCP | Servers with state, transport, tool count, last error and retry time; add or edit a server in a side form (stdio or HTTP, args, env, headers, `${NAME}` secrets stored at once, hidden, deferred, timeout, capability, risk); Test connects to the unsaved form; each card lists the server's tools with a switch to disable one; remove. See [mcp.md](mcp.md) |
| Skills | Skills with tier, on/off and lock state; New skill and Edit open a side editor (name, description, on/off switch, instructions with a Markdown preview); builtin and installed skills open read-only with "Copy to workspace to edit"; duplicate; delete after a confirmation; install from a GitHub path or URL after a confirmation dialog with the preview and its SHA-256; the skills switched on in each conversation, with a button to switch one off. See [skills.md](skills.md) |
| Users | People of `acl.toml` with roles, linked accounts, language and time zone; add and edit in a side form, remove after a confirmation (never the last owner); unknown accounts that wrote recently with Add as person and Link to…; the guests switch. The Roles and access tab shows each role's holders and which tools it gets, and edits the ordered rules. Saves apply without a restart. See [users.md](users.md) |
| Soundpad | Sounds with a play preview, source, length and licence; rename, aliases and tags, removal; internet search (MyInstants, Freesound with a key) with previews and an Add button, a pasted link, a file upload, and the starter pack button. See [soundpad.md](soundpad.md) |
| Recordings | Voice rooms Sintra is in with Record and Stop buttons, storage used against `[recording] max_total_mb` with the time and age limits, and the recordings as cards (room, start, length, size, status, speakers, layer and marker counts). Opening one shows the multitrack player: every layer plays in step with mute, solo and volume, a waveform drawn from the peak file that seeks on click or with the arrow keys, downloads of each layer and the mix, and Play in a room (the mix, or the one soloed layer). Removal asks first in a confirmation dialog. See [recording.md](recording.md) |

### Settings categories

Settings are split into eight categories, shown as a vertical rail (icon, title
and a short summary) on wide screens and a select on narrow ones; the sidebar
lists them too, and `#/settings/<category>` opens one directly. Each
category is a masonry grid of cards, one card per group of related fields.

| Category | Cards and the keys they edit |
|---|---|
| Assistant | Persona (`[agent.persona]` name, character, default tone); Long-term memory (`[memory]` enabled, auto_remember, max_facts_per_person, prompt_budget_chars, prompt_facts); Conversation context (`[agent]` context_budget auto or fixed tokens, context_percent, default_context_window, active_skills_chars); Shared context (`[memory]` shared_context, shared_context_messages, shared_context_hours, shared_context_chars, shared_context_in_groups); History and summaries (`[agent]` history_messages, soft_compact_percent, summary_keep_messages) |
| Models | LLM fallback chain (`[[llm.providers]]`: reorder, remove, edit in a side sheet with presets, the models.dev picker, context window, key, ChatGPT sign-in, Test); Keys and tokens (every key and bot token the configuration names, with its status) |
| Voice | Listening (`[voice]` listen modes, names); Conversation (follow_up_seconds, follow_up_scope, chat_idle_minutes, barge_in_ms, barge_in_scope); Volume (volume_ceiling); Expressive speech (expressive, expressive_sounds); After a restart (restore, restore_max_age_minutes) |
| Speech engine | Hardware profile (`profile`); Voices (default voice per language and speaking rate, own Save through `PUT /api/v1/speech/voices/settings`); Speech recognition (final transcripts local or NVIDIA, language sent, time limit, own Save through `PUT /api/v1/speech/recognition`, with the warning that audio leaves the machine); NVIDIA key (`NVIDIA_API_KEY`, write-only); Voice library (every catalog voice with speaker, gender, quality, size, licence with non-commercial flagged, Download with progress, Preview at the chosen rate) |
| Media | Music sources (`[music] sources`, Spotify warning); a link to the Soundpad page |
| Automation | Everyday tools (`[tools] groups`, applied after a restart); Web search (`[tools.web]` provider order and switches, SearXNG URL); Scheduler (`[scheduler]` enabled, grace_seconds, max_jobs_per_person, timezone); Weather (`[tools.weather] default_location`); Search keys (Brave and Tavily key names, each with its stored key); Browser (`[browser] engine`, Chrome or Firefox, applied after a restart); links to the Schedule, Browser, MCP and Skills pages |
| Channels | Telegram and Discord (Connect switch, bot token, live state with the error reason, setup guide link); Who may talk to Sintra (where `acl.toml` sets access) |
| System | Configuration file (path of `sintra.toml`); Interface (theme and language of the dashboard, kept in the browser) |

All categories but the voices and recognition cards edit one draft. A save bar sticks to the bottom
of the window while the draft differs from the saved configuration; a
successful save shows a toast; Save sends `PUT /api/v1/config` and shows the validation
message on 422. Keys and bot tokens are the exception: they are stored at once
with `PUT /api/v1/secrets/{name}` (`TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN`
for the channels), removed with `DELETE`, and never read back. The API is
described in [api.md](api.md).

Channel states come from `GET /api/v1/status`, polled every three seconds while
the Overview or Settings is open, and once more right after a save or a stored
token. A badge shows `off`, `no token`, `connecting`, `connected` or `error`;
on error the reason the gateway reports is shown under the title. It never
contains the token. When a poll fails or gets no answer within six seconds,
the last states stay with a note that they may be out of date; the timer does
not start a new poll while one is pending, and an answer older than one
already shown is ignored. Under the Connect switch the live state is shown
only while the switch matches the saved setting; after a change it says the
change takes effect after Save. Setting up the bots is described in
[channels.md](channels.md).

The model picker hides models without tool calling and deprecated models by
default; both filters, and a free-only filter, can be switched in the list. A
model id that is not in the catalogue can be typed in. When models.dev cannot be
reached, or the preset has no catalogue entry (Ollama, llama.cpp, vLLM), the
field is a plain input.

## Layout

The sidebar is an inset panel that collapses to icons (Ctrl+B or the rail) and
opens as a sheet on a phone. At the top an instance menu shows the instance
name, version, hardware profile and a status dot; it opens uptime, channels and
MCP servers with links. The pages are grouped: Overview; Assistant: Chat,
Memory, Schedule; Voice and media: Soundpad, Recordings; Integrations:
Channels, MCP servers, Skills, Browser; Operations: Monitoring, Users, Phrase
playground, Settings. Items carry live counts (people with memory, active
jobs, sounds, recordings, connected channels and MCP servers, skills, browser
tabs, people in `acl.toml`), refreshed every minute and on navigation; a
warning dot marks a channel or server with a problem. Settings expands into
its eight categories. Search (Ctrl+K) and the documentation sit above the
owner menu, which holds the preferences and Sign out.

The header shows breadcrumbs (group, page and settings category), a gateway
badge (`GET /api/v1/status` every 15 seconds: online, connecting or
unreachable), the command menu, and the theme and language menus. The command
menu jumps to any page or settings category, switches the theme or the
language, opens the documentation, or signs out.

Every page starts with the same header: an icon tile, the title, one line on
what the page is for and its main actions, then a strip of three to five
counters (`StatStrip`) with a hint under each value. Below it the content uses
the layout that reads best:

- a bento grid (`BentoGrid`) for overviews: Overview, Channels;
- a list or table with a sticky side rail of tools on wide screens: Schedule,
  Memory, Skills (tier filter, installer, active skills), Soundpad (search,
  internet and upload), Users (unknown accounts, guests), Browser (live view
  beside the open form and tabs), Chat (session rail), Phrase playground;
- a masonry grid (`MasonryGrid`) for card collections and settings: settings
  categories, skills, roles, monitoring panels.

Grids follow the width of their container rather than the window, so the
sidebar does not squeeze them.

Motion is short (about 0.2 s) and calm, from `motion`: a page fades in from a
slight blur when it opens, counters count up, cards reveal in a short stagger,
the playground history slides in, and the gateway tile has a slow border beam
while online. One `MotionProvider` follows the system's reduced-motion
setting: transforms, counting and the beam stop, only fades remain.

Loading shows skeletons; a failed request shows an error state with Retry;
an empty list shows a framed empty state that says how to add the first item.
Actions such as cancelling a job, forgetting a fact, installing a skill or
saving a server confirm with a toast; removals ask first.

The interface is in Russian and English. The theme is light, dark or the
system setting (stored in the browser as `sintra.theme`).

## Build and serve

```bash
cd web
npm ci
npm run build
cd ..
export SINTRA_GATEWAY_TOKEN=$(openssl rand -hex 32)
./target/release/sintra serve --config configs/sintra.example.toml --web-dir web/dist
```

Open http://127.0.0.1:7400 and paste the token.

## Development

`npm run dev` starts Vite on port 5173 and proxies `/api` and `/healthz` to
`sintra serve` on `127.0.0.1:7400`, so run the gateway alongside it.

```bash
cd web
npm run typecheck
npm run lint
```

## Structure

```
web/src/
├── app/            # shell: navigation model, gateway status poll, command menu, routing
├── components/     # installed shadcn/ui blocks and primitives (see manifest)
├── features/
│   ├── auth/       # token sign-in and session
│   ├── browser/    # tab list, live view and its frame polling, open form
│   ├── channels/   # Channels page and tiles, channel status polling, state badge, channel list
│   ├── chat/       # conversation state, messages, tool steps
│   ├── memory/     # person picker, profile form, fact table
│   ├── metrics/    # Monitoring: stream client and store, charts, live panels, overview sparkline tiles
│   ├── overview/   # bento tiles: gateway hero, counters, provider table, upcoming jobs, watches, channels, MCP, listening; live-tiles slot (CPU and voice delay sparklines from metrics/)
│   ├── playground/ # phrase form and parse result
│   ├── recordings/ # rooms card, recording cards, multitrack player, waveform
│   ├── skills/     # skill list, install and active cards; editor/ side sheet with Markdown preview; domain/ draft rules
│   ├── users/      # people list, person sheet, unknown accounts, guests, role cards and rule editor; domain/ drafts
│   └── settings/
│       ├── domain/     # the config draft and list helpers
│       ├── keys/       # write-only key and bot token field, key status badge
│       ├── providers/  # chain list, preset picker, provider sheet, model picker, provider test
│       ├── categories/ # one page per category, composing the cards into grids
│       ├── recognition/ # final transcripts card and NVIDIA key card
│       ├── sections/   # the settings cards, one file per group of fields
│       ├── voices/     # default voices card, voice library card and their shared draft
│       ├── categories.ts     # category list and icons
│       └── settings-nav.tsx  # category tabs (select on narrow screens)
└── shared/
    ├── api/        # typed gateway client and zod schemas of the contract
    ├── i18n/       # en.json, ru.json; keys, tokens and channels in connections.<lang>.json; shell in shell.<lang>.json
    ├── lib/        # hooks, formatters, theme store, toasts, documentation links
    └── ui/         # page and header, bento and masonry grids, settings card, motion, empty state, skeleton, load error, status dot, menus
```

Responses are validated with zod against the gateway contract
(`crates/sintra-gateway`), so a version mismatch shows an error instead of a
broken screen.

## Component manifest

The UI is assembled from curated components; only composition, content and
wiring are hand-written.

| Slot | Component | Source | Install |
|---|---|---|---|
| Theme | amber-minimal | tweakcn | `npx shadcn@latest add https://tweakcn.com/r/themes/amber-minimal.json` |
| Sidebar (inset, collapses to icons, owner menu, instance menu from team-switcher) | sidebar-07 | shadcn/ui | `npx shadcn@latest add @shadcn/sidebar-07` |
| Sidebar search and docs links | sidebar-08 (nav-secondary) | shadcn/ui | `npx shadcn@latest add @shadcn/sidebar-08` |
| Count badges, settings submenu | sidebar (menu badge, menu action, sub menu), collapsible | shadcn/ui | installed with sidebar-07 |
| Stat tiles | dashboard-01 (section-cards) | shadcn/ui | `npx shadcn@latest add dashboard-01` |
| Counter strip under page headers (`StatStrip`) | custom | dashboard-01 section-cards folded into one bordered strip, `number-ticker` | composition of installed parts; no curated strip fits five counters with hints |
| Gateway tile beam | border-beam | Magic UI | `npx shadcn@latest add @magicui/border-beam` |
| Recordings storage gauge | animated-circular-progress-bar | Magic UI | `npx shadcn@latest add @magicui/animated-circular-progress-bar` |
| Empty states and sign-in backdrop | dot-pattern | Magic UI | `npx shadcn@latest add @magicui/dot-pattern` |
| Skill tier filter | toggle-group | shadcn/ui | `npx shadcn@latest add toggle-group` |
| Chat suggestions | prompt-suggestion | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/prompt-suggestion.json` |
| People list (Memory, Users) | avatar, item | shadcn/ui | installed earlier |
| Header breadcrumbs | breadcrumb | shadcn/ui | `npx shadcn@latest add breadcrumb` |
| Command menu | command (CommandDialog), kbd | shadcn/ui | `npx shadcn@latest add command kbd` |
| Theme, language and owner menus | dropdown-menu | shadcn/ui | `npx shadcn@latest add dropdown-menu` |
| Toasts | sonner | shadcn/ui | `npx shadcn@latest add sonner` |
| Sign-in page | login-04 | shadcn/ui | `npx shadcn@latest add @shadcn/login-04` |
| Settings category rail | tabs (vertical), select | shadcn/ui | installed earlier |
| Bento grid (Overview, Channels, Models, Recordings) | custom | composed from CSS grid and `card`; pattern of Magic UI `bento-grid` and dashboard-01 | Magic UI's bento card is a marketing block (hover CTA, fixed row height, hard-coded colours), so only the grid idea is used |
| Masonry grid (settings, skills, roles, monitoring) | custom | CSS multi-column layout (`columns-*`, `break-inside-avoid`) | Dice UI `masonry` and React Bits `Masonry` position items with JavaScript; plain CSS needs no dependency |
| Settings and info cards | card (SettingsCard wrapper) | shadcn/ui | installed earlier |
| Reveal on load, smooth reflow | blur-fade | Magic UI | `npx shadcn@latest add @magicui/blur-fade` (adds `motion`) |
| Counters | number-ticker | Magic UI | `npx shadcn@latest add @magicui/number-ticker` |
| Page fade, save bar, reduced motion | motion (`MotionConfig`, `AnimatePresence`) | motion | installed with the Magic UI items |
| Page header (icon tile), section header, status dot | custom | composed from typography and theme tokens | layout and a coloured dot, nothing to install |
| Empty and error states | empty | shadcn/ui | `npx shadcn@latest add @shadcn/empty` |
| Parse result rows | item | shadcn/ui | `npx shadcn@latest add @shadcn/item` |
| Loading indicators | spinner, skeleton | shadcn/ui | `npx shadcn@latest add @shadcn/spinner` |
| Errors | alert | shadcn/ui | `npx shadcn@latest add @shadcn/alert` |
| Provider table | table | shadcn/ui | installed with dashboard-01 |
| Settings tabs | tabs | shadcn/ui | `npx shadcn@latest add tabs` |
| Preset picker, model picker | command, dialog, popover | shadcn/ui | `npx shadcn@latest add command dialog popover` |
| Provider editor | sheet, select, field, input-group | shadcn/ui | `npx shadcn@latest add select` (sheet and field already installed; input-group comes with command) |
| Listening modes, sources, filters | checkbox, switch | shadcn/ui | `npx shadcn@latest add checkbox switch` |
| Multitrack player (Recordings) | custom | composed from `button`, `slider`, `tooltip`, `badge`, `select`, `separator` | searches for a waveform, an audio player and a mixer found only single-track players (AI Elements `audio-player`, shadcnblocks `audio-app-2`); none mutes, solos or syncs layers |
| Waveform (Recordings) | custom | SVG bars from the recorder's peak file, theme tokens | the free waveform items decode audio in the browser; the peak file is already on the server |
| Volume ceiling | slider | shadcn/ui | `npx shadcn@latest add slider` |
| Voice list, downloads, previews | table, badge, button, spinner, tooltip, skeleton, alert | shadcn/ui | installed earlier |
| Default voice and speed | card, field, select, slider | shadcn/ui | installed earlier |
| Channel cards (Settings) | card, switch, field, alert | shadcn/ui | installed earlier |
| Channel token field | input-group, button, badge (the provider key field, reused) | shadcn/ui | installed earlier |
| Channel state badge | badge, spinner | shadcn/ui | installed earlier |
| Channel list (Overview) | card, item | shadcn/ui | installed earlier |
| Chain rows | item, empty | shadcn/ui | installed earlier |
| Tools tab: groups, location, search providers | card, field, input, switch, item, button | shadcn/ui | installed earlier |
| Search key fields | input-group, button, badge (the provider key field, reused) | shadcn/ui | installed earlier |
| Schedule page | card, table, badge, button, spinner, alert, empty, skeleton | shadcn/ui | installed earlier |
| Scheduler settings | card, field, switch, input | shadcn/ui | installed earlier |
| Monitoring charts (areas, lines, stacked and ranked bars, sparklines) | chart (recharts 3) | shadcn/ui | `npx shadcn@latest add chart` |
| Monitoring window switch, stage picker, status | tabs, select, badge, status dot | shadcn/ui | installed earlier |
| Monitoring live panels, event log, turn waterfall, top consumers | custom | composed from `card`, `badge` and the chart palette | timing bars and lists over the stream; no curated block shows a trace waterfall |
| Chart colours | custom | the validated categorical palette of the dataviz reference, stepped for light and dark | checked with its validator for colour vision deficiencies |
| Memory page: person picker, profile form, fact table | card, select, field, input, table, badge, button, spinner, alert, empty, skeleton | shadcn/ui | installed earlier |
| Persona and memory settings | card, field, input, textarea, switch, select | shadcn/ui | installed earlier |
| ChatGPT sign-in (provider editor) | field, button, badge, alert, spinner, skeleton | shadcn/ui | installed earlier |
| MCP server cards and tool list | card, badge, item, switch, spinner, alert, empty, skeleton | shadcn/ui | installed earlier |
| MCP server form | sheet, field, input, select, switch, textarea, button, spinner | shadcn/ui | installed earlier |
| Skill list and install | card, item, badge, input, field, dialog, spinner, empty, skeleton | shadcn/ui | installed earlier |
| Skill editor | sheet, field, input, textarea, switch, tabs, markdown (prompt-kit, loaded on demand) | shadcn/ui, prompt-kit | installed earlier |
| Users page: people, unknown accounts, guests | item, badge, button, dropdown-menu, switch, checkbox, input-group, alert, tabs, SettingsCard, avatar | shadcn/ui | installed earlier |
| Person form | sheet, field, input, select, checkbox, alert | shadcn/ui | installed earlier |
| Role cards, rule editor | SettingsCard, badge, collapsible, item, select, textarea, input | shadcn/ui | installed earlier |
| Confirmation before deleting | alert-dialog (ConfirmAction wrapper) | shadcn/ui | `npx shadcn@latest add alert-dialog` |
| Browser page: tab list, live view, open form | card, item, badge, button, input, alert, spinner, empty, skeleton | shadcn/ui | installed earlier |
| Live view frame | custom | an `img` of the polled screenshot inside a focusable box | no curated remote-screen component; click, key and wheel forwarding is wiring |
| Save bar | custom | composed from button, spinner and alert | no curated sticky save bar for this stack fits a whole-form draft |
| Chat layout and scrolling | chat-container | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/chat-container.json` |
| Chat bubbles, Markdown, code | message (markdown, code-block) | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/message.json` |
| Chat input | prompt-input | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/prompt-input.json` |
| Tool call steps | tool | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/tool.json` |
| Typing indicator | loader | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/loader.json` |
| Markdown styles | typography | Tailwind | `npm install -D @tailwindcss/typography` |
| Fonts | Inter, JetBrains Mono, Source Serif 4 (the theme's fonts) | Fontsource (self-hosted) | `npm install @fontsource-variable/inter @fontsource-variable/jetbrains-mono @fontsource-variable/source-serif-4` |

The theme's fonts are self-hosted so the dashboard works without internet
access.

Changes to installed components, kept small:

- `tool`: section titles and the status badge come from props so they can be
  translated; state colours use theme tokens.
- `code-block`: shiki core with eight grammars (bash, json, python,
  typescript, tsx, rust, toml, yaml) and the JavaScript regex engine instead of
  the full bundle, which added about 10 MB of grammar chunks to `dist`; light
  and dark themes follow the app theme.
- `button`: defaults to `type="button"` so buttons inside forms do not submit.
- Theme: `--success` and `--warning` tokens added for live states; in dark
  mode `--accent` and `--sidebar-accent` are neutral greys instead of the
  preset's brown, so hover and selection do not compete with the amber primary.
- `prompt-suggestion`: `VariantProps` imported as a type.
- `sonner`: reads the app's own theme store instead of `next-themes`, which
  renders a script tag React warns about outside server rendering.
- `number-ticker`: counts on mount instead of on scroll into view, formats
  in the interface language, jumps to the value with reduced motion, and
  takes the text colour from the theme.
- `section-cards`: one `StatCard` per tile instead of a fixed row of four, so
  bento grids can place them; numbers count up.
- `section-cards`, `nav-main`, `nav-user`, `login-form`: demo content replaced
  by the pages, the owner menu and the token form.
- The chat screen is loaded on demand, so Markdown and highlighting stay out of
  the first download.

The latest page-by-page review, with fixed and open defects, is in
[ux-audit.md](ux-audit.md).
