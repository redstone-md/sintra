import { createElement } from "react"

import { CpuTile, VoiceTile } from "@/features/metrics/live/spark-tiles"
import type { LiveTile } from "@/features/overview/live-tiles"

/** Sparkline tiles for the overview's bento grid. */
export const METRICS_TILES: LiveTile[] = [
  { id: "metrics-cpu", size: "sm", render: () => createElement(CpuTile) },
  { id: "metrics-voice", size: "sm", render: () => createElement(VoiceTile) },
]
