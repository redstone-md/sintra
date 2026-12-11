import type { CSSProperties } from "react"

import type { Stage } from "@/features/metrics/api/metrics-schema"
import { OTHER, PATH_STAGES, slot } from "@/features/metrics/lib/palette"

export type Theme = { light: string; dark: string }

/** The palette colour of a stage, the same one the latency charts use. */
export function stageTheme(stage: Stage): Theme {
  const index = (PATH_STAGES as readonly string[]).indexOf(stage)
  return index < 0 ? OTHER : slot(index)
}

/** Inline variables that `SWATCH_BG` turns into the right colour for light or dark. */
export function swatchStyle(theme: Theme): CSSProperties {
  return { "--swatch-light": theme.light, "--swatch-dark": theme.dark } as CSSProperties
}

/** Background class reading the variables of `swatchStyle`. */
export const SWATCH_BG = "bg-(--swatch-light) dark:bg-(--swatch-dark)"
