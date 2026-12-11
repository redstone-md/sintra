import type { TFunction } from "i18next"

import { byRelevance, formatRunTime } from "@/features/schedule/domain/when"
import type { Schedule } from "@/shared/api/schedule-schema"
import type { Watches } from "@/shared/api/watch-schema"
import type { Resource } from "@/shared/lib/use-resource"
import type { Stat } from "@/shared/ui/stat-strip"

/** The header figures: active jobs, the next run, active watches and the scheduler switch. */
export function scheduleStats(schedule: Schedule, watches: Resource<Watches>, t: TFunction, lang: string): Stat[] {
  const active = schedule.jobs.filter((job) => job.state === "active")
  const next = active.filter((job) => job.next_run).sort(byRelevance)[0]
  const watching = watches.state === "ready" ? watches.data.watches.filter((w) => w.state === "active").length : null
  return [
    {
      label: t("layout.schedule.activeJobs"),
      value: active.length,
      hint: t("layout.schedule.totalJobs", { count: schedule.jobs.length }),
    },
    {
      label: t("layout.schedule.nextRun"),
      value: <span className="text-lg">{next?.next_run ? formatRunTime(next.next_run, next.zone, lang) : "—"}</span>,
      hint: next ? (next.detail ?? t(`schedule.kinds.${next.kind}`)) : t("overviewCards.upcomingEmpty"),
    },
    {
      label: t("layout.schedule.activeWatches"),
      value: watching ?? "—",
      hint: watches.state === "ready" && !watches.data.enabled ? t("layout.schedule.watchesOff") : t("layout.overview.watchesHint"),
    },
    {
      label: t("settings.scheduler.title"),
      value: schedule.enabled ? t("layout.schedule.on") : t("layout.schedule.off"),
      tone: schedule.enabled ? "live" : "muted",
      hint: schedule.enabled ? t("layout.schedule.firing") : t("layout.schedule.paused"),
    },
  ]
}
