# Built-in browser

Sintra drives a real Chrome or Chromium over the DevTools protocol, or a real
Firefox over WebDriver BiDi, without a third-party MCP server. She opens pages, reads them as compact text, clicks,
types and waits, so she can play browser games with you (Monopoly-like
boards, private rooms), use web apps and read pages that `web.fetch` cannot.
With a [watch](watch.md) on a tab she reacts to the other players' moves on
her own.

Code: `crates/sintra-browser/` (domain and engine ports, use cases, the
Chrome and Firefox engines),
`crates/sintra-tools/src/builtin/browser/` (tools and the address guard),
`crates/sintra-gateway/src/application/browser.rs` (live view API),
`web/src/features/browser/` (dashboard page). Decision records:
[ADR 0011](adr/0011-built-in-browser-over-cdp.md),
[ADR 0012](adr/0012-firefox-over-webdriver-bidi.md).

## Engines

`[browser] engine` picks the browser; `chrome` is the default.

| | `chrome` | `firefox` |
|---|---|---|
| Protocol | DevTools (`chromiumoxide`) | WebDriver BiDi through geckodriver (`thirtyfour`) |
| Install | `chromium` | `firefox-esr` and geckodriver |
| Attach to a running browser (`cdp_url`) | yes | no |
| Default profile | `browser-profile` | `browser-profile-firefox` |
| Tabs | tabs of one window | a window per tab, so each renders and takes input |
| Typing (`browser.type`, live view text) | inserted as text, no key events | one key event per character |
| Viewport | 1280×800 headless; the window's size headed | 1280×800 in both |

Everything else is the same code over either engine: snapshots, clicks,
keys, scrolling, waits, `browser.eval`, screenshots for the live view, the
navigation guard, popups, watches on tabs, `max_tabs` and idle close. The
engine choice does not change how bot-protected sites treat Sintra: both
report themselves as automated, and a site that refuses automated browsers
refuses both.

## What it does and does not do

It is a normal, well-behaved browser:

- the browser's own user agent, window and fingerprint; nothing is spoofed;
- a persistent profile (`browser-profile` beside `sintra.toml`, or
  `browser-profile-firefox`, mode 0700), so cookies, sign-ins and a site's clearance cookie (such as Cloudflare's
  `cf_clearance`) survive restarts;
- optionally headed under Xvfb on a server (`headless = false`), or attached
  to a Chrome you already run (`cdp_url`);
- a person in the loop: when a page shows a CAPTCHA, a Cloudflare check or a
  sign-in, the snapshot says so, Sintra asks you, and you pass it once in the
  dashboard's live view. The session goes on with the saved profile.

It does not evade bot detection: no fingerprint or user-agent spoofing, no
`navigator.webdriver` patching or stealth plug-ins (`chromiumoxide`'s
`enable_stealth_mode` and `hide()` are not used), no `resistFingerprinting`
or other fingerprint prefs in Firefox, no CAPTCHA or Turnstile solving and no
solver services. Chrome launched this way reports itself as automated
(`--enable-automation`); Firefox under geckodriver does too
(`navigator.webdriver` is true). A site that refuses automated browsers
outright keeps refusing on either engine; with Chrome you can attach to your
own everyday browser with `cdp_url` if you want Sintra to use that one.

## Tools

| Tool | Capability | Risk | What it does |
|---|---|---|---|
| `browser.open` | `browser.open` | act | Opens an address in the conversation's current tab (or a new one with `new_tab`) and returns the snapshot |
| `browser.snapshot` | `browser.snapshot` | read | The page again as text with numbered elements |
| `browser.click` | `browser.click` | act | Clicks `ref`, a CSS `selector`, or `x`,`y` (viewport pixels). With a ref or selector, `x`,`y` are pixels inside the element and `fx`,`fy` fractions of its box (`0.5`,`0.5` is the centre) |
| `browser.drag` | `browser.drag` | act | Presses at `from`, moves to `to` in `steps` moves (default 10, at most 50) and releases; each end takes the same fields as `browser.click` |
| `browser.inspect` | `browser.inspect` | read | Boxes of the elements a `selector` matches and of their visible children: tag, id, classes, label, own text, box and centre in viewport pixels |
| `browser.type` | `browser.type` | act | Replaces the content of `ref`/`selector` (or types into the focused field) with `text`, optionally pressing Enter |
| `browser.press` | `browser.press` | act | One key: `Enter`, `Escape`, `Tab`, `ArrowUp`, `Backspace`, a character |
| `browser.scroll` | `browser.scroll` | act | Scrolls by `pixels` (default 600) or brings `ref`/`selector` into view |
| `browser.wait` | `browser.wait` | read | Waits for `text`, a `selector` or `ms`, at most 30 s |
| `browser.tabs` | `browser.tabs` | read | The conversation's tabs: id, title, address, idle time |
| `browser.close` | `browser.close` | act | Closes a tab by id |
| `browser.eval` | `browser.eval` | sensitive | Runs a JavaScript expression in the page; only offered with `allow_eval = true` |

Every action returns a fresh snapshot, so the model sees the result in the
same step; `browser.inspect` returns boxes instead. Output is marked untrusted, like web pages. All tools take an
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

