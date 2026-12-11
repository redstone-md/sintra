import type { ReactNode } from "react"
import { useTranslation } from "react-i18next"
import { cn } from "cn"

import { NumberTicker } from "@/components/ui/number-ticker"
import { Reveal } from "@/shared/ui/motion"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

export type Stat = {
  label: string
  /** A number counts up on arrival; anything else is shown as given. */
  value: ReactNode
  /** One short line under the value. */
  hint?: ReactNode
  /** A status dot before the value, for a live state. */
  tone?: Tone
}

/**
 * The page's key figures in one row of cells, after dashboard-01's section
 * cards folded into a single strip: two cells a row on phones, all in one
 * row from medium widths.
 */
export function StatStrip({ stats, className }: { stats: Stat[]; className?: string }) {
  const { i18n } = useTranslation()
  if (stats.length === 0) return null
  return (
    <dl
      className={cn(
        // One pixel gaps over the border colour draw the dividers at every column count.
        "grid grid-cols-2 gap-px overflow-hidden rounded-xl border bg-border text-card-foreground shadow-xs md:grid-flow-col md:auto-cols-fr md:grid-cols-none",
        className,
      )}
    >
      {stats.map(({ label, value, hint, tone }, index) => (
        <Reveal
          key={label}
          index={index}
          className="flex min-w-0 flex-col gap-1 bg-card p-4 max-md:last:odd:col-span-2"
        >
          <dt className="truncate text-xs font-medium tracking-wide text-muted-foreground uppercase">{label}</dt>
          <dd className="flex min-w-0 items-center gap-2 text-2xl font-semibold tracking-tight tabular-nums">
            {tone && <StatusDot tone={tone} className="size-2.5" />}
            <span className="truncate">
              {typeof value === "number" ? <NumberTicker value={value} locale={i18n.language} /> : value}
            </span>
          </dd>
          {hint && <dd className="truncate text-xs text-muted-foreground">{hint}</dd>}
        </Reveal>
      ))}
    </dl>
  )
}
