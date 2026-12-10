import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Spinner } from "@/components/ui/spinner"
import type { McpState } from "@/shared/api/extensions-schema"

const VARIANTS = {
  disabled: "outline",
  idle: "secondary",
  connecting: "secondary",
  connected: "default",
  error: "destructive",
} as const satisfies Record<McpState, string>

/** Connection state of one MCP server. */
export function McpStateBadge({ state }: { state: McpState }) {
  const { t } = useTranslation()
  return (
    <Badge variant={VARIANTS[state]} data-state={state}>
      {state === "connecting" && <Spinner aria-hidden role={undefined} aria-label={undefined} />}
      {t(`mcp.state.${state}`)}
    </Badge>
  )
}
