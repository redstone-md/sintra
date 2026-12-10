import { useState } from "react"
import { useTranslation } from "react-i18next"
import { AppWindowIcon, MonitorIcon, XIcon } from "lucide-react"
import { cn } from "cn"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import type { BrowserTab } from "@/shared/api/browser-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"

type TabListProps = {
  tabs: BrowserTab[]
  selected: string | null
  onSelect: (id: string) => void
  onChanged: () => void
}

/** Every open tab with the conversation that owns it; pick one for the live view or close it. */
export function TabList({ tabs, selected, onSelect, onChanged }: TabListProps) {
  const { t } = useTranslation()
  const client = useClient()
  const [closing, setClosing] = useState<string | null>(null)

  if (tabs.length === 0) {
    return <EmptyState framed icon={AppWindowIcon} title={t("browser.empty")} description={t("browser.emptyHint")} />
  }
  const close = (id: string) => {
    setClosing(id)
    client.browser.close(id).then(
      () => {
        setClosing(null)
        notifySuccess(t("browser.closed"))
        onChanged()
      },
      (error: unknown) => {
        setClosing(null)
        notifyError(error, t("browser.closeFailed"))
      },
    )
  }

  return (
    <ItemGroup className="gap-2">
      {tabs.map((tab) => (
        <Item key={tab.id} variant="outline" className={cn(tab.id === selected && "border-primary")}>
          <ItemContent className="min-w-0">
            <ItemTitle className="w-full min-w-0">
              <Badge variant="secondary" className="font-mono">
                {tab.id}
              </Badge>
              <span className="truncate" title={tab.title}>
                {tab.title || tab.url}
              </span>
            </ItemTitle>
            <ItemDescription className="truncate font-mono text-xs" title={tab.url}>
              {tab.url}
            </ItemDescription>
            <ItemDescription className="text-xs">
              {tab.owner} · {t("browser.idle", { seconds: tab.idle_seconds })}
            </ItemDescription>
          </ItemContent>
          <ItemActions>
            <Button variant="outline" size="sm" onClick={() => onSelect(tab.id)}>
              <MonitorIcon />
              {t("browser.watch")}
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              disabled={closing !== null}
              aria-label={t("browser.closeLabel", { id: tab.id })}
              title={t("browser.close")}
              onClick={() => close(tab.id)}
            >
              {closing === tab.id ? <Spinner /> : <XIcon />}
            </Button>
          </ItemActions>
        </Item>
      ))}
    </ItemGroup>
  )
}
