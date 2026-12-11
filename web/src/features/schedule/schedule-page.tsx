import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { AlarmClockIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Card, CardContent } from "@/components/ui/card"
import { useClient } from "@/features/auth/session-context"
import { JobTable } from "@/features/schedule/job-table"
import { ScheduleStats } from "@/features/schedule/schedule-stats"
import { WatchSection } from "@/features/schedule/watch-section"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import { RefreshButton } from "@/shared/ui/refresh-button"

/** Every scheduled job and watch, with a cancel button on active ones. */
export function SchedulePage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.schedule(), [client])
  const [resource, reload] = useResource(load)
  const loadWatches = useCallback(() => client.watches(), [client])
  const [watches, reloadWatches] = useResource(loadWatches)
  const reloadAll = () => {
    reload()
    reloadWatches()
  }

  return (
    <Page>
      <PageHeader
        title={t("schedule.title")}
        description={t("schedule.description")}
        actions={<RefreshButton onClick={reloadAll} busy={resource.state === "loading"} />}
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-80"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && (
        <>
          {!resource.data.enabled && (
            <Alert>
              <AlarmClockIcon />
              <AlertDescription>{t("schedule.disabled")}</AlertDescription>
            </Alert>
          )}
          <BentoGrid>
            <ScheduleStats schedule={resource.data} watches={watches} />
            <BentoTile size="full">
              {resource.data.jobs.length === 0 ? (
                <EmptyState
                  framed
                  icon={AlarmClockIcon}
                  title={t("schedule.empty")}
                  description={t("schedule.emptyHint")}
                />
              ) : (
                <Card className="py-0">
                  <CardContent className="px-0">
                    <JobTable jobs={resource.data.jobs} onChanged={reload} />
                  </CardContent>
                </Card>
              )}
            </BentoTile>
            <BentoTile size="full">
              <WatchSection resource={watches} reload={reloadWatches} />
            </BentoTile>
          </BentoGrid>
        </>
      )}
    </Page>
  )
}
