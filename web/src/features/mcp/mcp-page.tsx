import { useState } from "react"
import { useTranslation } from "react-i18next"
import { PlugIcon, PlusIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Skeleton } from "@/components/ui/skeleton"
import { ServerCard } from "@/features/mcp/server-card"
import { newDraft, toDraft, type ServerDraft } from "@/features/mcp/server-draft"
import { ServerSheet } from "@/features/mcp/server-sheet"
import { useMcp } from "@/features/mcp/use-mcp"
import type { KeySource } from "@/shared/api/schema"
import { LoadError } from "@/shared/ui/load-error"

/** MCP servers: live status, tools with switches, add, edit, test and remove. */
export function McpPage() {
  const { t } = useTranslation()
  const { feed, refresh, apply } = useMcp()
  const [editing, setEditing] = useState<{ draft: ServerDraft; original: string | null } | null>(null)

  if (feed.state === "loading") {
    return (
      <div className="flex flex-col gap-4 px-4 lg:px-6" aria-busy="true">
        <Skeleton className="h-24" />
        <Skeleton className="h-64" />
      </div>
    )
  }
  if (feed.state === "error") {
    return (
      <div className="px-4 lg:px-6">
        <LoadError error={feed.error} onRetry={() => void refresh()} />
      </div>
    )
  }
  const { servers } = feed.view
  const sources: Record<string, KeySource> = Object.fromEntries(
    servers.flatMap((s) => s.secrets.map((secret) => [secret.name, secret.source])),
  )

  return (
    <div className="flex flex-1 flex-col gap-4 px-4 lg:px-6">
      <Card>
        <CardHeader>
          <CardTitle>{t("mcp.title")}</CardTitle>
          <CardDescription>{t("mcp.hint")}</CardDescription>
          <CardAction>
            <Button size="sm" onClick={() => setEditing({ draft: newDraft(), original: null })}>
              <PlusIcon />
              <span className="hidden sm:inline">{t("mcp.add")}</span>
            </Button>
          </CardAction>
        </CardHeader>
      </Card>
      <Alert>
        <AlertDescription>{t("mcp.heavy")}</AlertDescription>
      </Alert>
      {servers.length === 0 ? (
        <Empty className="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <PlugIcon />
            </EmptyMedia>
            <EmptyTitle>{t("mcp.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("mcp.emptyText")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        servers.map((server) => (
          <ServerCard
            key={server.config.name}
            server={server}
            onEdit={() => setEditing({ draft: toDraft(server.config), original: server.config.name })}
            onChanged={(view) => (view ? apply(view) : void refresh())}
          />
        ))
      )}
      <ServerSheet
        editing={editing}
        takenNames={servers.map((s) => s.config.name)}
        secretSources={sources}
        onSaved={(view) => {
          apply(view)
          setEditing(null)
        }}
        onClose={() => setEditing(null)}
      />
    </div>
  )
}
