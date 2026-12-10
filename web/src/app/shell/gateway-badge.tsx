import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import type { GatewayHealth } from "@/app/shell/use-gateway-status"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const TONE = { checking: "pending", online: "success", offline: "danger" } as const satisfies Record<
  GatewayHealth["state"],
  Tone
>

/** Whether the gateway answers, from the header's slow poll. */
export function GatewayBadge({ health }: { health: GatewayHealth }) {
  const { t } = useTranslation()
  return (
    <Badge variant="outline" className="h-7 gap-1.5 px-2.5 font-normal" role="status">
      <StatusDot tone={TONE[health.state]} />
      <span className={health.state === "online" ? "sr-only sm:not-sr-only" : undefined}>
        {t(`shell.status.${health.state}`)}
      </span>
    </Badge>
  )
}
