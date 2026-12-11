import { cn } from "cn"

import { SWATCH_BG, swatchStyle, type Theme } from "@/features/metrics/lib/swatch"

/** A small square of a series colour next to its text label. */
export function Swatch({ theme, className }: { theme: Theme; className?: string }) {
  return <span aria-hidden style={swatchStyle(theme)} className={cn("inline-block size-2.5 shrink-0 rounded-[3px]", SWATCH_BG, className)} />
}
