import { useTranslation } from "react-i18next"
import { AlarmClockIcon, CalendarClockIcon, EyeIcon, ListChecksIcon } from "lucide-react"

import { StatCard } from "@/components/section-cards"
import { byRelevance, formatRunTime } from "@/features/schedule/domain/when"
import type { Schedule } from "@/shared/api/schedule-schema"
import type { Watches } from "@/shared/api/watch-schema"
import type { Resource } from "@/shared/lib/use-resource"
import { BentoTile } from "@/shared/ui/bento-grid"
import { StatusDot } from "@/shared/ui/status-dot"

type ScheduleStatsProps = { schedule: Schedule; watches: Resource<Watches> }

/** Four counters above the tables: active jobs, the next run, active watches, the scheduler switch. */
export function ScheduleStats({ schedule, watches }: ScheduleStatsProps) {
  const { t, i18n } = useTranslation()
  const active = schedule.jobs.filter((job) => job.state === "active")
  const next = active.filter((job) => job.next_run).sort(byRelevance)[0]
  const watching = watches.state === "ready" ? watches.data.watches.filter((w) => w.state === "active").length : null
  return (
    <>
      <BentoTile>
        <StatCard
          label={t("layout.schedule.activeJobs")}
          icon={ListChecksIcon}
          value={active.length}
          footer={t("layout.schedule.totalJobs", { count: schedule.jobs.length })}
        />
      </BentoTile>
      <BentoTile>
        <StatCard
          label={t("layout.schedule.nextRun")}
          icon={CalendarClockIcon}
          value={
            <span className="text-lg">
              {next?.next_run ? formatRunTime(next.next_run, next.zone, i18n.language) : "—"}
            </span>
          }
          footer={next ? (next.detail ?? t(`schedule.kinds.${next.kind}`)) : t("overviewCards.upcomingEmpty")}
        />
      </BentoTile>
      <BentoTile>
        <StatCard
          label={t("layout.schedule.activeWatches")}
          icon={EyeIcon}
          value={watching ?? "—"}
          footer={
            watches.state === "ready" && !watches.data.enabled
              ? t("layout.schedule.watchesOff")
              : t("layout.overview.watchesHint")
          }
        />
      </BentoTile>
      <BentoTile>
        <StatCard
          label={t("settings.scheduler.title")}
          icon={AlarmClockIcon}
          value={schedule.enabled ? t("layout.schedule.on") : t("layout.schedule.off")}
          footer={
            <>
              <StatusDot tone={schedule.enabled ? "live" : "muted"} />
              {schedule.enabled ? t("layout.schedule.firing") : t("layout.schedule.paused")}
            </>
          }
          href="#/settings/automation"
        />
      </BentoTile>
    </>
  )
}
