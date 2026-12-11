import { useState } from "react"
import { useTranslation } from "react-i18next"
import { PencilIcon, PlugZapIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { Spinner } from "@/components/ui/spinner"
import { Switch } from "@/components/ui/switch"
import { useClient } from "@/features/auth/session-context"
import { McpStateBadge } from "@/features/mcp/mcp-state-badge"
import { ProbeResult } from "@/features/mcp/probe-result"
import type { McpServer, McpView, Probe } from "@/shared/api/extensions-schema"
import { notifySuccess } from "@/shared/lib/notify"
import { ConfirmAction } from "@/shared/ui/confirm-action"

type ServerCardProps = {
  server: McpServer
  onEdit: () => void
  onChanged: (view: McpView | null) => void
}

/** One server: state, last error, actions and its tools with switches. */
export function ServerCard({ server, onEdit, onChanged }: ServerCardProps) {
  const { t } = useTranslation()
  const client = useClient()
  const { config, status } = server
  const [busy, setBusy] = useState(false)
  const [probe, setProbe] = useState<Probe | string | null>(null)
  const target = config.url ?? [config.command, ...(config.args ?? [])].join(" ")

  const act = async (action: () => Promise<void>) => {
    setBusy(true)
    try {
      await action()
    } catch (e) {
      setProbe(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }
  const toggleTool = (original: string, enabled: boolean) =>
    act(async () => {
      const tools = { ...config.tools, [original]: { ...config.tools?.[original], enabled } }
      onChanged(await client.saveMcpServer(config.name, { ...config, tools }))
    })

  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex flex-wrap items-center gap-2">
          <span className="font-mono">{config.name}</span>
          <McpStateBadge state={status.state} />
          {status.hidden && <Badge variant="outline">{t(status.deferred ? "mcp.deferred" : "mcp.hidden")}</Badge>}
        </CardTitle>
        <CardDescription className="font-mono text-xs break-all">{target}</CardDescription>
        <CardAction className="flex gap-1">
          <IconButton
            label={t("mcp.test")}
            disabled={busy}
            onClick={() => void act(async () => setProbe(await client.testMcpServer(config)))}
          >
            {busy ? <Spinner /> : <PlugZapIcon />}
          </IconButton>
          <IconButton label={t("mcp.edit")} onClick={onEdit}>
            <PencilIcon />
          </IconButton>
          <ConfirmAction
            destructive
            title={t("mcp.removeTitle", { name: config.name })}
            description={t("mcp.removeText")}
            confirmLabel={t("mcp.remove")}
            onConfirm={() =>
              act(async () => {
                await client.removeMcpServer(config.name)
                notifySuccess(t("toast.serverRemoved", { name: config.name }))
                onChanged(null)
              })
            }
          >
            <IconButton label={t("mcp.remove")} disabled={busy}>
              <Trash2Icon />
            </IconButton>
          </ConfirmAction>
        </CardAction>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        {status.last_error && (
          <p className="text-xs break-words text-destructive">
            {t("mcp.lastError", { error: status.last_error })}
            {status.retry_in_secs !== null && ` · ${t("mcp.retryIn", { seconds: status.retry_in_secs })}`}
          </p>
        )}
        <ProbeResult probe={probe} />
        <p className="text-sm font-medium">{t("mcp.tools", { count: server.tools.length })}</p>
        {server.tools.length === 0 ? (
          <p className="rounded-lg border border-dashed p-4 text-center text-sm text-muted-foreground">
            {t("mcp.noTools")}
          </p>
        ) : (
          <ItemGroup className="gap-1">
            {server.tools.map((tool) => (
              <Item key={tool.name} size="sm" variant="outline">
                <ItemContent className="min-w-0">
                  <ItemTitle className="font-mono text-xs">{tool.name}</ItemTitle>
                  <ItemDescription className="line-clamp-2">{tool.description}</ItemDescription>
                </ItemContent>
                <ItemActions>
                  <Badge variant="secondary">{t(`mcp.sheet.risks.${tool.risk}`)}</Badge>
                  <Switch
                    aria-label={t("mcp.toolToggle", { name: tool.name })}
                    checked={tool.enabled}
                    disabled={busy}
                    onCheckedChange={(on) => void toggleTool(tool.original, on)}
                  />
                </ItemActions>
              </Item>
            ))}
          </ItemGroup>
        )}
      </CardContent>
    </Card>
  )
}

function IconButton({ label, children, ...props }: React.ComponentProps<typeof Button> & { label: string }) {
  return (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} {...props}>
      {children}
    </Button>
  )
}