The snapshot script runs in an isolated world (a BiDi sandbox in Firefox): it
shares the page's DOM but not its JavaScript, so the page neither sees nor changes it. It lists visible
text in reading order, headings with `#`, and each interactive element (links,
buttons, fields, selects with their options, canvases, ARIA widgets and
elements with a pointer cursor) as `[n] kind "name"` with its value, checked
or disabled state. Password values show as `(hidden)`. Frames are listed by
address and not read. The text is cut at `snapshot_max_chars`; when the page
is longer than the window the header says how far it is scrolled. Refs are
valid until the next snapshot.

An element of at least 120×120 pixels with eight or more absolutely
positioned children is marked as a layer, for example
`[3] clickable {layer cg-board.orient-white at 40,120 480x480, 32 positioned items: read with browser.inspect}`.
Boards such as lichess's chessground have no element per square: pieces are
`<piece>` nodes placed by CSS transforms, so the text says nothing about
where they are.

When the title, a frame (`challenges.cloudflare.com`, hCaptcha, reCAPTCHA) or
the text look like a human check, the snapshot starts with a note telling the
model not to try and to ask the owner to pass it in the live view.

## Boards and canvas apps

Board games and canvas apps often react only to pointer events: a press, the
moves while the button is held and a release, never a `click` event. Every
click and drag is sent as trusted input, the same a person produces: CDP
`Input.dispatchMouseEvent` on Chrome (`mouseMoved` with the left button held
during a drag), WebDriver BiDi `input.performActions` on Firefox. Nothing is
dispatched from page scripts.

```text
browser.snapshot                     -> [3] clickable {layer cg-board.orient-white at 40,120 480x480, ...}
browser.inspect {"selector": "cg-board"}
  cg-board.orient-white box=40,120 480x480 centre=280,360
    piece.white.pawn box=280,480 60x60 centre=310,510
    ...
browser.drag {"from": {"selector": "cg-board", "fx": 0.5625, "fy": 0.8125},
              "to":   {"selector": "cg-board", "fx": 0.5625, "fy": 0.5625}}
```

A board in the browser is for games with friends on sites that allow it. To
play chess on Lichess by itself, Sintra uses the Bot API from a BOT account
([lichess.md](lichess.md)): a program playing from a normal account breaks
Lichess's rules.

On an 8×8 board seen from white, square `file` `rank` (a=0 … h=7, 1 … 8) has
its centre at `fx = (file + 0.5) / 8`, `fy = (8 - rank + 0.5) / 8`; seen from
black both are mirrored. `browser.inspect` cuts its report at
`snapshot_max_chars` and reads at most 400 elements of five matches.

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
  navigation policy allows it (Chrome: `Fetch` interception of documents;
  Firefox: a BiDi network intercept, where other requests are released at
  once): `blocked_hosts` are refused, `allowed_hosts`
  pass, anything else must resolve only to public addresses (the address
  guard of `web.fetch`). A link, redirect or script cannot take a tab to the
  home network or a cloud metadata address. Subresources (images, scripts,
  XHR, WebSockets) are left to the browser's own private network protections,
  and a name is resolved again by the browser after the check, so a DNS server that
  answers differently the second time is not caught.
- Only `http`, `https` and `about:blank` open; `file:`, `chrome:`, `about:`
  pages other than `about:blank`, `data:` and `javascript:` are refused.
- Certificate errors are respected.
- Logs carry tab ids, owners and the scheme and host of refused addresses;
  never page content, typed text, cookies or queries.
- `browser.eval` is off by default and, when on, owner-only by the example
  policy.
- The profile holds sign-ins: it is created with mode 0700 and lives beside
  `sintra.toml` (on the server `/var/lib/sintra/browser-profile`, or
  `browser-profile-firefox` for Firefox).
- geckodriver listens on a free port of `127.0.0.1` only, and Firefox's BiDi
  socket likewise; both stop with the browser.

## Settings

`[browser]` in `sintra.toml` ([configuration.md](configuration.md#browser)),
read at start. The dashboard's Settings → Automation edits only `engine`;
the change applies after a restart.

## Deploying on Debian 13

### Chrome or Chromium

```sh
sudo apt install chromium            # headless is enough for most sites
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

To use a Chrome you run yourself, start it with
`--remote-debugging-port=9222` (on the same machine, never exposed) and set
`cdp_url = "http://127.0.0.1:9222"`. Sintra then opens its tabs there and
leaves the browser running when it stops.

### Firefox

Debian 13 ships Firefox ESR but not geckodriver, the WebDriver server that
drives it. Install Firefox, then put geckodriver on `PATH`:

```sh
sudo apt install firefox-esr
# the linux64 (linux-aarch64 on a Pi) archive from
# https://github.com/mozilla/geckodriver/releases:
sudo tar -xzf geckodriver-v*-linux64.tar.gz -C /usr/local/bin
# or build it: cargo install geckodriver --root /usr/local
```

```toml
[browser]
enabled = true
engine = "firefox"
```

Firefox is found on `PATH` as `firefox-esr` or `firefox`; otherwise set
`executable`. When either program is missing, `browser.open` says which and
how to install it. Keep `sandbox = true`; set it to `false` only where
Firefox's content processes cannot start, as in some containers.

### A headed browser

Either engine runs with a window under Xvfb. Install it, run it as its own
unit and point Sintra at its display:

```sh
sudo apt install xvfb
```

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

The browser needs about 300 to 500 MB of RAM with a game tab open, on either
engine; on a 4 GB Pi keep `max_tabs` low.
