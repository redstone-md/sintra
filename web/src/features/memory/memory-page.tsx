import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { BrainIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useClient } from "@/features/auth/session-context"
import { PersonMemoryCard } from "@/features/memory/person-memory"
import { useResource } from "@/shared/lib/use-resource"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Long-term memory per person: pick someone, then edit their profile and facts. */
export function MemoryPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.memoryPeople(), [client])
  const [resource, reload] = useResource(load)
  const [chosen, setChosen] = useState<string | null>(null)

  const people = resource.state === "ready" ? resource.data.people : []
  const current = chosen ?? people[0]?.id ?? null
  return (
    <Page>
      <PageHeader
        title={t("memory.title")}
        description={t("memory.description")}
        actions={
          people.length > 0 && (
            <Select value={current ?? undefined} onValueChange={setChosen}>
              <SelectTrigger aria-label={t("memory.person")} className="w-full sm:w-64">
                <SelectValue />
              </SelectTrigger>
              <SelectContent align="end">
                {people.map((person) => (
                  <SelectItem key={person.id} value={person.id}>
                    <span className={person.name ? undefined : "font-mono"}>{person.name ?? person.id}</span>
                    <Badge variant="secondary">{t("memory.factCount", { count: person.facts })}</Badge>
                    {!person.listed && <Badge variant="outline">{t("memory.unlisted")}</Badge>}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )
        }
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-96"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && !resource.data.enabled && (
        <Alert>
          <BrainIcon />
          <AlertDescription>{t("memory.disabled")}</AlertDescription>
        </Alert>
      )}
      {resource.state === "ready" && people.length === 0 && (
        <EmptyState framed icon={BrainIcon} title={t("memory.empty")} description={t("memory.emptyHint")} />
      )}
      {current && <PersonMemoryCard key={current} id={current} />}
    </Page>
  )
}
