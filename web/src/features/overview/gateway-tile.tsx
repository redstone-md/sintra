import { useTranslation } from "react-i18next"
import { ArrowRightIcon, ServerIcon } from "lucide-react"
import { useReducedMotion } from "motion/react"

import { BorderBeam } from "@/components/ui/border-beam"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { NumberTicker } from "@/components/ui/number-ticker"
import { ChannelList } from "@/features/channels/channel-list"
import type { Status } from "@/shared/api/schema"
import { formatUptime } from "@/shared/lib/format"
import { StatusDot } from "@/shared/ui/status-dot"

/**
 * The hero tile: the gateway is up, which build and profile, the live counts
 * and every chat channel. A slow beam runs round its border while it is
 * online; it is left out when the system asks for less motion.
 */
export function GatewayTile({ status }: { status: Status }) {
  const { t, i18n } = useTranslation()
  const reduced = useReducedMotion()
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
    <Card className="relative overflow-hidden bg-linear-to-br from-card via-card to-primary/5">
      <CardHeader>
        <CardDescription className="flex items-center gap-2">
          <ServerIcon className="size-4" aria-hidden />
          {t("overviewCards.gateway")}
        </CardDescription>
        <CardTitle className="flex items-center gap-3 text-4xl font-semibold tracking-tight">
          <StatusDot tone="live" className="size-3" />
          {t("overview.online")}
        </CardTitle>
        <CardAction>
          <span className="rounded-md border bg-background/60 px-2 py-1 font-mono text-xs text-muted-foreground">
            {status.name} v{status.version}
          </span>
        </CardAction>
      </CardHeader>
      <CardContent className="@container">
        <dl className="grid grid-cols-2 gap-px overflow-hidden rounded-lg border bg-border @md:grid-cols-4">
          {facts.map(({ label, value }) => (
            <div key={label} className="flex min-w-0 flex-col gap-0.5 bg-card p-3">
              <dt className="truncate text-xs text-muted-foreground">{label}</dt>
              <dd className="truncate text-base font-semibold tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      </CardContent>
      <CardFooter className="flex-col items-stretch gap-2 border-t-0 bg-transparent">
        <div className="flex items-center justify-between">
          <span className="text-sm font-medium">{t("overviewCards.channels")}</span>
          <Button variant="ghost" size="sm" asChild>
            <a href="#/channels">
              {t("dash.overview.allChannels")}
              <ArrowRightIcon />
            </a>
          </Button>
        </div>
        <ChannelList channels={status.channels} />
      </CardFooter>
      {!reduced && <BorderBeam duration={9} size={120} colorFrom="var(--primary)" colorTo="var(--chart-3)" />}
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
