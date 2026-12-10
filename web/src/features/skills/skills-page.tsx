import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { SparklesIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { useClient } from "@/features/auth/session-context"
import { ActiveSkillsCard } from "@/features/skills/active-card"
import { InstallCard } from "@/features/skills/install-card"
import type { Skill } from "@/shared/api/extensions-schema"
import { useResource } from "@/shared/lib/use-resource"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Skills from the workspace, the data directory and the builtins; install and remove. */
export function SkillsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.skills(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader title={t("skills.title")} description={t("skills.hint")} />
      <div className="grid items-start gap-4 xl:grid-cols-3">
        <div className="min-w-0 xl:col-span-2">
          {resource.state === "loading" && <PageSkeleton blocks={["h-20", "h-20", "h-20"]} />}
          {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
          {resource.state === "ready" && <SkillList skills={resource.data} onChanged={reload} />}
        </div>
        <div className="flex flex-col gap-4">
          <ActiveSkillsCard />
          <InstallCard onInstalled={reload} />
        </div>
      </div>
    </Page>
  )
}

function SkillList({ skills, onChanged }: { skills: Skill[]; onChanged: () => void }) {
  const { t } = useTranslation()
  const client = useClient()

  if (skills.length === 0) {
    return <EmptyState framed icon={SparklesIcon} title={t("skills.emptyTitle")} description={t("skills.emptyText")} />
  }
  const remove = async (name: string) => {
    try {
      await client.removeSkill(name)
      notifySuccess(t("toast.skillRemoved", { name }))
      onChanged()
    } catch (e) {
      notifyError(e)
    }
  }
  return (
    <ItemGroup className="gap-2">
      {skills.map((skill) => (
        <Item key={skill.name} variant="outline" className="bg-card">
          <ItemContent className="min-w-0">
            <ItemTitle className="flex flex-wrap items-center gap-2">
              <span className="font-mono">{skill.name}</span>
              <Badge variant="secondary">{t(`skills.tier.${skill.tier}`)}</Badge>
              {skill.lock !== "unlocked" && (
                <Badge variant={skill.lock === "verified" ? "outline" : "destructive"}>
                  {t(`skills.lock.${skill.lock}`)}
                </Badge>
              )}
            </ItemTitle>
            <ItemDescription className="line-clamp-2">{skill.description}</ItemDescription>
            {skill.source && <p className="font-mono text-xs break-all text-muted-foreground">{skill.source}</p>}
          </ItemContent>
          {skill.tier === "user" && (
            <ItemActions>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={t("skills.remove")}
                title={t("skills.remove")}
                onClick={() => void remove(skill.name)}
              >
                <Trash2Icon />
              </Button>
            </ItemActions>
          )}
        </Item>
      ))}
    </ItemGroup>
  )
}
