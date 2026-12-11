# Everyday tools

Tools the model calls to answer everyday questions: web search and pages,
weather, a calculator with units, currencies, personal notes and lists, and the
time in other cities. The model picks the tool from its description; there is
no fast path that skips the model. Replies are short sentences in the asker's
language (Russian or English), so they read well aloud.

Settings: [`[tools]` in configuration.md](configuration.md#tools) or the
**Tools** tab of the dashboard. The code lives in
`crates/sintra-tools/src/builtin/<group>/`, one module per group.

## Groups and tools

| Group | Tool | Capability | Risk | Asks |
|---|---|---|---|---|
| `web` | `web.search` | `web.search` | read | SearXNG, Brave, Tavily or DuckDuckGo |
| `web` | `web.fetch` | `web.fetch` | read | the page's own site |
| `web` | `http.request` | `http.request` | exfil | the API's own site |
| `weather` | `weather.now`, `weather.forecast` | same as the name | read | Open-Meteo (no key) |
| `calc` | `calc` | `calc` | read | nobody: computed on the device |
| `calc` | `currency.convert` | `currency.convert` | read | Frankfurter (ECB) and open.er-api.com |
| `notes` | `note.add`, `note.list`, `note.delete` | same as the name | act (`note.list`: read) | nobody: `sintra.db` |
| `notes` | `list.add`, `list.show`, `list.remove`, `list.clear` | same as the name | act (`list.show`: read) | nobody: `sintra.db` |
| `clock` | `time.world` | `time.world` | read | Open-Meteo geocoding |
| `sound` | `sound.play`, `sound.list`, `sound.search`, `sound.fetch` | same as the name | act (`list`, `search`: read) | MyInstants, Freesound, the link's site |
| voice | `recording.start`, `recording.stop`, `recording.list`, `recording.play` | same as the name | act (`list`: read) | nobody: files on the device |
| `[memory]` | `memory.remember`, `memory.recall`, `memory.forget`, `memory.list`, `profile.set` | same as the name | act (`recall`, `list`: read) | nobody: `sintra.db` |

`time.now` (the asker's profile time zone, else the local time, or a named
IANA zone) is always on. The memory tools follow `[memory] enabled` rather
than a group and are described in [memory.md](memory.md). Capabilities are
checked by `acl.toml` like any tool: the example policy gives members the
weather, calc, currency, web, note, list, memory and profile tools; guests get only `time.*`.
`http.request` is outside `web.*`: it sends data with any method, so only a
rule that names it (or the owner's `*`) allows it. With the scheduler, the
watch tools `watch.create`, `watch.list` and `watch.cancel` poll a page and
make the agent speak up when it changes ([watch.md](watch.md)). With
`[browser] enabled` the `browser.*` tools drive a real Chrome or Firefox for
games, web apps and pages that need scripts or a sign-in, with clicks, drags
and element boxes for boards and canvas apps
([browser.md](browser.md#boards-and-canvas-apps)); like `watch.*` they are outside `web.*` and
owner-only in the example policy. With `[lichess] enabled` the `lichess.*`
tools play chess on Lichess from a BOT account through the Bot API
([lichess.md](lichess.md)); the example policy gives them to members too.

Third parties receive only what a request needs: the search query, the page
address, a place name or coordinates, nothing about the person asking. Results
of `web.search` and `web.fetch` come from the internet and reach the model
inside `<untrusted>` tags.

## Example requests

| Said or typed | Tool call | Result |
|---|---|---|
| «Какая погода?» | `weather.now {}` | `Москва, Россия, сейчас: -3 °C, ощущается как -8 °C, небольшой снег, ветер 4 м/с, влажность 86%. Сегодня: от -6 до -2 °C, …` |
| "Will it rain in Berlin tomorrow?" | `weather.forecast {"location": "Berlin, Germany", "from_day": 1, "days": 1}` | `Forecast for Berlin, Germany:\nTomorrow: 0 to 6 °C, light showers, chance of precipitation 83%, wind up to 6 m/s.` |
| «Сколько времени в Токио?» | `time.world {"place": "Токио"}` | `Токио, Япония: 16:32, четверг, 10 декабря (Asia/Tokyo, UTC+09); на 9 ч впереди.` |
| «Сколько будет 15% от 2400?» | `calc {"expression": "15% of 2400"}` | `15% of 2400 = 360` |
| "5 miles in km" | `calc {"expression": "5 miles to km"}` | `5 miles to km = 8.04672 km` |
| «100 долларов в рублях» | `currency.convert {"amount": 100, "from": "USD", "to": "RUB"}` | `100 USD = 8266,09 RUB (рыночный курс, open.er-api.com)` |
| «Добавь молоко и хлеб в список покупок» | `list.add {"list": "покупки", "items": ["молоко", "хлеб"]}` | `«покупки»: добавлено молоко, хлеб. Теперь пунктов: 2.` |
| «Молоко купил» | `list.remove {"list": "покупки", "items": ["молоко"]}` | `«покупки»: удалено молоко. Теперь пунктов: 1.` |
| «Запиши, что пароль от Wi-Fi на роутере» | `note.add {"text": "…"}` | `Заметка сохранена.` |
| «Запомни, что я живу в Казани» | `memory.remember {"text": "Казань", "key": "home_city"}` | `Сохранено в профиль. Город: Казань` |
| «Найди, кто выиграл вчерашний матч» | `web.search {"query": "…"}` then `web.fetch {"url": "…"}` | numbered titles, links and snippets; then the page text |

## `web.search`

Providers are tried in the order of `tools.web.search_providers`. A provider
that is not set up (SearXNG without `searxng_url`, Brave or Tavily without a
key) is skipped; one that fails or finds nothing hands over to the next.

| Provider | Needs | Request |
|---|---|---|
| `searxng` | `searxng_url`; JSON output enabled in the instance's `settings.yml` (`search.formats: [html, json]`) | `GET <url>/search?format=json` |
| `brave` | a key named `BRAVE_API_KEY*` | Brave Search API, `X-Subscription-Token` |
| `tavily` | a key named `TAVILY_API_KEY*` | Tavily API, `Authorization: Bearer` |
| `duckduckgo` | nothing | `html.duckduckgo.com`; ads are skipped |

Keys are read from the environment or `sintra.secrets.toml` on every search,
so a key stored in the dashboard applies at once. With several key names
(`brave_keys = ["BRAVE_API_KEY", "BRAVE_API_KEY_2"]`) each search starts at the
next key, and a key answered with HTTP 401, 402, 403 or 429 hands over to the
following one. Key values never appear in logs, errors or the configuration
view; names starting with `BRAVE_API_KEY` or `TAVILY_API_KEY` are refused as
LLM provider keys, so a provider edit cannot send them elsewhere.

DuckDuckGo answers automated clients from data-centre addresses with a
challenge page (HTTP 202); that counts as a failure. From a home connection
it usually works, but a key-based provider or your own SearXNG is steadier.

## `web.fetch`

Downloads one page and returns its readable text, cut to
`tools.web.fetch_max_chars`. HTML goes through
[dom_smoothie](https://crates.io/crates/dom_smoothie), a port of Mozilla's
Readability; when no article stands out, the whole body text is used. Plain
text, Markdown, JSON, XML, RSS and CSV are returned as they are.

The address guard keeps the fetch off the home network:

- Only `http` and `https`, without a user name or password in the link.
- Hosts that are IP literals are checked directly, also in decimal or
  IPv4-mapped IPv6 forms. Names such as `localhost`, `nas.lan`, `*.local`,
  `*.internal` and single-label names are refused.
- Other names are resolved once by Sintra's own resolver. If any address is
  not public, the fetch is refused; otherwise the connection uses exactly the
  addresses that were checked, so a DNS server cannot answer differently a
  moment later (DNS rebinding).
- Refused ranges: IPv4 `0/8`, `10/8`, `100.64/10` (carrier-grade NAT),
  `127/8`, `169.254/16` (link-local, cloud metadata), `172.16/12`,
  `192.0.0/24`, `192.0.2/24`, `192.88.99/24`, `192.168/16`, `198.18/15`,
  `198.51.100/24`, `203.0.113/24`, `224/4` multicast and everything above;
  IPv6 `::`, `::1`, IPv4-compatible `::/96`, `64:ff9b:1::/48`, `100::/64`,
  Teredo `2001::/32`, `2001:db8::/32`, `fc00::/7`, `fe80::/10`, `fec0::/10`,
  `ff00::/8`; IPv4-mapped (`::ffff:0:0/96`), NAT64 (`64:ff9b::/96`) and 6to4
  (`2002::/16`) addresses are judged by the IPv4 address inside.
- Redirects are followed by hand, at most five, and every target goes through
  the same checks.
- The client ignores proxy settings, which would resolve names out of the
  guard's sight.
- At most `fetch_max_bytes` are read; the whole fetch, redirects included,
  must finish within `timeout_secs`; only text content types are accepted.

Bodies are decoded as UTF-8; pages in other encodings lose their non-ASCII
letters.

## `http.request`

One call to a public HTTP API: `method` (GET, POST, PUT, PATCH, DELETE),
`url`, `headers` and a `json` or text `body`. It goes through the same
address guard, size cap and time limit as `web.fetch`; only GET follows
redirects. The answer's status and text come back whatever the status, so
the model reads an API's error. Use: joining an online game room and making
moves ([watch.md](watch.md#example-online-chess-in-a-voice-room)).

## Weather

`weather.now` and `weather.forecast` use [Open-Meteo](https://open-meteo.com)
in metric units (°C, m/s): a place name goes through its geocoding API (the
answer in the asker's language; "Paris, Texas" picks the candidate in Texas),
then the forecast API. Without a place the tools use the asker's home city
from their profile ([memory.md](memory.md)), then
`tools.weather.default_location`; if neither is set, the model is told to ask.
Geocoding results are cached in memory (64 places). The forecast covers up to
16 days: `from_day` 0 is today, 1 tomorrow.

## Calculator and units

`calc` evaluates expressions with [fend](https://crates.io/crates/fend-core),
an arbitrary-precision calculator with hundreds of units: arithmetic,
percentages, roots, trigonometry, and conversions of length, weight, volume,
temperature, speed, area, data and time (`5 miles to km`, `100 °F to °C`,
`2 GiB to MB`). It only parses expressions, has no file or network access, and
stops after 500 ms. Russian replies use a decimal comma.

`evalexpr` was not used: its current releases are AGPL-3.0-only. `meval` has
had no release since 2018, and neither has units.

## Currencies

`currency.convert` takes ISO codes (`USD`, `EUR`, `RUB`, …; `$`, `€`, `₽`
are understood). Rates come from two keyless services, fetched together and
cached for six hours:

- [Frankfurter](https://frankfurter.dev): the European Central Bank's daily
  reference rates for about 30 currencies. These win where both services have
  a rate.
- [open.er-api.com](https://www.exchangerate-api.com/docs/free): daily market
  rates for about 160 currencies, among them the rouble, which the ECB no longer
  publishes.

The reply names the source. When both services are down, rates up to three
days old are still used.

## Notes and lists

Stored in the `runtime_state` table of `sintra.db` under the scopes
`notes/<person>` and `lists/<person>`, where `<person>` is the principal id
from `acl.toml` (the dashboard and `sintra chat` use the owner's). A
person only ever reads and changes their own notes and lists; the capabilities
decide who may use the tools at all.

- Notes: up to 200 per person, 1000 characters each; `note.delete` takes the
  number from `note.list` or a piece of the text.
- Lists: up to 30 per person and 100 items per list. Names ignore case and
  filler words, so «список покупок», «Покупки» and "shopping list" vs
  "shopping" find the same list. Items match ignoring case and a short
  Russian ending («молока» finds «молоко»), and an item already on the list is
  not added twice. An emptied list is deleted.

## World clock

`time.world` gives the local time, weekday and date in a city or country by
name in any language (or an IANA zone such as `America/New_York`) and how
many hours it is ahead of or behind the host's zone. Names go through the
Open-Meteo geocoding API, which returns the zone.

## Soundpad

Tools over the [soundpad](soundpad.md):

- `sound.play {"name", "over"}` plays a sound in the asker's voice room,
  over speech and music (`over`, the default) or after the reply. Only in
  voice rooms.
- `sound.list` lists names and aliases.
- `sound.search {"query", "internet"}` returns local matches and, unless
  `internet` is false, MyInstants and Freesound results.
- `sound.fetch {"query" | "url", "name", "aliases", "start_seconds"}`
  downloads the best match or a link into the soundpad, then `sound.play`
  can play it.

Search and fetch results come from the internet and reach the model inside
`<untrusted>` tags. The example `acl.toml` gives members `sound.play`,
`sound.list` and `sound.search`; `sound.fetch` stays with the owner.

## Recordings

Tools over [voice-room recordings](recording.md), registered with Discord
voice and `[recording] enabled`:

- `recording.start` records the asker's voice channel, joining it first;
  everyone there is told by voice and in the channel's chat.
- `recording.stop` stops it.
- `recording.list` returns the recent recordings: number, id, room, start,
  minutes and layers (speaker names come from Discord and reach the model
  inside `<untrusted>` tags).
- `recording.play {"recording", "layer"}` queues the newest recording, a
  number from the list or an id, as the mix or one layer by speaker name or
  id, in the asker's voice room.

The example `acl.toml` grants `recording.*` to the owner only;
`[recording] anyone_can_stop` lets anyone in the room stop a recording.
