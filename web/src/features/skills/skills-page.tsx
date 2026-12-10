import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { SparklesIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { FieldError } from "@/components/ui/field"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { InstallCard } from "@/features/skills/install-card"
import type { Skill } from "@/shared/api/extensions-schema"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

/** Skills from the workspace, the data directory and the builtins; install and remove. */
export function SkillsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.skills(), [client])
  const [resource, reload] = useResource(load)

  return (
    <div className="flex flex-1 flex-col gap-4 px-4 lg:px-6">
      <Card>
        <CardHeader>
          <CardTitle>{t("skills.title")}</CardTitle>
          <CardDescription>{t("skills.hint")}</CardDescription>
        </CardHeader>
        <CardContent>
          {resource.state === "loading" && <Skeleton className="h-32" />}
          {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
          {resource.state === "ready" && <SkillList skills={resource.data} onChanged={reload} />}
        </CardContent>
      </Card>
      <InstallCard onInstalled={reload} />
    </div>
  )
}

function SkillList({ skills, onChanged }: { skills: Skill[]; onChanged: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [error, setError] = useState<string | null>(null)

  if (skills.length === 0) {
    return (
      <Empty className="border">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <SparklesIcon />
          </EmptyMedia>
          <EmptyTitle>{t("skills.emptyTitle")}</EmptyTitle>
          <EmptyDescription>{t("skills.emptyText")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    )
  }
  const remove = async (name: string) => {
    setError(null)
    try {
      await client.removeSkill(name)
      onChanged()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }
  return (
    <ItemGroup className="gap-2">
      {error && <FieldError>{error}</FieldError>}
      {skills.map((skill) => (
        <Item key={skill.name} variant="outline">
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
