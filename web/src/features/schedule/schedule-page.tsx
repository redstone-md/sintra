import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { AlarmClockIcon, EyeIcon, ListChecksIcon, SettingsIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { useClient } from "@/features/auth/session-context"
import { JobTable } from "@/features/schedule/job-table"
import { scheduleStats } from "@/features/schedule/schedule-stats"
import { WatchSection } from "@/features/schedule/watch-section"
import { useResource } from "@/shared/lib/use-resource"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import { RefreshButton } from "@/shared/ui/refresh-button"

/** Every scheduled job and watch, as two tabs of tables, with a cancel button on active ones. */
export function SchedulePage() {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.schedule(), [client])
  const [resource, reload] = useResource(load)
  const loadWatches = useCallback(() => client.watches(), [client])
  const [watches, reloadWatches] = useResource(loadWatches)
  const reloadAll = () => {
    reload()
    reloadWatches()
  }
  const schedule = resource.state === "ready" ? resource.data : null
  const watchCount = watches.state === "ready" ? watches.data.watches.length : null

  return (
    <Page>
      <PageHeader
        icon={AlarmClockIcon}
        title={t("schedule.title")}
        description={t("schedule.description")}
        actions={
          <>
            <Button variant="ghost" size="sm" asChild>
              <a href="#/settings/automation">
                <SettingsIcon />
                {t("settings.scheduler.title")}
              </a>
            </Button>
            <RefreshButton onClick={reloadAll} busy={resource.state === "loading"} />
          </>
        }
        stats={schedule ? scheduleStats(schedule, watches, t, i18n.language) : undefined}
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-10", "h-80"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {schedule && (
        <>
          {!schedule.enabled && (
            <Alert>
              <AlarmClockIcon />
              <AlertDescription>{t("schedule.disabled")}</AlertDescription>
            </Alert>
          )}
          <Tabs defaultValue="jobs" className="gap-4">
            <TabsList>
              <TabsTrigger value="jobs">
                <ListChecksIcon />
                {t("dash.schedule.jobs")}
                <Badge variant="secondary" className="font-mono">
                  {schedule.jobs.length}
                </Badge>
              </TabsTrigger>
              <TabsTrigger value="watches">
                <EyeIcon />
                {t("schedule.watches.title")}
                {watchCount !== null && (
                  <Badge variant="secondary" className="font-mono">
                    {watchCount}
                  </Badge>
                )}
              </TabsTrigger>
            </TabsList>
            <TabsContent value="jobs">
              {schedule.jobs.length === 0 ? (
                <EmptyState framed icon={AlarmClockIcon} title={t("schedule.empty")} description={t("schedule.emptyHint")} />
              ) : (
                <Card className="py-0">
                  <CardContent className="px-0">
                    <JobTable jobs={schedule.jobs} onChanged={reload} />
                  </CardContent>
                </Card>
              )}
            </TabsContent>
            <TabsContent value="watches">
              <WatchSection resource={watches} reload={reloadWatches} />
            </TabsContent>
          </Tabs>
        </>
      )}
    </Page>
  )
}
