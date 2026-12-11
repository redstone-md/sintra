import { EventSourceParserStream } from "eventsource-parser/stream"

import { ApiError } from "@/shared/api/api-error"
import type { MetricsClient } from "@/features/metrics/api/metrics-client"
import {
  activitySchema,
  snapshotSchema,
  tickSchema,
  type Activity,
  type LiveSnapshot,
  type MetricsWindow,
  type Series,
} from "@/features/metrics/api/metrics-schema"
import { applyActivity, applyTick, EVENT_LOG, seriesKey } from "@/features/metrics/lib/series-store"

const WINDOW_SECS: Record<MetricsWindow, number> = { "15m": 900, "1h": 3_600, "24h": 86_400 }
const MIN_BACKOFF_MS = 1_000
const MAX_BACKOFF_MS = 30_000

export type FeedStatus = "connecting" | "live" | "paused" | "offline" | "disabled"
export type LoggedEvent = { at: number; event: Activity }

export type FeedState = {
  status: FeedStatus
  window: MetricsWindow
  /** Server time of the newest tick, unix seconds. */
  now: number
  series: ReadonlyMap<string, Series>
  live: LiveSnapshot
  /** Newest first. */
  events: LoggedEvent[]
}

const EMPTY_LIVE: LiveSnapshot = { turns: [], rooms: [], recent: [] }

/**
 * One live connection: backfills the window from the series endpoint, then
 * appends the stream's ticks and events. It reconnects with backoff, pauses
 * while the tab is hidden, and redraws at most once per animation frame.
 */
export class MetricsFeed {
  private state: FeedState
  private readonly listeners = new Set<() => void>()
  private controller: AbortController | null = null
  private frame = 0
  private backoff = MIN_BACKOFF_MS

  private readonly client: MetricsClient
  private readonly names: readonly string[]

  constructor(client: MetricsClient, window: MetricsWindow, names: readonly string[]) {
    this.client = client
    this.names = names
    this.state = { status: "connecting", window, now: 0, series: new Map(), live: EMPTY_LIVE, events: [] }
  }

  getState = (): FeedState => this.state

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    if (this.listeners.size === 1) this.start()
    return () => {
      this.listeners.delete(listener)
      if (this.listeners.size === 0) this.stop()
    }
  }

  private readonly onVisibility = () => {
    if (document.visibilityState === "visible") this.connect()
    else {
      this.controller?.abort()
      this.update({ status: "paused" })
    }
  }

  private start() {
    document.addEventListener("visibilitychange", this.onVisibility)
    this.onVisibility()
  }

  private stop() {
    document.removeEventListener("visibilitychange", this.onVisibility)
    this.controller?.abort()
    this.controller = null
  }

  private connect() {
    this.controller?.abort()
    const controller = new AbortController()
    this.controller = controller
    void this.run(controller.signal)
  }

  private async run(signal: AbortSignal) {
    while (!signal.aborted) {
      try {
        this.update({ status: "connecting" })
        const backfill = await this.client.series(this.names, this.state.window, signal)
        const series = new Map(backfill.series.map((s) => [seriesKey(s), s]))
        this.update({ series, now: backfill.now })
        const response = await this.client.stream(this.names, this.state.window, signal)
        this.backoff = MIN_BACKOFF_MS
        this.update({ status: "live" })
        await this.read(response, signal)
      } catch (error) {
        // The gateway answers 404 when `[metrics] enabled = false`: retrying will not help.
        if (error instanceof ApiError && error.status === 404) {
          this.update({ status: "disabled" })
          return
        }
        // Aborts land here too; the loop condition tells them apart.
      }
      if (signal.aborted) return
      this.update({ status: "offline" })
      await sleep(this.backoff, signal)
      this.backoff = Math.min(this.backoff * 2, MAX_BACKOFF_MS)
    }
  }

  private async read(response: Response, signal: AbortSignal) {
    const events = response
      .body!.pipeThrough(new TextDecoderStream())
      .pipeThrough(new EventSourceParserStream())
    const reader = events.getReader()
    signal.addEventListener("abort", () => void reader.cancel(), { once: true })
    for (;;) {
      const { done, value } = await reader.read()
      if (done) return
      this.handle(value.event, value.data)
    }
  }

  private handle(name: string | undefined, data: string) {
    const json: unknown = JSON.parse(data)
    if (name === "tick") {
      const tick = tickSchema.parse(json)
      const series = applyTick(this.state.series, tick.series, tick.t, WINDOW_SECS[this.state.window])
      this.update({ series, now: tick.t })
    } else if (name === "snapshot") {
      this.update({ live: snapshotSchema.parse(json) })
    } else if (name === "activity") {
      const event = activitySchema.parse(json)
      const events = [{ at: Date.now(), event }, ...this.state.events].slice(0, EVENT_LOG)
      this.update({ live: applyActivity(this.state.live, event), events })
    }
  }

  private update(change: Partial<FeedState>) {
    this.state = { ...this.state, ...change }
    if (this.frame) return
    this.frame = requestAnimationFrame(() => {
      this.frame = 0
      for (const listener of this.listeners) listener()
    })
  }
}

function sleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms)
    signal.addEventListener("abort", () => {
      clearTimeout(timer)
      resolve()
    })
  })
}
