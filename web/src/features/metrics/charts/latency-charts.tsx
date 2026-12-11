import { useState } from "react"
import { useTranslation } from "react-i18next"

import type { ChartConfig } from "@/components/ui/chart"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import type { Series } from "@/features/metrics/api/metrics-schema"
import { ChartCard } from "@/features/metrics/charts/chart-card"
import { TimeChart } from "@/features/metrics/charts/time-chart"
import type { FeedState } from "@/features/metrics/lib/feed"
import { ms } from "@/features/metrics/lib/format"
import { OTHER, PATH_STAGES, PERCENTILES, slot } from "@/features/metrics/lib/palette"
import { toRows } from "@/features/metrics/lib/rows"
import { select, seriesKey } from "@/features/metrics/lib/series-store"

const LEVELS = ["p50", "p90", "p99"] as const
/** What the stage chart shows until a series is picked: the LLM, in voice if there is any. */
const DEFAULT_STAGES = ["turn.stage_ms{stage=llm,voice=true}", "turn.stage_ms{stage=llm,voice=false}"]

function usePercentileConfig(): ChartConfig {
  const { t } = useTranslation()
  return Object.fromEntries(LEVELS.map((p) => [p, { label: t(`metrics.percentile.${p}`), theme: PERCENTILES[p] }]))
}

function percentileRows(series: Series | undefined) {
  return toRows(LEVELS.map((p) => ({ key: p, series, value: (point) => point[p] ?? null })))
}

/** p50, p90 and p99 of the voice delay the speaker feels. */
export function VoiceDelayChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const series = select(feed.series, "voice.first_audio_ms")[0]
  const rows = percentileRows(series)
  const config = usePercentileConfig()
  const empty = !series?.points.some((p) => (p.n ?? 0) > 0)
  return (
    <ChartCard title={t("metrics.latency.e2e")} hint={t("metrics.latency.e2eHint")} empty={empty}>
      <TimeChart rows={rows} config={config} form="line" window={feed.window} format={(v) => ms(v, i18n.language)} />
    </ChartCard>
  )
}

/** A readable name for a histogram series: its name and label values. */
function describe(series: Series): string {
  const labels = Object.entries(series.labels)
    .filter(([k]) => k !== "outcome" || series.labels.outcome !== "ok")
    .map(([, v]) => v)
  return labels.length > 0 ? `${series.name} · ${labels.join(" / ")}` : series.name
}

/** Percentiles of any latency the core or the speech engine records, picked from a list. */
export function StageLatencyChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const options = [...feed.series.values()].filter((s) => s.kind === "histogram" && !s.name.startsWith("metrics."))
  const [chosen, setChosen] = useState<string | null>(null)
  const series =
    options.find((s) => seriesKey(s) === chosen) ??
    DEFAULT_STAGES.map((key) => options.find((s) => seriesKey(s) === key)).find(Boolean) ??
    options[0]
  const rows = percentileRows(series)
  const config = usePercentileConfig()
  const format = series?.name.endsWith("_permille")
    ? (v: number) => (v / 1000).toFixed(2)
    : (v: number) => ms(v, i18n.language)
  const picker = (
    <Select value={series ? seriesKey(series) : ""} onValueChange={setChosen}>
      <SelectTrigger size="sm" className="w-44 sm:w-64" aria-label={t("metrics.latency.stage")}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {options.map((s) => (
          <SelectItem key={seriesKey(s)} value={seriesKey(s)}>
            {describe(s)}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  )
  return (
    <ChartCard title={t("metrics.latency.stage")} hint={t("metrics.latency.stageHint")} action={picker} empty={!series}>
      <TimeChart rows={rows} config={config} form="line" window={feed.window} format={format} />
    </ChartCard>
  )
}

/** Median of each stage before the first reply audio, stacked per bucket. */
export function WaitPathChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const stages = select(feed.series, "voice.path_ms")
  const byStage = new Map(stages.map((s) => [s.labels.stage, s]))
  const present = [...PATH_STAGES, "other"].filter((stage) => byStage.has(stage))
  const rows = toRows(present.map((stage) => ({ key: stage, series: byStage.get(stage), value: (p) => p.p50 ?? null })))
  const config: ChartConfig = Object.fromEntries(
    present.map((stage) => {
      const index = (PATH_STAGES as readonly string[]).indexOf(stage)
      return [stage, { label: t(`metrics.stage.${stage}`), theme: index < 0 ? OTHER : slot(index) }]
    }),
  )
  return (
    <ChartCard title={t("metrics.latency.path")} hint={t("metrics.latency.pathHint")} empty={present.length === 0}>
      <TimeChart rows={rows} config={config} form="bar" window={feed.window} format={(v) => ms(v, i18n.language)} />
    </ChartCard>
  )
}
