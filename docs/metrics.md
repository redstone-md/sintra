# Metrics and monitoring

Sintra measures its own load and latency while it runs and streams them to
the dashboard's **Monitoring** page. Nothing leaves the machine, and no
message text, transcript or reply is ever recorded: only stage names,
provider and model names, tool names, process groups, counts and durations.

## What is measured

### Load (sampled every second)

| Series | Labels | Meaning |
|---|---|---|
| `system.cpu` | | CPU of the whole machine, percent |
| `system.memory_used`, `system.memory_total` | | Memory in bytes |
| `system.load1`, `system.load5` | | Load average |
| `system.cores` | | Logical cores |
| `process.cpu` | `process` | CPU of a process group, percent of the whole machine |
| `process.rss` | `process` | Resident memory of a group, bytes |
| `process.count`, `process.threads` | `process` | Processes and threads in a group |
| `metrics.sample_us` | | Time one sample took (the sampler's own cost) |

Process groups: `sintra` (this process), `sintra-speech`, `browser`
(Chrome, or Firefox with geckodriver), `ffmpeg`, `yt-dlp`, `mcp` (stdio MCP
servers: node, python, uv…) and `other`. Children are found by walking parent links from the `sintra`
process. A `sintra-speech` that a service manager (systemd, launchd,
supervisord…) runs on its own is counted too when Sintra did not start one,
so engines of other Sintra instances on the same machine are left out. A
speech engine reached over TCP on another host has no process figures. All
processes are scanned every 10 seconds; in between only the known ones are
read.

### Latency (histograms: p50, p90, p99 per bucket)

| Series | Labels | From – to |
|---|---|---|
| `voice.first_audio_ms` | | End of speech to the first reply audio: the delay a speaker feels |
| `voice.path_ms` | `stage` | Each stage's share of that wait (see below) |
| `turn.total_ms` | `channel` | A whole turn, from arrival (or end of speech) to its last stage |
| `turn.stage_ms` | `stage`, `voice` | Each stage of a turn: `endpoint`, `stt`, `queue`, `context`, `llm`, `tool`, `synthesis`, `playback` |
| `llm.first_token_ms` | `provider`, `model` | Request to the first streamed token |
| `llm.total_ms` | `provider`, `model` | Request to the whole answer |
| `llm.tokens_per_s` | `provider`, `model` | Output tokens per second |
| `tool.call_ms` | `tool`, `outcome` | One tool call |
| `music.search_ms` | `source`, `outcome` | One music search |
| `speech.final_ms` | `pass` | End of an utterance to its final text: `local` (streaming model), `second` (second pass), `cloud` (NVIDIA) |
| `speech.tts_first_ms` | `voice` | Synthesis request to the first audio chunk |
| `speech.tts_ms` | `voice` | Whole synthesis |
| `speech.tts_rtf_permille` | `voice` | Real-time factor × 1000 (synthesis time / audio length) |

Voice stages: `endpoint` is the silence after the last word until the
engine ends the turn, `stt` the end of the turn to the final text, `queue`
the wait behind other turns, `context` memory and prompt lookups, `llm` and
`tool` the model and tool calls, `synthesis` the first reply text to its
first audio, `playback` the reply playing. `voice.path_ms` gives each moment
of the wait before the first audio to the stage that started last among
those running at that moment, so parallel stages are not counted twice and
the stages add up to the whole delay.

### Counters and gauges

| Series | Labels | Meaning |
|---|---|---|
| `llm.requests` | `provider`, `model` | Calls that returned an answer |
| `llm.tokens` | `provider`, `model`, `direction` | Input and output tokens |
| `llm.errors` | `provider`, `model`, `kind` | Failed calls by error kind (`rate_limited`, `unavailable`, `timeout`, …) |
| `llm.fallbacks` | `provider`, `model`, `kind` | Times the chain moved past this provider |
| `llm.in_flight` | | LLM calls running now |
| `host.turns_running`, `host.turns_waiting` | | Agent turns running and queued |
| `voice.rooms` | | Open voice rooms |
| `speech.busy_us` | `stage` | Speech engine work: `listen` (VAD and streaming STT), `final`, `tts` |

The speech engine keeps its own figures and sends them to the core every two
seconds (protocol version 3, `Stats`); the core merges them into the same
store.

## Storage

Series live in memory only, in fixed rings, and start empty at each start:

| Kind | Rings |
|---|---|
| Gauges and counters | 1 s × 900 (15 minutes), 60 s × `retention_hours` × 60 |
| Histograms | 10 s × 90, 60 s × 60, 600 s × `retention_hours` × 6 |

A histogram bucket is an HDR histogram (1 ms to 10 minutes, one significant
digit), allocated on the first value. At most 512 series are kept; new label
combinations past that are dropped. With the defaults this is a few
megabytes at most.

A query returns at most 180 points: 15 minutes as 5 s (10 s for
histograms), 1 hour as 60 s, 24 hours as 8 minutes (10 minutes for
histograms).

## Live feed

Besides series, a live feed carries typed events: a stage of a turn started
or ended, a turn finished (with its waterfall), a voice room opened or
closed, someone started or stopped talking (display name only), music
started or stopped, an LLM fallback, a background job such as a watch
firing, and a failed tool call (the tool's name only). The gateway keeps the turns in
progress, the open rooms and the last 30 finished turns; a new client gets
those as a snapshot, then the events and a tick with the newest buckets
every second. The feed holds 512 events; a client that falls further behind
skips ahead.

The endpoints are in [api.md](api.md#metrics).

## Prometheus

With `[metrics] prometheus = true`, `GET /metrics` serves the text format,
behind the same bearer token as the API. Names get a `sintra_` prefix with
dots turned into underscores, counters a `_total` suffix, and histograms are
exposed as summaries (`quantile` 0.5, 0.9, 0.99 over the last 15 minutes,
`_sum` and `_count` since start).

```sh
curl -H "Authorization: Bearer $SINTRA_GATEWAY_TOKEN" http://127.0.0.1:7400/metrics
```

## Cost

The sampler takes about 0.5 ms per second (p50; up to a few ms on the
10-second full scan) in a debug build on a 4-core machine, which is well
under 1% of one core. Recording a value is a hash lookup and an atomic or
short lock. Set `[metrics] enabled = false` to turn everything off: no
sampler thread, no store, and the endpoints answer 404.

## Dashboard

The **Monitoring** page (System → Monitoring) has:

- **Now:** turns and voice rooms (current stage of each turn, who is
  talking, music), queued and running turns and LLM calls in flight; the top
  consumers of CPU and memory this second; a log of live events.
- **Load:** CPU by process group stacked under the rest of the machine;
  memory by process group.
- **Latency:** voice delay p50/p90/p99; any stage's p50/p90/p99 picked from
  a list; LLM providers compared by time to first token and to the whole
  answer; tools by p50 and p90.
- **Where time goes:** the stages of the voice wait stacked per bucket;
  average LLM and tool calls running at once by model and tool; speech
  engine busy time per stage; errors and fallbacks.
- **Recent turns:** waterfalls of the last six turns, with the first token
  of each LLM call marked.

A window switch picks 15 minutes, 1 hour or 24 hours. The page loads the
window once, then appends the stream; it pauses while the tab is hidden and
reconnects with backoff (1 to 30 seconds). The overview gets two sparkline
tiles: CPU now and the voice reply delay.
