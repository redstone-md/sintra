import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { MCP_TONES } from "@/features/mcp/mcp-tones"
import type { McpState } from "@/shared/api/extensions-schema"
import { StatusDot } from "@/shared/ui/status-dot"

/** Connection state of one MCP server. */
export function McpStateBadge({ state }: { state: McpState }) {
  const { t } = useTranslation()
  return (
    <Badge variant="outline" data-state={state} className="gap-1.5">
      <StatusDot tone={MCP_TONES[state]} />
      {t(`mcp.state.${state}`)}
    </Badge>
  )
}
