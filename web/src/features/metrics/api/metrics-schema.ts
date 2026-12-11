import { z } from "zod"

/** Windows the gateway keeps; the same strings as the `window` query value. */
export const WINDOWS = ["15m", "1h", "24h"] as const
export type MetricsWindow = (typeof WINDOWS)[number]

const num = z.number().nullish()

/** One bucket: gauges fill `v`/`max`, counters `v`, histograms `n`, percentiles and `sum`. */
export const pointSchema = z.object({
  t: z.number(),
  v: num,
  max: num,
  n: num,
  p50: num,
  p90: num,
  p99: num,
  sum: num,
})
export type Point = z.infer<typeof pointSchema>

export const seriesSchema = z.object({
  name: z.string(),
  labels: z.record(z.string(), z.string()),
  kind: z.enum(["gauge", "counter", "histogram"]),
  step: z.number(),
  points: z.array(pointSchema),
})
export type Series = z.infer<typeof seriesSchema>

export const seriesResponseSchema = z.object({
  window: z.enum(WINDOWS),
  now: z.number(),
  series: z.array(seriesSchema),
})
export type SeriesResponse = z.infer<typeof seriesResponseSchema>

export const tickSchema = z.object({ t: z.number(), series: z.array(seriesSchema) })
export type Tick = z.infer<typeof tickSchema>

export const STAGES = [
  "endpoint",
  "stt",
  "queue",
  "context",
  "llm",
  "tool",
  "synthesis",
  "playback",
  "turn",
] as const
export type Stage = (typeof STAGES)[number]

export const spanSchema = z.object({
  stage: z.enum(STAGES),
  label: z.string().nullish(),
  start_ms: z.number(),
  ms: z.number(),
  mark_ms: z.number().nullish(),
})
export type Span = z.infer<typeof spanSchema>

export const traceSchema = z.object({
  turn: z.number(),
  channel: z.string(),
  voice: z.boolean(),
  started_ms: z.number(),
  total_ms: z.number(),
  spans: z.array(spanSchema),
})
export type TurnTrace = z.infer<typeof traceSchema>

export const liveTurnSchema = z.object({
  turn: z.number(),
  channel: z.string(),
  voice: z.boolean(),
  stage: z.enum(STAGES),
  label: z.string().nullish(),
  since_ms: z.number(),
})
export type LiveTurn = z.infer<typeof liveTurnSchema>

export const liveRoomSchema = z.object({
  room: z.string(),
  speaking: z.array(z.string()),
  music: z.boolean(),
})
export type LiveRoom = z.infer<typeof liveRoomSchema>

export const snapshotSchema = z.object({
  turns: z.array(liveTurnSchema),
  rooms: z.array(liveRoomSchema),
  recent: z.array(traceSchema),
})
export type LiveSnapshot = z.infer<typeof snapshotSchema>

/** Live events; they carry stages, names and durations, never what anyone said. */
export const activitySchema = z.discriminatedUnion("type", [
  z.object({
    type: z.literal("stage"),
    turn: z.number(),
    channel: z.string(),
    voice: z.boolean(),
    stage: z.enum(STAGES),
    label: z.string().nullish(),
    phase: z.enum(["start", "end"]),
    ms: z.number().nullish(),
  }),
  z.object({ type: z.literal("turn"), trace: traceSchema }),
  z.object({ type: z.literal("room"), room: z.string(), open: z.boolean() }),
  z.object({ type: z.literal("speaking"), room: z.string(), speaker: z.string(), speaking: z.boolean() }),
  z.object({ type: z.literal("music"), room: z.string(), playing: z.boolean() }),
  z.object({ type: z.literal("fallback"), provider: z.string(), model: z.string(), kind: z.string() }),
  z.object({ type: z.literal("job"), kind: z.string() }),
  z.object({ type: z.literal("error"), component: z.string(), kind: z.string() }),
])
export type Activity = z.infer<typeof activitySchema>
