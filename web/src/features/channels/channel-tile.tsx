import { useTranslation } from "react-i18next"
import { HeadphonesIcon, SendIcon, type LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ChannelStateBadge } from "@/features/channels/channel-state-badge"
import type { ChannelId, ChannelStatus } from "@/shared/api/schema"

const ICONS: Record<ChannelId, LucideIcon> = { telegram: SendIcon, discord: HeadphonesIcon }

/** The live state of one bot, large: what it is doing now and, on failure, why. */
export function ChannelTile({ id, status }: { id: ChannelId; status: ChannelStatus | null }) {
  const { t } = useTranslation()
  const Icon = ICONS[id]
  const state = status?.state ?? null
  const failing = state === "error" || state === "missing_token"
  return (
    <Card className={cn("relative overflow-hidden", state === "connected" && "border-success/40")}>
      <CardHeader>
        <CardTitle className="flex items-center gap-3 text-lg">
          <span
            aria-hidden
            className={cn(
              "flex size-10 shrink-0 items-center justify-center rounded-xl border",
              state === "connected" ? "bg-success/10 text-success" : failing ? "bg-warning/10 text-warning" : "bg-muted text-muted-foreground",
            )}
          >
            <Icon className="size-5" />
          </span>
          <span className="flex min-w-0 flex-col gap-0.5">
            {t(`channels.names.${id}`)}
            <CardDescription className="font-normal">{t(`dash.channels.kinds.${id}`)}</CardDescription>
          </span>
        </CardTitle>
        <CardAction>
          <ChannelStateBadge state={state} />
        </CardAction>
      </CardHeader>
      <CardContent className="mt-auto">
        <p className={cn("text-sm", status?.detail ? "font-mono text-xs break-words text-destructive" : "text-muted-foreground")}>
          {status?.detail ?? t(`channels.hints.${state ?? "starting"}`)}
        </p>
      </CardContent>
    </Card>
  )
}
