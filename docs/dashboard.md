# Web dashboard

A single-page app in `web/`, served by `sintra serve` from the same address as
the API. Node.js is needed only to build it; the Pi runs the Rust binary alone.

## Screens

| Screen | Shows |
|---|---|
| Sign in | Asks for `SINTRA_GATEWAY_TOKEN`; the token is kept in the browser's localStorage. Language and theme can be switched before signing in |
| Overview | Four status cards (gateway version, profile and uptime; chat channels connected; LLM providers with a key; installed voices and speaking rate), the LLM fallback chain with key status, the next active scheduled jobs, the live state of each chat channel, MCP servers with their state, listening modes, volume ceiling and music sources. Voices and the schedule are optional: if either request fails the rest still shows |
| Chat | Talks to the agent through `/api/v1/chat` as the owner: Markdown replies, provider, model, tokens and time under each reply, tool calls with their status, arguments and result; New chat forgets the session |
| Schedule | Every timer, alarm, reminder and agent task from `/api/v1/schedule`: kind, text and repeat rule, recipient and who made it, next run in the job's zone, where it reports, state; active jobs can be cancelled. A notice shows when `[scheduler] enabled` is off. Below, the Watches card from `/api/v1/watches`: label, browser tab, address and path, interval and changes, the instruction, owner and where it speaks, end time and state; active watches can be stopped |
| Memory | People from `acl.toml` and anyone with stored memory; for the chosen person the profile (name to use, home city, time zone with the `acl.toml` zone as a hint, tone, language, «ты»/«вы», reply length) saved with its own button, and the facts with key, source and date, pin and forget, and a row to add one. See [memory.md](memory.md) |
| Phrase playground | Sends a phrase to `/api/v1/parse` and shows whether it was addressed and which fast command it triggers |
| Settings: providers | The LLM fallback chain: reorder, remove, edit; add from a preset or a custom endpoint; pick a model from models.dev with its capabilities; override its context window; store or remove a key; Test sends the current values, saved or not, to `/api/v1/providers/test` |
| Settings: voice | Listening modes, names Sintra answers to, volume ceiling |
| Settings: voices | Every catalog voice per language with speaker, gender, quality, size, dataset licence (non-commercial flagged) and installed state; Download runs in the background and shows its percentage; Preview speaks the language's sample sentence at the chosen speed; the default voice per language and a speed slider are saved with their own button through `PUT /api/v1/speech/voices/settings` and apply at the engine's next start |
| Settings: recognition | Final transcripts on this machine or from NVIDIA's hosted Whisper large-v3, with a warning that utterance audio leaves the machine, the `NVIDIA_API_KEY` field (write-only, like provider keys) with a link to get a free key, the language sent (the speaker's or detected) and the time limit; saved through `PUT /api/v1/speech/recognition`, applied at the engine's next start |
| Settings: music | Enabled sources; Spotify shows a policy warning |
| Settings: channels | Telegram and Discord: the Connect switch, the bot token (store or remove), the live state with the error reason, and a link to the setup guide |
| Settings: tools | Everyday tool groups (switch on or off, applied after a restart), the home location, web search providers in order (reorder, switch off), the SearXNG URL, and the search key names with their status (store or remove a key) |
| Settings: schedule | `[scheduler]`: on or off, grace period, active jobs per person, default time zone; applied after a restart |
| Browser | The built-in browser from `/api/v1/browser`: running or not, headless or headed, tabs in use of `max_tabs`; a field to open a page in a new tab; every tab with its id, title, address, owning conversation and idle time, with Live view and Close; the live view of the chosen tab (a screenshot per second while the page is visible, pause button) where a click on the frame clicks the page, keys and the wheel go to the page while the frame has focus, and a field types longer text. A notice shows when `[browser] enabled` is off. See [browser.md](browser.md) |
| MCP | Servers with state, transport, tool count, last error and retry time; add or edit a server in a side form (stdio or HTTP, args, env, headers, `${NAME}` secrets stored at once, hidden, deferred, timeout, capability, risk); Test connects to the unsaved form; each card lists the server's tools with a switch to disable one; remove. See [mcp.md](mcp.md) |
| Skills | Skills with tier, source and lock state; install from a GitHub path or URL after a confirmation dialog with the preview and its SHA-256; remove installed ones; the skills switched on in each conversation, with a button to switch one off. See [skills.md](skills.md) |
| Soundpad | Sounds with a play preview, source, length and licence; rename, aliases and tags, removal; internet search (MyInstants, Freesound with a key) with previews and an Add button, a pasted link, a file upload, and the starter pack button. See [soundpad.md](soundpad.md) |
| Settings: persona | `[agent.persona]` (name, character, default tone), `[memory]` (on or off, remember without being asked, facts per person, prompt budget, matching facts per reply, the shared context across conversations and its group rule) and the conversation context of `[agent]` (history budget, auto or fixed, share of the window, window of an unknown model, messages kept, background summary threshold, messages kept word for word, characters of switched-on skills) |
| Settings: general | Hardware profile (`pi4`, `pi5`, `desktop`, `server` or `auto`) and the path of `sintra.toml` |

