import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Swatch } from "@/features/metrics/live/swatch"
import { SWATCH_BG, swatchStyle } from "@/features/metrics/lib/swatch"
import type { FeedState } from "@/features/metrics/lib/feed"
import { bytes, percent } from "@/features/metrics/lib/format"
import { PROCESS_GROUPS, slot } from "@/features/metrics/lib/palette"
import { latest } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"

/** Process groups ranked by CPU this second, with a bar against the busiest and their memory. */
export function TopConsumers({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const rss = new Map(select(feed.series, "process.rss").map((s) => [s.labels.process, latest(s)]))
  const rows = select(feed.series, "process.cpu")
    .map((s) => ({ group: s.labels.process, cpu: latest(s) ?? 0, rss: rss.get(s.labels.process) ?? 0 }))
    .filter((row) => row.cpu > 0 || (row.rss ?? 0) > 0)
    .sort((a, b) => b.cpu - a.cpu || (b.rss ?? 0) - (a.rss ?? 0))
  const peak = Math.max(...rows.map((r) => r.cpu), 1)
  const load1 = latest(select(feed.series, "system.load1")[0])
  return (
    <Card className="min-w-0 gap-4">
      <CardHeader>
        <CardTitle>{t("metrics.load.top")}</CardTitle>
        <CardDescription>
          {t("metrics.load.topHint")}
          {load1 != null && ` ${t("metrics.load.load1")}: ${load1.toFixed(2)}`}
        </CardDescription>
      </CardHeader>
      <CardContent>
        {rows.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("metrics.noData")}</p>
        ) : (
          <ol className="flex flex-col gap-2.5">
            {rows.map((row) => {
              const index = (PROCESS_GROUPS as readonly string[]).indexOf(row.group)
              return (
                <li key={row.group} className="flex flex-col gap-1 text-sm">
                  <div className="flex items-center gap-2">
                    <Swatch theme={slot(index)} />
                    <span className="truncate">{t(`metrics.group.${row.group}`, row.group)}</span>
                    <span className="ml-auto font-mono text-xs tabular-nums">{percent(row.cpu, i18n.language)}</span>
                    <span className="w-20 text-right font-mono text-xs tabular-nums text-muted-foreground">
                      {bytes(row.rss, i18n.language)}
                    </span>
                  </div>
                  <div className="h-1.5 rounded-full bg-muted">
                    <div
                      className={`h-full rounded-full ${SWATCH_BG}`}
                      style={{ ...swatchStyle(slot(index)), width: `${(row.cpu / peak) * 100}%` }}
                    />
                  </div>
                </li>
              )
            })}
          </ol>
        )}
      </CardContent>
    </Card>
  )
}
