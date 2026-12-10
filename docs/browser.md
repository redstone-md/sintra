# Built-in browser

Sintra drives a real Chrome or Chromium over the DevTools protocol, without a
third-party MCP server. She opens pages, reads them as compact text, clicks,
types and waits, so she can play browser games with you (Monopoly-like
boards, private rooms), use web apps and read pages that `web.fetch` cannot.
With a [watch](watch.md) on a tab she reacts to the other players' moves on
her own.

Code: `crates/sintra-browser/` (domain, use cases, DevTools layer),
`crates/sintra-tools/src/builtin/browser/` (tools and the address guard),
`crates/sintra-gateway/src/application/browser.rs` (live view API),
`web/src/features/browser/` (dashboard page). Decision record:
[ADR 0011](adr/0011-built-in-browser-over-cdp.md).

## What it does and does not do

It is a normal, well-behaved browser:

- the browser's own user agent, window and fingerprint; nothing is spoofed;
- a persistent profile (`browser-profile` beside `sintra.toml`, mode 0700),
  so cookies, sign-ins and a site's clearance cookie (such as Cloudflare's
  `cf_clearance`) survive restarts;
- optionally headed under Xvfb on a server (`headless = false`), or attached
  to a browser you already run (`cdp_url`);
- a person in the loop: when a page shows a CAPTCHA, a Cloudflare check or a
  sign-in, the snapshot says so, Sintra asks you, and you pass it once in the
  dashboard's live view. The session goes on with the saved profile.

It does not evade bot detection: no fingerprint or user-agent spoofing, no
`navigator.webdriver` patching or stealth plug-ins (`chromiumoxide`'s
`enable_stealth_mode` and `hide()` are not used), no CAPTCHA or Turnstile
solving and no solver services. Chrome launched this way reports itself as
automated (`--enable-automation`). A site that refuses automated browsers
outright keeps refusing; attach to your own everyday browser with `cdp_url`
if you want Sintra to use that one.

## Tools

| Tool | Capability | Risk | What it does |
|---|---|---|---|
| `browser.open` | `browser.open` | act | Opens an address in the conversation's current tab (or a new one with `new_tab`) and returns the snapshot |
| `browser.snapshot` | `browser.snapshot` | read | The page again as text with numbered elements |
| `browser.click` | `browser.click` | act | Clicks `ref`, a CSS `selector`, or `x`,`y` (viewport pixels; with a ref, an offset inside it, e.g. a canvas square) |
| `browser.type` | `browser.type` | act | Replaces the content of `ref`/`selector` (or types into the focused field) with `text`, optionally pressing Enter |
| `browser.press` | `browser.press` | act | One key: `Enter`, `Escape`, `Tab`, `ArrowUp`, `Backspace`, a character |
| `browser.scroll` | `browser.scroll` | act | Scrolls by `pixels` (default 600) or brings `ref`/`selector` into view |
| `browser.wait` | `browser.wait` | read | Waits for `text`, a `selector` or `ms`, at most 30 s |
| `browser.tabs` | `browser.tabs` | read | The conversation's tabs: id, title, address, idle time |
| `browser.close` | `browser.close` | act | Closes a tab by id |
| `browser.eval` | `browser.eval` | sensitive | Runs a JavaScript expression in the page; only offered with `allow_eval = true` |

Every action returns a fresh snapshot, so the model sees the result in the
same step. Output is marked untrusted, like web pages. All tools take an
optional `tab` (such as `t2`); without it they act on the conversation's
most recently used tab.

Tabs belong to the conversation that opened them (`discord:123`,
`dashboard:<session>`, or the person when a turn has no conversation): two
rooms never act on each other's tabs. Tabs a page opens itself (popups,
`target=_blank`) join the opener's conversation behind the same guard.
`max_tabs` counts all tabs together. A tab unused for `idle_close_minutes` is
closed, and the browser quits once no tab is left for that long; it starts
again with the next `browser.open`. A watch reading a tab counts as use.

The example `acl.toml` gives members none of these: `browser.*` is not covered
by `web.*`, so only the owner (`*`) has them until a rule names them.

## Snapshots

```text
Tab t1 · Tiny board · http://127.0.0.1:8080/
---
# Tiny board
Your move
[1] clickable "Cell 1" [2] clickable "Cell 2" [3] clickable "Cell 3"
[4] textbox "Say something" [5] button "Send"
[6] link "Rules" -> /rules
```

