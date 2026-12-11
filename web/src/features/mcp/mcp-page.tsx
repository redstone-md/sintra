import { useState } from "react"
import { useTranslation } from "react-i18next"
import { InfoIcon, PlugIcon, PlusIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { ServerCard } from "@/features/mcp/server-card"
import { newDraft, toDraft, type ServerDraft } from "@/features/mcp/server-draft"
import { ServerSheet } from "@/features/mcp/server-sheet"
import { useMcp } from "@/features/mcp/use-mcp"
import type { KeySource } from "@/shared/api/schema"
import { notifySuccess } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { MasonryGrid } from "@/shared/ui/masonry-grid"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** MCP servers: live status, tools with switches, add, edit, test and remove. */
export function McpPage() {
  const { t } = useTranslation()
  const { feed, refresh, apply } = useMcp()
  const [editing, setEditing] = useState<{ draft: ServerDraft; original: string | null } | null>(null)

  const servers = feed.state === "ready" ? feed.view.servers : []
  const sources: Record<string, KeySource> = Object.fromEntries(
    servers.flatMap((s) => s.secrets.map((secret) => [secret.name, secret.source])),
  )

  return (
    <Page>
      <PageHeader
        icon={PlugIcon}
        title={t("mcp.title")}
        description={t("mcp.hint")}
        stats={
          feed.state === "ready"
            ? [
                { label: t("dash.mcp.servers"), value: servers.length },
                {
                  label: t("dash.mcp.connected"),
                  value: servers.filter((s) => s.status.state === "connected").length,
                  tone: servers.every((s) => s.status.state === "connected") ? "live" : "warning",
                },
                { label: t("dash.mcp.tools"), value: servers.reduce((sum, s) => sum + s.tools.filter((tool) => tool.enabled).length, 0) },
                {
                  label: t("dash.mcp.errors"),
                  value: servers.filter((s) => s.status.last_error).length,
                  tone: servers.some((s) => s.status.last_error) ? "danger" : "success",
                },
              ]
            : undefined
        }
        actions={
          <Button size="sm" onClick={() => setEditing({ draft: newDraft(), original: null })}>
            <PlusIcon />
            {t("mcp.add")}
          </Button>
        }
      />
      {feed.state === "loading" && <PageSkeleton blocks={["h-48", "h-48"]} />}
      {feed.state === "error" && <LoadError error={feed.error} onRetry={() => void refresh()} />}
      {feed.state === "ready" && servers.length === 0 && (
        <EmptyState
          framed
          icon={PlugIcon}
          title={t("mcp.emptyTitle")}
          description={t("mcp.emptyText")}
          action={
            <Button variant="outline" size="sm" onClick={() => setEditing({ draft: newDraft(), original: null })}>
              <PlusIcon />
              {t("mcp.add")}
            </Button>
          }
        />
      )}
      {/* Server cards differ in height with their tool lists, so they pack as masonry. */}
      <MasonryGrid columns={2}>
        {servers.map((server) => (
          <ServerCard
            key={server.config.name}
            server={server}
            onEdit={() => setEditing({ draft: toDraft(server.config), original: server.config.name })}
            onChanged={(view) => (view ? apply(view) : void refresh())}
          />
        ))}
      </MasonryGrid>
      <Alert className="border-dashed bg-transparent">
        <InfoIcon />
        <AlertDescription>{t("mcp.heavy")}</AlertDescription>
      </Alert>
      <ServerSheet
        editing={editing}
        takenNames={servers.map((s) => s.config.name)}
        secretSources={sources}
        onSaved={(view) => {
          apply(view)
          notifySuccess(t("toast.serverSaved", { name: editing?.draft.name.trim() ?? "" }))
          setEditing(null)
        }}
        onClose={() => setEditing(null)}
      />
    </Page>
  )
}
