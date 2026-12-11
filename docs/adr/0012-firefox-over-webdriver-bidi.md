# 0012. Firefox as a second browser engine, over WebDriver BiDi

- Status: accepted
- Date: 2026-12-11

## Context
The owner wants the built-in browser ([ADR 0011](0011-built-in-browser-over-cdp.md))
to run on Firefox as well as Chrome. Firefox no longer supports the DevTools
protocol; it is driven through WebDriver, classic or BiDi. Every
feature of the Chrome engine has to keep working: snapshots from an isolated
world, real input events, screenshots for the live view, the navigation
guard on every document request, popups, tab watches, idle close and
`max_tabs`.

Candidates, checked on crates.io in December 2026:

- `thirtyfour` 0.38.3 (MIT or Apache-2.0, released 2026-11-14, about 730
  thousand downloads in 90 days): classic WebDriver plus typed WebDriver BiDi
  bindings behind a `bidi` feature, over tokio, reqwest 0.13 and
  tokio-tungstenite. It needs geckodriver.
- `fantoccini` 0.22.2 (MIT or Apache-2.0, 2026-11-15, about 640 thousand):
  classic WebDriver only. Classic has no request interception and no isolated
  world, so the guard would only see addresses Sintra itself opens (a link
  or redirect would escape it, or need a filtering proxy), Sintra's scripts
  would run in the page's own JavaScript, and the live view would poll
  screenshots the same way.
- Dedicated BiDi clients (`webdriverbidi` 0.5.0, `webdriver-bidi` 0.1.0,
  `ferridriver`): a few hundred downloads each, months old or younger.

## Decision
- `[browser] engine = "chrome" | "firefox"`, `chrome` by default. The
  application layer drives pages through two domain ports, `BrowserSession`
  and `PageDriver`, with small primitives (navigate, evaluate in a world,
  click, insert text, press, wheel, screenshot); snapshots, waits, locating
  elements and the live view are written once over them. `chromiumoxide`
  and `thirtyfour` implement the ports.
- Firefox runs through geckodriver with the `webSocketUrl` capability, so
  the session speaks BiDi: tabs are `browsingContext` windows, Sintra's
  scripts run in a `script.evaluate` sandbox, input uses `input.performActions`,
  screenshots `browsingContext.captureScreenshot` as JPEG, and one
  `network.addIntercept` holds every request until the policy has checked
  the navigations among them. Popups arrive as `contextCreated` events with
  an `originalOpener`.
- geckodriver and Firefox are found on `PATH` (`firefox-esr` first, as
  Debian 13 ships), or Firefox through `executable`. geckodriver uses
  Sintra's profile in place (`-profile`), so sign-ins persist; each engine
  has its own default profile directory.
- No evasion on Firefox either: `navigator.webdriver` stays true, no
  `resistFingerprinting` or other fingerprint prefs, no CAPTCHA solving.

## Consequences
- Both engines pass the same integration test against a local game page.
- geckodriver is one more program to install; Debian 13 does not package it.
  A missing Firefox or geckodriver is a clear error with install hints.
- Attaching to a running browser (`cdp_url`) stays Chrome-only.
- BiDi cannot intercept documents alone, so every Firefox request makes a
  round trip to Sintra; subresources are released without a check.
- Typing on Firefox sends a key event per character, where Chrome inserts
  text without key events; pages that listen to keys see more on Firefox.
- `thirtyfour` adds tokio-tungstenite 0.30 beside the workspace's 0.29.
- The engine choice does not change how bot-protected sites treat an
  automated browser.
