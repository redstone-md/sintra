import { useTranslation } from "react-i18next"
import { AlarmClockIcon, ArrowRightIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Item, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { byRelevance, formatRunTime } from "@/features/schedule/domain/when"
import type { Schedule } from "@/shared/api/schedule-schema"
import { EmptyState } from "@/shared/ui/empty-state"

const SHOWN = 4

/** The next few active jobs; the schedule page has the rest. */
export function UpcomingCard({ schedule }: { schedule: Schedule | null }) {
  const { t, i18n } = useTranslation()
  if (!schedule) return null
  const next = schedule.jobs
    .filter((job) => job.state === "active" && job.next_run)
    .sort(byRelevance)
    .slice(0, SHOWN)

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("overviewCards.upcoming")}</CardTitle>
        <CardDescription>{t("overviewCards.upcomingHint")}</CardDescription>
        <CardAction>
          <Button variant="ghost" size="sm" asChild>
            <a href="#/schedule">
              {t("overviewCards.viewAll")}
              <ArrowRightIcon />
            </a>
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent>
        {next.length === 0 ? (
          <EmptyState icon={AlarmClockIcon} title={t("overviewCards.upcomingEmpty")} className="p-4 md:p-6" />
        ) : (
          <ItemGroup className="gap-0 divide-y">
            {next.map((job) => (
              <Item key={job.id} size="sm" className="rounded-none px-0">
                <ItemContent className="min-w-0">
                  <ItemTitle className="truncate">{job.detail ?? t(`schedule.kinds.${job.kind}`)}</ItemTitle>
                  <ItemDescription>
                    {t(`schedule.kinds.${job.kind}`)} · <span className="font-mono">{job.recipient}</span>
                  </ItemDescription>
                </ItemContent>
                <span className="shrink-0 text-right text-sm tabular-nums text-muted-foreground">
                  {job.next_run && formatRunTime(job.next_run, job.zone, i18n.language)}
                </span>
              </Item>
            ))}
          </ItemGroup>
        )}
      </CardContent>
    </Card>
  )
}