The snapshot script runs in an isolated world: it shares the page's DOM but
not its JavaScript, so the page neither sees nor changes it. It lists visible
text in reading order, headings with `#`, and each interactive element (links,
buttons, fields, selects with their options, canvases, ARIA widgets and
elements with a pointer cursor) as `[n] kind "name"` with its value, checked
or disabled state. Password values show as `(hidden)`. Frames are listed by
address and not read. The text is cut at `snapshot_max_chars`; when the page
is longer than the window the header says how far it is scrolled. Refs are
valid until the next snapshot.

When the title, a frame (`challenges.cloudflare.com`, hCaptcha, reCAPTCHA) or
the text look like a human check, the snapshot starts with a note telling the
model not to try and to ask the owner to pass it in the live view.

## Live view

The dashboard's **Browser** page (Extensions group) lists every tab with its
conversation and idle time, opens a page in a new dashboard tab, and shows a
live view of the chosen tab: a JPEG screenshot per second while the page is
visible (pause it with the button). Clicks on the frame are sent as fractions
of its size and land at the same spot in the page; while the frame has focus,
keys and the mouse wheel go to the page; the text field types longer text
into the focused field. Use it to pass a check or sign in, then tell Sintra to
carry on. API: [api.md](api.md#browser).

## Watching a tab

`watch.create` takes `tab` instead of `url`: the watch then reads that open
tab as it is now, with the same extractions as a web watch (`selector` over
the tab's current HTML, `regex`, or the visible text when none is given). In
a game, set it on the part that changes when someone moves:

```text
browser.open {"url": "https://game.example/room/ABC"}
watch.create {"tab": "t1", "selector": "#log li", "label": "game",
              "instruction": "we play together, I am blue; on my turn make my move and say it"}
```

The watch checks at its interval ([watch.md](watch.md#limits)), and on a
change the agent gets a note in the conversation, acts with the browser tools
and speaks. The tab must belong to the conversation that creates the watch.

## Security

- Every document request of a tab, top-level and in frames, is held until the
  navigation policy allows it: `blocked_hosts` are refused, `allowed_hosts`
  pass, anything else must resolve only to public addresses (the address
  guard of `web.fetch`). A link, redirect or script cannot take a tab to the
  home network or a cloud metadata address. Subresources (images, scripts,
  XHR, WebSockets) are left to Chrome's own private network protections, and
  a name is resolved again by Chrome after the check, so a DNS server that
  answers differently the second time is not caught.
- Only `http`, `https` and `about:blank` open; `file:`, `chrome:`, `data:` and
  `javascript:` are refused.
- Certificate errors are respected.
- Logs carry tab ids, owners and the scheme and host of refused addresses;
  never page content, typed text, cookies or queries.
- `browser.eval` is off by default and, when on, owner-only by the example
  policy.
- The profile holds sign-ins: it is created with mode 0700 and lives beside
  `sintra.toml` (on the server `/var/lib/sintra/browser-profile`).

## Settings

`[browser]` in `sintra.toml` ([configuration.md](configuration.md#browser)),
read at start; the dashboard does not edit it.

## Deploying on Debian 13

Install the browser (and Xvfb for a headed browser):

```sh
sudo apt install chromium            # headless is enough for most sites
sudo apt install xvfb                # only for headless = false
```

Chromium lands at `/usr/bin/chromium` and is found on `PATH`; otherwise set
`executable`. Enable it:

```toml
[browser]
enabled = true
```

Chrome's sandbox works for the unprivileged `sintra` service user; keep
`sandbox = true`. Only when Sintra runs as root (containers) set
`sandbox = false`.

For a headed browser under Xvfb, run Xvfb as its own unit and point Sintra at
its display:

```ini
# /etc/systemd/system/sintra-xvfb.service
[Unit]
Description=Virtual display for Sintra's browser

[Service]
User=sintra
ExecStart=/usr/bin/Xvfb :99 -screen 0 1280x800x24 -nolisten tcp
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```ini
# systemctl edit sintra
[Unit]
Wants=sintra-xvfb.service
After=sintra-xvfb.service
```

```toml
[browser]
enabled = true
headless = false
display = ":99"
```

The browser needs about 300 to 500 MB of RAM with a game tab open; on a 4 GB
Pi keep `max_tabs` low.

To use a browser you run yourself, start it with
`--remote-debugging-port=9222` (on the same machine, never exposed) and set
`cdp_url = "http://127.0.0.1:9222"`. Sintra then opens its tabs there and
leaves the browser running when it stops.
