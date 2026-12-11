import { useTranslation } from "react-i18next"

import type { ChartConfig } from "@/components/ui/chart"
import type { Series } from "@/features/metrics/api/metrics-schema"
import { ChartCard } from "@/features/metrics/charts/chart-card"
import { TimeChart } from "@/features/metrics/charts/time-chart"
import type { FeedState } from "@/features/metrics/lib/feed"
import { bytes, percent } from "@/features/metrics/lib/format"
import { OTHER, PROCESS_GROUPS, slot } from "@/features/metrics/lib/palette"
import { toRows } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"

/** The groups present in `series`, in their fixed palette order. */
function groupsOf(series: Series[]): { group: string; series: Series }[] {
  return series
    .filter((s) => s.labels.process)
    .map((s) => ({ group: s.labels.process, series: s }))
    .sort((a, b) => rank(a.group) - rank(b.group))
}

function rank(group: string): number {
  const index = (PROCESS_GROUPS as readonly string[]).indexOf(group)
  return index < 0 ? PROCESS_GROUPS.length : index
}

function useGroupConfig(groups: string[], extra?: string): ChartConfig {
  const { t } = useTranslation()
  const config: ChartConfig = {}
  for (const group of groups) {
    config[group] = { label: t(`metrics.group.${group}`, group), theme: slot(rank(group)) }
  }
  if (extra) config.system = { label: extra, theme: OTHER }
  return config
}

/** CPU per process group, stacked, with the rest of the machine on top in grey. */
export function CpuChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const groups = groupsOf(select(feed.series, "process.cpu"))
  const system = select(feed.series, "system.cpu")[0]
  const columns = groups.map(({ group, series }) => ({ key: group, series, value: (p: { v?: number | null }) => p.v ?? null }))
  const rows = toRows([...columns, { key: "machine", series: system, value: (p) => p.v ?? null }])
  for (const row of rows) {
    const ours = groups.reduce((sum, { group }) => sum + (row[group] ?? 0), 0)
    row.system = row.machine == null ? null : Math.max(0, row.machine - ours)
    delete row.machine
  }
  const names = groups.map((g) => g.group)
  const config = useGroupConfig(names, t("metrics.load.system"))
  return (
    <ChartCard title={t("metrics.load.cpu")} hint={t("metrics.load.cpuHint")} empty={rows.length === 0}>
      <TimeChart rows={rows} config={config} form="area" window={feed.window} format={(v) => percent(v, i18n.language)} />
    </ChartCard>
  )
}

/** Resident memory per process group, stacked. */
export function MemoryChart({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const groups = groupsOf(select(feed.series, "process.rss"))
  const rows = toRows(groups.map(({ group, series }) => ({ key: group, series, value: (p) => p.v ?? null })))
  const config = useGroupConfig(groups.map((g) => g.group))
  return (
    <ChartCard title={t("metrics.load.memory")} hint={t("metrics.load.memoryHint")} empty={rows.length === 0}>
      <TimeChart rows={rows} config={config} form="area" window={feed.window} format={(v) => bytes(v, i18n.language)} />
    </ChartCard>
  )
}
