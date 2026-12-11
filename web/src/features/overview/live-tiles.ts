import type { ReactNode } from "react"

import { METRICS_TILES } from "@/features/metrics/live/tiles"
import type { BentoSize } from "@/shared/ui/bento-grid"

/**
 * Extra tiles for the overview's bento grid, such as live sparklines from
 * another feature. A feature adds its tiles here; the overview places them
 * after the status tiles without knowing what they show.
 */
export type LiveTile = { id: string; size: BentoSize; render: () => ReactNode }

export const LIVE_TILES: LiveTile[] = [...METRICS_TILES]
