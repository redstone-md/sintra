import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { BrainIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Field, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { PersonMemoryCard } from "@/features/memory/person-memory"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

/** Long-term memory per person: pick someone, then edit their profile and facts. */
export function MemoryPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.memoryPeople(), [client])
  const [resource, reload] = useResource(load)
  const [chosen, setChosen] = useState<string | null>(null)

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
  const { enabled, people } = resource.data
  const current = chosen ?? people[0]?.id ?? null
  return (
    <div className="flex flex-1 flex-col gap-4 px-4 lg:px-6">
      {!enabled && (
        <Alert>
          <BrainIcon />
          <AlertDescription>{t("memory.disabled")}</AlertDescription>
        </Alert>
      )}
      <Card>
        <CardHeader>
          <CardTitle>{t("memory.title")}</CardTitle>
          <CardDescription>{t("memory.description")}</CardDescription>
        </CardHeader>
        <CardContent>
          {people.length === 0 ? (
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <BrainIcon />
                </EmptyMedia>
                <EmptyTitle>{t("memory.empty")}</EmptyTitle>
                <EmptyDescription>{t("memory.emptyHint")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <Field>
              <FieldLabel htmlFor="memory-person">{t("memory.person")}</FieldLabel>
              <Select value={current ?? undefined} onValueChange={setChosen}>
                <SelectTrigger id="memory-person" className="w-full sm:w-80">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {people.map((person) => (
                    <SelectItem key={person.id} value={person.id}>
                      <span className="font-mono">{person.id}</span>
                      <Badge variant="secondary">{t("memory.factCount", { count: person.facts })}</Badge>
                      {!person.listed && <Badge variant="outline">{t("memory.unlisted")}</Badge>}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </Field>
          )}
        </CardContent>
      </Card>
      {current && <PersonMemoryCard key={current} id={current} />}
    </div>
  )
}