Settings sections are listed beside the form in four groups (Assistant, Speech
and music, Connections, System); on a narrow screen the list becomes a select
above the form. All sections edit one draft. A save bar sticks to the bottom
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

The sidebar groups the pages (Overview; Assistant: Chat, Memory, Schedule,
Phrase playground; Extensions: MCP servers, Skills, Soundpad; System: Settings) and
Phrase playground; Extensions: MCP servers, Skills, Browser; System: Settings) and
collapses to icons; on a phone it opens as a sheet. The header shows
breadcrumbs, a gateway badge (`GET /api/v1/status` every 15 seconds: online,
connecting or unreachable), the command menu, and the theme and language
menus. The owner menu at the bottom of the sidebar holds the same preferences,
the documentation link and Sign out.

The command menu opens with Ctrl+K (⌘K on a Mac) or the search button: it
jumps to any page, switches the theme or the language, opens the
documentation, or signs out.

Every page has the same header (title, one line on what it is for, its main
actions), skeletons while loading, an error state with Retry, and an empty
state that says how to add the first item. Actions such as cancelling a job,
forgetting a fact, installing a skill or saving a server confirm with a toast.

The interface is in Russian and English. The theme is light, dark or the
system setting (stored in the browser as `sintra.theme`); animations stop
when the system asks for reduced motion.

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
│   ├── channels/   # channel status polling, state badge, channel list
│   ├── chat/       # conversation state, messages, tool steps
│   ├── memory/     # person picker, profile form, fact table
│   ├── overview/   # status cards, provider table, upcoming jobs, channels, MCP and listening cards
│   ├── playground/ # phrase form and parse result
│   └── settings/
│       ├── domain/     # the config draft and list helpers
│       ├── keys/       # write-only key and bot token field, key status badge
│       ├── providers/  # chain list, preset picker, provider sheet, model picker, provider test
│       ├── sections/   # voice, music, channels, tools, persona, context and general sections
│       └── settings-nav.tsx  # grouped section list (select on phones)
└── shared/
    ├── api/        # typed gateway client and zod schemas of the contract
    ├── i18n/       # en.json, ru.json; keys, tokens and channels in connections.<lang>.json; shell in shell.<lang>.json
    ├── lib/        # hooks, formatters, theme store, toasts, documentation links
    └── ui/         # page and page header, empty state, skeleton, load error, status dot, theme and language menus
