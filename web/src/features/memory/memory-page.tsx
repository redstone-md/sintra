import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { BrainIcon, SettingsIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useClient } from "@/features/auth/session-context"
import { PeopleRail } from "@/features/memory/people-rail"
import { PersonMemoryCard } from "@/features/memory/person-memory"
import { useResource } from "@/shared/lib/use-resource"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Long-term memory per person, as a list and a detail: pick someone, then edit their profile and facts. */
export function MemoryPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.memoryPeople(), [client])
  const [resource, reload] = useResource(load)
  const [chosen, setChosen] = useState<string | null>(null)

  const people = resource.state === "ready" ? resource.data.people : []
  const current = chosen ?? people[0]?.id ?? null
  const facts = people.reduce((sum, person) => sum + person.facts, 0)
  return (
    <Page>
      <PageHeader
        icon={BrainIcon}
        title={t("memory.title")}
        description={t("memory.description")}
        actions={
          <Button variant="ghost" size="sm" asChild>
            <a href="#/settings/assistant">
              <SettingsIcon />
              {t("dash.memory.settings")}
            </a>
          </Button>
        }
        stats={
          resource.state === "ready"
            ? [
                { label: t("dash.memory.peopleLabel"), value: people.length },
                { label: t("dash.memory.facts"), value: facts },
                { label: t("dash.memory.profiles"), value: people.filter((p) => p.has_profile).length },
                {
                  label: t("dash.memory.state"),
                  value: resource.data.enabled ? t("layout.schedule.on") : t("layout.schedule.off"),
                  tone: resource.data.enabled ? "live" : "muted",
                },
              ]
            : undefined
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
      {current && (
        <div className="grid items-start gap-4 lg:grid-cols-[17rem_minmax(0,1fr)]">
          {/* A list on wide screens, a select on phones where the list would push the memory far down. */}
          <div className="hidden lg:sticky lg:top-[calc(var(--header-height)+1rem)] lg:block">
            <PeopleRail people={people} current={current} onChoose={setChosen} />
          </div>
          <Select value={current} onValueChange={setChosen}>
            <SelectTrigger aria-label={t("memory.person")} className="w-full lg:hidden">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {people.map((person) => (
                <SelectItem key={person.id} value={person.id}>
                  <span className={person.name ? undefined : "font-mono"}>{person.name ?? person.id}</span>
                  <Badge variant="secondary">{t("memory.factCount", { count: person.facts })}</Badge>
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <PersonMemoryCard key={current} id={current} />
        </div>
      )}
    </Page>
  )
}
