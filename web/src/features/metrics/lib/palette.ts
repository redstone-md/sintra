import type { ChartConfig } from "@/components/ui/chart"

/**
 * The validated categorical palette (dataviz reference instance), stepped
 * for each surface. Slot order is what keeps neighbours apart for colour
 * vision deficiencies, so entities take slots in a fixed order, never cycled.
 */
const SLOTS = [
  { light: "#257de0", dark: "#338ced" },
  { light: "#f47230", dark: "#e76624" },
  { light: "#00b894", dark: "#00a888" },
  { light: "#f2a600", dark: "#d28e05" },
  { light: "#ee7fac", dark: "#e24d8b" },
  { light: "#008a17", dark: "#0aac23" },
  { light: "#6a4ce2", dark: "#9887ef" },
] as const

/** Neutral for "everything else", never a series hue. */
const OTHER = { light: "#a3a3a3", dark: "#5c5c5c" }

/** Critical status red, for errors only. */
export const CRITICAL = { light: "#dc3c3d", dark: "#dc3c3d" }

/** Process groups in slot order, so a group keeps its colour on every chart. */
export const PROCESS_GROUPS = ["sintra", "sintra-speech", "browser", "ffmpeg", "yt-dlp", "mcp", "other"] as const

/** Voice stages before the first reply audio, in the order they happen. */
export const PATH_STAGES = ["endpoint", "stt", "queue", "context", "llm", "tool", "synthesis"] as const

/** One hue in three steps for p50, p90 and p99: one series, three readings. */
export const PERCENTILES = {
  p50: { light: "#1757ac", dark: "#84b9f3" },
  p90: { light: "#338ced", dark: "#338ced" },
  p99: { light: "#9dc8f7", dark: "#1b64be" },
} as const

/** The colour of the n-th entity of a fixed list; past the palette it is "other". */
export function slot(index: number) {
  return index >= 0 && index < SLOTS.length ? SLOTS[index] : OTHER
}

/** A chart config for `keys` in their fixed order, labelled by `label`. */
export function configFor(keys: readonly string[], label: (key: string) => string, order: readonly string[] = keys) {
  const config: ChartConfig = {}
  for (const key of keys) {
    const index = order.indexOf(key)
    config[key] = { label: label(key), theme: index < 0 ? OTHER : slot(index) }
  }
  return config
}

export { OTHER }
