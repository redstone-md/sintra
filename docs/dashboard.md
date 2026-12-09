# Web dashboard

A single-page app in `web/`, served by `sintra serve` from the same address as
the API. Node.js is needed only to build it; the Pi runs the Rust binary alone.

## Screens

| Screen | Shows |
|---|---|
| Sign in | Asks for `SINTRA_GATEWAY_TOKEN`; the token is kept in the browser's localStorage |
| Overview | Status and uptime, hardware profile, the LLM fallback chain with key status, listening modes, volume ceiling, music sources |
| Phrase playground | Sends a phrase to `/api/v1/parse` and shows whether it was addressed and which fast command it triggers |

The interface is in Russian and English (switch in the header) and follows the
system light or dark theme.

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
├── app/            # shell: sidebar, header, routing between screens
├── components/     # installed shadcn/ui blocks and primitives (see manifest)
├── features/
│   ├── auth/       # token sign-in and session
│   ├── overview/   # stat cards, provider table, listening card
│   └── playground/ # phrase form and parse result
└── shared/
    ├── api/        # typed gateway client and zod schemas of the contract
    ├── i18n/       # en.json, ru.json
    ├── lib/        # hooks and formatters
    └── ui/         # shared states (load error)
```

Responses are validated with zod against the gateway contract
(`crates/sintra-gateway`), so a version mismatch shows an error instead of a
broken screen.

## Component manifest

The UI is assembled from curated components; only composition, content and
wiring are hand-written.

| Slot | Component | Source | Install |
|---|---|---|---|
| Theme | cosmic-night | tweakcn | `npx shadcn@latest add https://tweakcn.com/r/themes/cosmic-night.json` |
| Shell, sidebar, header, stat cards | dashboard-01 | shadcn/ui | `npx shadcn@latest add dashboard-01` |
| Sign-in form | login-05 | shadcn/ui | `npx shadcn@latest add @shadcn/login-05` |
| Empty and error states | empty | shadcn/ui | `npx shadcn@latest add @shadcn/empty` |
| Parse result rows | item | shadcn/ui | `npx shadcn@latest add @shadcn/item` |
| Loading indicators | spinner, skeleton | shadcn/ui | `npx shadcn@latest add @shadcn/spinner` |
| Errors | alert | shadcn/ui | `npx shadcn@latest add @shadcn/alert` |
| Provider table | table | shadcn/ui | installed with dashboard-01 |
| Fonts | Inter, JetBrains Mono | Fontsource (self-hosted) | `npm install @fontsource-variable/inter @fontsource-variable/jetbrains-mono` |

The theme's fonts are self-hosted so the dashboard works without internet
access.
