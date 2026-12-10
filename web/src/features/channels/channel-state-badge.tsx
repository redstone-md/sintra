import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import type { ChannelState } from "@/shared/api/schema"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const TONES = {
  disabled: "muted",
  missing_token: "warning",
  starting: "pending",
  connected: "success",
  error: "danger",
} as const satisfies Record<ChannelState, Tone>

/** The supervisor's state of one channel. */
export function ChannelStateBadge({ state }: { state: ChannelState | null }) {
  const { t } = useTranslation()
  return (
    <Badge variant="outline" data-state={state ?? undefined} className="gap-1.5">
      <StatusDot tone={state ? TONES[state] : "muted"} />
      {/* The badge text already names the state, in the UI language. */}
      {t(`channels.state.${state ?? "unknown"}`)}
    </Badge>
  )
}
