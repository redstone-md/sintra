import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { AlarmClockIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { JobTable } from "@/features/schedule/job-table"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

/** Every scheduled job, with a cancel button on active ones. */
export function SchedulePage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.schedule(), [client])
  const [resource, reload] = useResource(load)

  if (resource.state === "loading") {
    return (
      <div className="px-4 lg:px-6" aria-busy="true">
        <Skeleton className="h-96" />
      </div>
    )
  }
  if (resource.state === "error") {
    return (
      <div className="px-4 lg:px-6">
        <LoadError error={resource.error} onRetry={reload} />
      </div>
    )
  }
  const { enabled, jobs } = resource.data
  return (
    <div className="flex flex-1 flex-col gap-4 px-4 lg:px-6">
      {!enabled && (
        <Alert>
          <AlarmClockIcon />
          <AlertDescription>{t("schedule.disabled")}</AlertDescription>
        </Alert>
      )}
      <Card>
        <CardHeader>
          <CardTitle>{t("schedule.title")}</CardTitle>
          <CardDescription>{t("schedule.description")}</CardDescription>
        </CardHeader>
        <CardContent>
          {jobs.length === 0 ? (
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <AlarmClockIcon />
                </EmptyMedia>
                <EmptyTitle>{t("schedule.empty")}</EmptyTitle>
                <EmptyDescription>{t("schedule.emptyHint")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <JobTable jobs={jobs} onChanged={reload} />
          )}
        </CardContent>
      </Card>
    </div>
  )
}
