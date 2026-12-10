import type { McpState } from "@/shared/api/extensions-schema"
import type { Tone } from "@/shared/ui/status-dot"

export const MCP_TONES = {
  disabled: "muted",
  idle: "muted",
  connecting: "pending",
  connected: "success",
  error: "danger",
} as const satisfies Record<McpState, Tone>
