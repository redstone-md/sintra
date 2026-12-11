import { useTranslation } from "react-i18next"
import { ActivityIcon, AudioWaveformIcon, type LucideIcon } from "lucide-react"
import { Area, AreaChart } from "recharts"

import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { ChartContainer, type ChartConfig } from "@/components/ui/chart"
import type { Series } from "@/features/metrics/api/metrics-schema"
import { ms, percent } from "@/features/metrics/lib/format"
import { slot } from "@/features/metrics/lib/palette"
import { latest, overall, toRows, type Row } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"
import { useMetrics } from "@/features/metrics/lib/use-metrics"

// Both tiles read one shared stream with only the series they draw.
const TILE_SERIES = ["process.cpu", "voice.first_audio_ms"]
const SPARK: ChartConfig = { v: { label: "v", theme: slot(0) } }

function Sparkline({ rows }: { rows: Row[] }) {
  return (
    <ChartContainer config={SPARK} className="aspect-auto h-12 w-full">
      <AreaChart data={rows} margin={{ top: 2, right: 0, bottom: 0, left: 0 }}>
        <Area
          dataKey="v"
          type="monotone"
          stroke="var(--color-v)"
          fill="var(--color-v)"
          fillOpacity={0.2}
          strokeWidth={2}
          isAnimationActive={false}
          connectNulls
        />
      </AreaChart>
    </ChartContainer>
  )
}

type SparkTileProps = { label: string; icon: LucideIcon; value: string; footer: string; rows: Row[] }

function SparkTile({ label, icon: Icon, value, footer, rows }: SparkTileProps) {
  return (
    <Card className="relative gap-3 has-[a:hover]:bg-accent/40">
      <CardHeader>
        <CardDescription>
          <a href="#/monitoring" className="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring">
            {label}
          </a>
        </CardDescription>
        <CardTitle className="font-mono text-2xl font-semibold tabular-nums">{value}</CardTitle>
        <CardAction>
          <Icon aria-hidden className="size-4 text-muted-foreground" />
        </CardAction>
      </CardHeader>
      <div className="px-6">
        <Sparkline rows={rows} />
      </div>
      <CardFooter className="text-sm text-muted-foreground">{footer}</CardFooter>
    </Card>
  )
}

const sum = (series: Series[]) => series.reduce((total, s) => total + (latest(s) ?? 0), 0)

/** CPU of Sintra and its children now, with the last 15 minutes behind it. */
export function CpuTile() {
  const { t, i18n } = useTranslation()
  const feed = useMetrics("15m", TILE_SERIES)
  const cpu = select(feed.series, "process.cpu")
  const rows = toRows(cpu.map((s, i) => ({ key: `g${i}`, series: s, value: (p) => p.v ?? 0 }))).map((row) => ({
    t: row.t,
    v: Object.entries(row).reduce((total, [key, value]) => (key === "t" ? total : total + (value ?? 0)), 0),
  }))
  const group = (name: string) => percent(latest(cpu.find((s) => s.labels.process === name)) ?? 0, i18n.language)
  return (
    <SparkTile
      label={t("metrics.tile.cpu")}
      icon={ActivityIcon}
      value={percent(sum(cpu), i18n.language)}
      footer={t("metrics.tile.cpuHint", { core: group("sintra"), speech: group("sintra-speech") })}
      rows={rows}
    />
  )
}

/** Median delay from the end of speech to the first reply audio. */
export function VoiceTile() {
  const { t, i18n } = useTranslation()
  const feed = useMetrics("15m", TILE_SERIES)
  const series = select(feed.series, "voice.first_audio_ms")[0]
  const rows = toRows([{ key: "v", series, value: (p) => p.p50 ?? null }])
  const { n, p50 } = overall(series)
  return (
    <SparkTile
      label={t("metrics.tile.voice")}
      icon={AudioWaveformIcon}
      value={ms(p50, i18n.language)}
      footer={n > 0 ? t("metrics.tile.voiceHint") : t("metrics.tile.noTurns")}
      rows={rows}
    />
  )
}
