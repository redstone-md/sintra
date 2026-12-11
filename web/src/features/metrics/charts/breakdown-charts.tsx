import { useTranslation } from "react-i18next"

import type { ChartConfig } from "@/components/ui/chart"
import type { Series } from "@/features/metrics/api/metrics-schema"
import { ChartCard } from "@/features/metrics/charts/chart-card"
import { RankedBars, type RankedItem } from "@/features/metrics/charts/ranked-bars"
import type { FeedState } from "@/features/metrics/lib/feed"
import { count, ms } from "@/features/metrics/lib/format"
import { CRITICAL, PERCENTILES, slot } from "@/features/metrics/lib/palette"
import { overall, total } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"

const modelOf = (s: Series) => `${s.labels.provider ?? "?"} / ${s.labels.model ?? "?"}`

/** Median time to the first token and to the whole answer per provider and model. */
export function ProvidersChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const totals = new Map(select(feed.series, "llm.total_ms").map((s) => [modelOf(s), overall(s)]))
  const items: RankedItem[] = select(feed.series, "llm.first_token_ms")
    .map((s) => ({ label: modelOf(s), first: overall(s).p50, total: totals.get(modelOf(s))?.p50 ?? null }))
    .filter((item) => item.first != null)
    .sort((a, b) => (a.first ?? 0) - (b.first ?? 0))
  const config: ChartConfig = {
    first: { label: t("metrics.latency.firstToken"), theme: slot(0) },
    total: { label: t("metrics.latency.total"), theme: slot(1) },
  }
  return (
    <ChartCard title={t("metrics.latency.providers")} hint={t("metrics.latency.providersHint")} empty={items.length === 0}>
      <RankedBars items={items} config={config} format={(v) => ms(v, i18n.language)} />
    </ChartCard>
  )
}

/** Failed calls by provider and error kind, and fallbacks, counted over the window. */
export function ErrorsChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const rows = new Map<string, RankedItem>()
  const add = (series: Series[], key: "errors" | "fallbacks") => {
    for (const s of series) {
      const label = `${s.labels.model ?? "?"}: ${s.labels.kind ?? "?"}`
      const row = rows.get(label) ?? { label, errors: 0, fallbacks: 0 }
      row[key] = Number(row[key] ?? 0) + total(s)
      rows.set(label, row)
    }
  }
  add(select(feed.series, "llm.errors"), "errors")
  add(select(feed.series, "llm.fallbacks"), "fallbacks")
  const items = [...rows.values()].filter((r) => Number(r.errors) + Number(r.fallbacks) > 0)
  const config: ChartConfig = {
    errors: { label: t("metrics.latency.failed"), theme: CRITICAL },
    fallbacks: { label: t("metrics.latency.fallbacks"), theme: slot(6) },
  }
  return (
    <ChartCard title={t("metrics.latency.errors")} hint={t("metrics.latency.errorsHint")}>
      {items.length === 0 ? (
        <p className="py-6 text-center text-sm text-muted-foreground">{t("metrics.latency.noErrors")}</p>
      ) : (
        <RankedBars items={items} config={config} format={(v) => count(v, i18n.language)} />
      )}
    </ChartCard>
  )
}

/** Median and p90 per tool over the window, slowest first. */
export function ToolsChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const byTool = new Map<string, { n: number; p50: number; p90: number }>()
  for (const s of select(feed.series, "tool.call_ms")) {
    const merged = overall(s)
    if (merged.p50 == null || merged.p90 == null) continue
    const known = byTool.get(s.labels.tool) ?? { n: 0, p50: 0, p90: 0 }
    const n = known.n + merged.n
    byTool.set(s.labels.tool, {
      n,
      p50: (known.p50 * known.n + merged.p50 * merged.n) / n,
      p90: (known.p90 * known.n + merged.p90 * merged.n) / n,
    })
  }
  const items: RankedItem[] = [...byTool.entries()]
    .map(([tool, m]) => ({ label: tool, p50: m.p50, p90: m.p90 }))
    .sort((a, b) => Number(b.p90) - Number(a.p90))
    .slice(0, 10)
  const config: ChartConfig = {
    p50: { label: t("metrics.percentile.p50"), theme: PERCENTILES.p50 },
    p90: { label: t("metrics.percentile.p90"), theme: PERCENTILES.p90 },
  }
  return (
    <ChartCard title={t("metrics.latency.tools")} hint={t("metrics.latency.toolsHint")} empty={items.length === 0}>
      <RankedBars items={items} config={config} format={(v) => ms(v, i18n.language)} />
    </ChartCard>
  )
}
