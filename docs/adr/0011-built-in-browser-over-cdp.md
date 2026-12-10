# 0011. A built-in browser over the DevTools protocol, without evasion

- Status: accepted
- Date: 2026-12-10

## Context
The owner wants Sintra to play browser games with friends (Monopoly-like
boards, private rooms) and use pages that need scripts or a sign-in, without
a third-party browser MCP server. `web.fetch` reads static HTML only. Many
ordinary sites sit behind Cloudflare, which challenges automated clients.
Two Rust DevTools clients are maintained: `chromiumoxide` (async on tokio,
MIT or Apache-2.0, 0.9.1 of February 2026, about 2.7 million downloads in 90
days, no OpenSSL; its HTTP client is the workspace's reqwest 0.13 without
default features) and `headless_chrome` (blocking, a thread per connection).

## Decision
- A new crate `sintra-browser` drives a real Chrome or Chromium through
  `chromiumoxide` with default features off. It launches the browser with a
  persistent profile beside `sintra.toml` (mode 0700), headless by default,
  headed under Xvfb when configured, or attaches to a running browser through
  `cdp_url`.
- The model reads pages as a compact text snapshot with numbered elements,
  made by a script in an isolated world, and acts by number with real input
  events. Tabs belong to conversations. Screenshots go to the dashboard's live
  view only; the LLM layer carries text.
- Every document request passes a navigation policy: configured blocked and
  allowed hosts, then the public-address guard of `web.fetch`.
- No evasion: the browser keeps its own user agent and fingerprint, reports
  itself as automated, and nothing patches `navigator.webdriver`, spoofs
  fingerprints or solves CAPTCHAs. Human checks and sign-ins are passed by the
  owner in the live view, once; the profile keeps the result.
- A watch may read an open tab instead of an address, so the agent reacts to
  other players' moves.

## Consequences
- Sites that allow a normal browser work, including after a one-time check
  by the owner. Sites that block automation outright stay blocked; attaching
  to the owner's own browser is the supported way around that.
- Chrome adds 300 to 500 MB of RAM while a tab is open; it starts on the
  first `browser.open` and quits when idle.
- Subresource requests and DNS rebinding after the check are left to
  Chrome's private network protections.
- `chromiumoxide`'s generated protocol bindings add a minute to a clean build.
