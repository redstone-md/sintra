import { useTranslation } from "react-i18next"
import { EyeIcon } from "lucide-react"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { WatchTable } from "@/features/schedule/watch-table"
import type { Watches } from "@/shared/api/watch-schema"
import type { Resource } from "@/shared/lib/use-resource"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"

/** The watches the agent set, below the scheduled jobs. */
export function WatchSection({ resource, reload }: { resource: Resource<Watches>; reload: () => void }) {
  const { t } = useTranslation()

  return (
    <Card className="gap-0 pb-0">
      <CardHeader className="pb-4">
        <CardTitle>{t("schedule.watches.title")}</CardTitle>
        <CardDescription>
          {resource.state === "ready" && !resource.data.enabled
            ? t("schedule.watches.disabled")
            : t("schedule.watches.description")}
        </CardDescription>
      </CardHeader>
      <CardContent className="px-0">
        {resource.state === "loading" && <Skeleton className="mx-4 mb-4 h-24" />}
        {resource.state === "error" && (
          <div className="px-4 pb-4">
            <LoadError error={resource.error} onRetry={reload} />
          </div>
        )}
        {resource.state === "ready" &&
          (resource.data.watches.length === 0 ? (
            <EmptyState icon={EyeIcon} title={t("schedule.watches.empty")} description={t("schedule.watches.emptyHint")} />
          ) : (
            <WatchTable watches={resource.data.watches} onChanged={reload} />
          ))}
      </CardContent>
    </Card>
  )
}
