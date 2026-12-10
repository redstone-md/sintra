import { useTranslation } from "react-i18next"
import { ArrowRightIcon, PlugIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { MCP_TONES } from "@/features/mcp/mcp-tones"
import type { McpState } from "@/shared/api/extensions-schema"
import type { Status } from "@/shared/api/schema"
import { EmptyState } from "@/shared/ui/empty-state"
import { StatusDot } from "@/shared/ui/status-dot"

/** MCP servers as the status endpoint reports them. */
export function McpCard({ servers }: { servers: Status["mcp"] }) {
  const { t } = useTranslation()
  const connected = servers.filter((s) => s.state === "connected").length
  const tools = servers.reduce((sum, s) => sum + s.tools, 0)
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("overviewCards.mcp")}</CardTitle>
        <CardDescription>
          {servers.length
            ? `${t("overviewCards.mcpConnected", { connected, total: servers.length })} · ${t("overviewCards.mcpTools", { count: tools })}`
            : t("overviewCards.mcpNone")}
        </CardDescription>
        <CardAction>
          <Button variant="ghost" size="icon-sm" asChild>
            <a href="#/mcp" aria-label={t("nav.mcp")}>
              <ArrowRightIcon />
            </a>
          </Button>
        </CardAction>
      </CardHeader>
      {servers.length === 0 ? (
        <CardContent>
          <EmptyState icon={PlugIcon} title={t("mcp.emptyTitle")} className="p-4 md:p-4" />
        </CardContent>
      ) : (
        <CardContent className="flex flex-col gap-2">
          {servers.map((server) => (
            <div key={server.name} className="flex items-center gap-2 text-sm">
              <StatusDot tone={MCP_TONES[server.state as McpState] ?? "muted"} />
              <span className="min-w-0 flex-1 truncate font-mono">{server.name}</span>
              <span className="text-muted-foreground">
                {t(`mcp.state.${server.state}`, { defaultValue: server.state })}
              </span>
            </div>
          ))}
        </CardContent>
      )}
    </Card>
  )
}
