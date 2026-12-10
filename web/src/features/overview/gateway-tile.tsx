import { useTranslation } from "react-i18next"
import { ServerIcon } from "lucide-react"

import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { NumberTicker } from "@/components/ui/number-ticker"
import type { Status } from "@/shared/api/schema"
import { formatUptime } from "@/shared/lib/format"
import { StatusDot } from "@/shared/ui/status-dot"

/** The hero tile: the gateway is up, which build and profile, and the live counts. */
export function GatewayTile({ status }: { status: Status }) {
  const { t, i18n } = useTranslation()
  const enabled = status.channels.filter((c) => c.enabled)
  const connected = enabled.filter((c) => c.state === "connected").length
  const mcpUp = status.mcp.filter((s) => s.state === "connected").length
  const facts = [
    { label: t("overview.profile"), value: t(`overview.profiles.${status.profile}`, { defaultValue: status.profile }) },
    { label: t("layout.overview.uptime"), value: formatUptime(status.uptime_secs, i18n.language) },
    { label: t("overviewCards.channels"), value: <Count value={connected} total={enabled.length} /> },
    { label: t("overviewCards.mcp"), value: <Count value={mcpUp} total={status.mcp.length} /> },
  ]
  return (
    <Card className="bg-linear-to-br from-card to-muted/40">
      <CardHeader>
        <CardDescription>{t("overviewCards.gateway")}</CardDescription>
        <CardTitle className="flex items-center gap-3 text-3xl font-semibold tracking-tight">
          <StatusDot tone="live" className="size-2.5" />
          {t("overview.online")}
        </CardTitle>
        <CardAction>
          <ServerIcon className="size-4 text-muted-foreground" aria-hidden />
        </CardAction>
      </CardHeader>
      <CardContent className="@container mt-auto flex flex-col gap-4">
        <p className="font-mono text-xs text-muted-foreground">
          {status.name} v{status.version}
        </p>
        <dl className="grid grid-cols-2 gap-x-4 gap-y-3 @md:grid-cols-4">
          {facts.map(({ label, value }) => (
            <div key={label} className="flex min-w-0 flex-col gap-0.5">
              <dt className="truncate text-xs text-muted-foreground">{label}</dt>
              <dd className="truncate text-sm font-medium tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      </CardContent>
    </Card>
  )
}

function Count({ value, total }: { value: number; total: number }) {
  const { i18n } = useTranslation()
  return (
    <>
      <NumberTicker value={value} locale={i18n.language} /> / {total}
    </>
  )
}
