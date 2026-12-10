import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { PowerOffIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Item, ItemActions, ItemContent, ItemGroup, ItemTitle } from "@/components/ui/item"
import { useClient } from "@/features/auth/session-context"
import type { ActiveSkills } from "@/shared/api/extensions-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Skills switched on per conversation, each with a button to switch it off. */
export function ActiveSkillsCard() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.activeSkills(), [client])
  const [resource, reload] = useResource(load)
  const [shown, setShown] = useState<ActiveSkills | null>(null)
  const list = shown ?? (resource.state === "ready" ? resource.data : null)

  const off = async (conversation: string, names: string[]) => {
    try {
      setShown(await client.deactivateSkill(conversation, names.length === 1 ? names[0] : undefined))
      notifySuccess(t("skills.active.switchedOff", { name: names.join(", ") }))
    } catch (e) {
      notifyError(e)
    }
  }
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("skills.active.title")}</CardTitle>
        <CardDescription>{t("skills.active.hint")}</CardDescription>
      </CardHeader>
      <CardContent>
        {resource.state === "loading" && <PageSkeleton blocks={["h-12"]} />}
        {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
        {list?.length === 0 && <p className="text-sm text-muted-foreground">{t("skills.active.empty")}</p>}
        {list && list.length > 0 && (
          <ItemGroup className="gap-2">
            {list.map(({ conversation, skills }) => (
              <Item key={conversation} variant="outline" size="sm">
                <ItemContent className="min-w-0">
                  <ItemTitle className="font-mono text-xs break-all">
                    {label(conversation, t("skills.active.dashboard"))}
                  </ItemTitle>
                  <div className="flex flex-wrap gap-1">
                    {skills.map((name) => (
                      <Badge key={name} variant="secondary" className="gap-1 pr-0.5 font-mono">
                        {name}
                        <Button
                          variant="ghost"
                          size="icon-sm"
                          className="size-5"
                          aria-label={t("skills.active.offLabel", { name, conversation })}
                          title={t("skills.active.off")}
                          onClick={() => void off(conversation, [name])}
                        >
                          <PowerOffIcon />
                        </Button>
                      </Badge>
                    ))}
                  </div>
                </ItemContent>
                {skills.length > 1 && (
                  <ItemActions>
                    <Button variant="outline" size="sm" onClick={() => void off(conversation, skills)}>
                      {t("skills.active.allOff")}
                    </Button>
                  </ItemActions>
                )}
              </Item>
            ))}
          </ItemGroup>
        )}
      </CardContent>
    </Card>
  )
}

/** A history key as a person reads it: the dashboard's sessions get a name. */
function label(conversation: string, dashboard: string): string {
  return conversation.startsWith("dashboard:") ? `${dashboard} ${conversation.slice(10, 18)}` : conversation
}
