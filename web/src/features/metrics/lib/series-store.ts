import type { Activity, LiveSnapshot, Point, Series, TurnTrace } from "@/features/metrics/api/metrics-schema"

/** Finished turns the waterfall keeps, as the gateway does. */
export const RECENT_TURNS = 30
/** Live events kept for the event log. */
export const EVENT_LOG = 40

/** Identity of a series: its name and sorted labels. */
export function seriesKey(series: Pick<Series, "name" | "labels">): string {
  const labels = Object.entries(series.labels)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([k, v]) => `${k}=${v}`)
  return labels.length > 0 ? `${series.name}{${labels.join(",")}}` : series.name
}

/** Points of `incoming` replace buckets with the same start or extend the series; older ones fall off. */
function upsertPoints(points: Point[], incoming: Point[], since: number): Point[] {
  const next = points.slice()
  for (const point of incoming) {
    let at = next.length - 1
    while (at >= 0 && next[at].t > point.t) at -= 1
    if (at >= 0 && next[at].t === point.t) next[at] = point
    else next.splice(at + 1, 0, point)
  }
  const first = next.findIndex((p) => p.t > since)
  return first <= 0 ? next : next.slice(first)
}

/** Applies a tick's newest buckets to the series map, keeping only the window. */
export function applyTick(
  series: ReadonlyMap<string, Series>,
  incoming: Series[],
  now: number,
  windowSecs: number,
): Map<string, Series> {
  const next = new Map(series)
  for (const fresh of incoming) {
    const key = seriesKey(fresh)
    const known = next.get(key)
    const points = upsertPoints(known?.points ?? [], fresh.points, now - windowSecs)
    next.set(key, { ...fresh, points })
  }
  return next
}

function withRecent(recent: TurnTrace[], trace: TurnTrace): TurnTrace[] {
  return [...recent, trace].slice(-RECENT_TURNS)
}

/** The live state after one event, mirroring what the gateway's snapshot would say. */
export function applyActivity(state: LiveSnapshot, event: Activity): LiveSnapshot {
  switch (event.type) {
    case "stage": {
      if (event.phase !== "start") return state
      const live = {
        turn: event.turn,
        channel: event.channel,
        voice: event.voice,
        stage: event.stage,
        label: event.label,
        since_ms: Date.now(),
      }
      return { ...state, turns: [...state.turns.filter((t) => t.turn !== event.turn), live] }
    }
    case "turn":
      return {
        ...state,
        turns: state.turns.filter((t) => t.turn !== event.trace.turn),
        recent: withRecent(state.recent, event.trace),
      }
    case "room":
      return {
        ...state,
        rooms: event.open
          ? [...state.rooms.filter((r) => r.room !== event.room), { room: event.room, speaking: [], music: false }]
          : state.rooms.filter((r) => r.room !== event.room),
      }
    case "speaking":
      return {
        ...state,
        rooms: state.rooms.map((r) => {
          if (r.room !== event.room) return r
          const others = r.speaking.filter((s) => s !== event.speaker)
          return { ...r, speaking: event.speaking ? [...others, event.speaker] : others }
        }),
      }
    case "music":
      return { ...state, rooms: state.rooms.map((r) => (r.room === event.room ? { ...r, music: event.playing } : r)) }
    default:
      return state
  }
}

/** Series whose name is `name`, or starts with it when it ends in a dot. */
export function select(series: ReadonlyMap<string, Series>, name: string): Series[] {
  const family = name.endsWith(".")
  return [...series.values()].filter((s) => (family ? s.name.startsWith(name) : s.name === name))
}