```

Responses are validated with zod against the gateway contract
(`crates/sintra-gateway`), so a version mismatch shows an error instead of a
broken screen.

## Component manifest

The UI is assembled from curated components; only composition, content and
wiring are hand-written.

| Slot | Component | Source | Install |
|---|---|---|---|
| Theme | vercel | tweakcn | `npx shadcn@latest add https://tweakcn.com/r/themes/vercel.json` |
| Sidebar (collapses to icons, owner menu) | sidebar-07 | shadcn/ui | `npx shadcn@latest add @shadcn/sidebar-07` |
| Stat cards | dashboard-01 (section-cards) | shadcn/ui | `npx shadcn@latest add dashboard-01` |
| Header breadcrumbs | breadcrumb | shadcn/ui | `npx shadcn@latest add breadcrumb` |
| Command menu | command (CommandDialog), kbd | shadcn/ui | `npx shadcn@latest add command kbd` |
| Theme, language and owner menus | dropdown-menu | shadcn/ui | `npx shadcn@latest add dropdown-menu` |
| Toasts | sonner | shadcn/ui | `npx shadcn@latest add sonner` |
| Sign-in page | login-03 | shadcn/ui | `npx shadcn@latest add @shadcn/login-03` |
| Settings section list | tabs (vertical, line), select | shadcn/ui | installed earlier |
| Page header, status dot | custom | composed from typography and theme tokens | layout and a coloured dot, nothing to install |
| Empty and error states | empty | shadcn/ui | `npx shadcn@latest add @shadcn/empty` |
| Parse result rows | item | shadcn/ui | `npx shadcn@latest add @shadcn/item` |
| Loading indicators | spinner, skeleton | shadcn/ui | `npx shadcn@latest add @shadcn/spinner` |
| Errors | alert | shadcn/ui | `npx shadcn@latest add @shadcn/alert` |
| Provider table | table | shadcn/ui | installed with dashboard-01 |
| Settings tabs | tabs | shadcn/ui | `npx shadcn@latest add tabs` |
| Preset picker, model picker | command, dialog, popover | shadcn/ui | `npx shadcn@latest add command dialog popover` |
| Provider editor | sheet, select, field, input-group | shadcn/ui | `npx shadcn@latest add select` (sheet and field already installed; input-group comes with command) |
| Listening modes, sources, filters | checkbox, switch | shadcn/ui | `npx shadcn@latest add checkbox switch` |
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
| Memory page: person picker, profile form, fact table | card, select, field, input, table, badge, button, spinner, alert, empty, skeleton | shadcn/ui | installed earlier |
| Persona and memory settings | card, field, input, textarea, switch, select | shadcn/ui | installed earlier |
| ChatGPT sign-in (provider editor) | field, button, badge, alert, spinner, skeleton | shadcn/ui | installed earlier |
| MCP server cards and tool list | card, badge, item, switch, spinner, alert, empty, skeleton | shadcn/ui | installed earlier |
| MCP server form | sheet, field, input, select, switch, textarea, button, spinner | shadcn/ui | installed earlier |
| Skill list and install | card, item, badge, input, field, dialog, spinner, empty, skeleton | shadcn/ui | installed earlier |
| Browser page: tab list, live view, open form | card, item, badge, button, input, alert, spinner, empty, skeleton | shadcn/ui | installed earlier |
| Live view frame | custom | an `img` of the polled screenshot inside a focusable box | no curated remote-screen component; click, key and wheel forwarding is wiring |
| Save bar | custom | composed from button, spinner and alert | no curated sticky save bar for this stack fits a whole-form draft |
| Chat layout and scrolling | chat-container | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/chat-container.json` |
| Chat bubbles, Markdown, code | message (markdown, code-block) | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/message.json` |
| Chat input | prompt-input | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/prompt-input.json` |
| Tool call steps | tool | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/tool.json` |
| Typing indicator | loader | prompt-kit | `npx shadcn@latest add https://prompt-kit.com/c/loader.json` |
| Markdown styles | typography | Tailwind | `npm install -D @tailwindcss/typography` |
| Fonts | Geist, Geist Mono | Fontsource (self-hosted) | `npm install @fontsource-variable/geist @fontsource-variable/geist-mono` |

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
- Theme: `--success` and `--warning` tokens added for live states, which the
  black and white preset has no colour for.
- `sonner`: reads the app's own theme store instead of `next-themes`, which
  renders a script tag React warns about outside server rendering.
- `section-cards`, `nav-main`, `nav-user`, `login-form`: demo content replaced
  by the pages, the owner menu and the token form.
- The chat screen is loaded on demand, so Markdown and highlighting stay out of
  the first download.
