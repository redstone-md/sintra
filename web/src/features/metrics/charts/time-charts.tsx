import { useTranslation } from "react-i18next"

import type { ChartConfig } from "@/components/ui/chart"
import type { Series } from "@/features/metrics/api/metrics-schema"
import { ChartCard } from "@/features/metrics/charts/chart-card"
import { TimeChart } from "@/features/metrics/charts/time-chart"
import type { FeedState } from "@/features/metrics/lib/feed"
import { percent } from "@/features/metrics/lib/format"
import { OTHER, slot } from "@/features/metrics/lib/palette"
import { toRows, type Column } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"

const SPEECH_STAGES = ["listen", "final", "tts"] as const
/** Busiest entities get their own colour; the rest fold into "other". */
const MAX_ENTITIES = 6

/** Speech engine work per stage as a percent of one core, stacked. */
export function SpeechBusyChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const series = select(feed.series, "speech.busy_us")
  const columns: Column[] = SPEECH_STAGES.map((stage) => ({
    key: stage,
    series: series.find((s) => s.labels.stage === stage),
    // Busy microseconds per bucket over the bucket's length.
    value: (p, step) => (p.v == null ? null : (p.v / (step * 1e6)) * 100),
  }))
  const rows = toRows(columns)
  const config: ChartConfig = {}
  SPEECH_STAGES.forEach((stage, i) => {
    config[stage] = { label: t(`metrics.stage.${stage}`), theme: slot(i) }
  })
  return (
    <ChartCard title={t("metrics.time.speech")} hint={t("metrics.time.speechHint")} empty={rows.length === 0}>
      <TimeChart rows={rows} config={config} form="area" window={feed.window} format={(v) => percent(v, i18n.language)} />
    </ChartCard>
  )
}

type Waiter = { name: string; series: Series[] }

/** Groups histogram series by one label into entities ranked by time spent. */
function waiters(series: Series[], label: (s: Series) => string): Waiter[] {
  const byName = new Map<string, Series[]>()
  for (const s of series) byName.set(label(s), [...(byName.get(label(s)) ?? []), s])
  const spent = (w: Series[]) => w.reduce((sum, s) => sum + s.points.reduce((a, p) => a + (p.sum ?? 0), 0), 0)
  return [...byName.entries()]
    .map(([name, list]) => ({ name, series: list }))
    .sort((a, b) => spent(b.series) - spent(a.series))
}

/**
 * Average concurrency per LLM model and tool: time spent in calls finished
 * in a bucket over the bucket's length. Keys are k0, k1… because model names
 * hold characters that cannot appear in CSS variable names.
 */
export function WaitingChart({ feed }: { feed: FeedState }) {
  const { t } = useTranslation()
  const entities = [
    ...waiters(select(feed.series, "llm.total_ms"), (s) => `${s.labels.provider}/${s.labels.model}`).map((w) => ({
      ...w,
      label: t("metrics.time.llm", { name: w.name }),
    })),
    ...waiters(select(feed.series, "tool.call_ms"), (s) => s.labels.tool).map((w) => ({
      ...w,
      label: t("metrics.time.tool", { name: w.name }),
    })),
  ]
  const shown = entities.slice(0, MAX_ENTITIES)
  const rest = entities.slice(MAX_ENTITIES)
  const byTime = new Map<number, Record<string, number>>()
  const add = (key: string, list: Series[]) => {
    for (const s of list) {
      for (const p of s.points) {
        const row = byTime.get(p.t) ?? {}
        row[key] = (row[key] ?? 0) + (p.sum ?? 0) / (s.step * 1000)
        byTime.set(p.t, row)
      }
    }
  }
  const config: ChartConfig = {}
  shown.forEach((entity, i) => {
    config[`k${i}`] = { label: entity.label, theme: slot(i) }
    add(`k${i}`, entity.series)
  })
  if (rest.length > 0) {
    config.other = { label: t("metrics.stage.other"), theme: OTHER }
    add("other", rest.flatMap((e) => e.series))
  }
  const rows = [...byTime.entries()].sort(([a], [b]) => a - b).map(([time, values]) => ({ t: time, ...values }))
  const format = (v: number) => v.toFixed(v < 10 ? 2 : 0)
  return (
    <ChartCard title={t("metrics.time.waiting")} hint={t("metrics.time.waitingHint")} empty={rows.length === 0}>
      <TimeChart rows={rows} config={config} form="bar" window={feed.window} format={format} />
    </ChartCard>
  )
}
