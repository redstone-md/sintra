import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { BotMessageSquareIcon, LayoutDashboardIcon, SettingsIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { useClient } from "@/features/auth/session-context"
import { BrowserStat, SoundpadStat, SpeechStat } from "@/features/overview/stat-tiles"
import { GatewayTile } from "@/features/overview/gateway-tile"
import { LIVE_TILES } from "@/features/overview/live-tiles"
import { McpCard } from "@/features/overview/mcp-card"
import { overviewStats } from "@/features/overview/overview-stats"
import { ProviderTable } from "@/features/overview/provider-table"
import { QuickActions } from "@/features/overview/quick-actions"
import { UpcomingCard } from "@/features/overview/upcoming-card"
import { VoiceCard } from "@/features/overview/voice-card"
import { WatchesCard } from "@/features/overview/watches-card"
import type { GatewayClient } from "@/shared/api/client"
import { formatUptime } from "@/shared/lib/format"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import { StatusDot } from "@/shared/ui/status-dot"

// Everything but the status and the configuration only adds detail: when one fails the page still shows.
const optional = <T,>(request: Promise<T>) => request.catch(() => null)

function loadOverview(client: GatewayClient) {
  return Promise.all([
    client.status(),
    client.config(),
    optional(client.voices()),
    optional(client.schedule()),
    optional(client.watches()),
    optional(client.recognition()),
    optional(client.sounds()),
    optional(client.browser.view()),
  ])
}

type OverviewData = Awaited<ReturnType<typeof loadOverview>>

export function OverviewPage() {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const load = useCallback(() => loadOverview(client), [client])
  const [resource, reload] = useResource(load)
  const data = resource.state === "ready" ? resource.data : null
  const [status, config, voices, schedule] = data ?? []

  return (
    <Page width="wide">
      <PageHeader
        icon={LayoutDashboardIcon}
        title={t("nav.overview")}
        description={t("pages.overview")}
        status={
          status && (
            <>
              <StatusDot tone="live" />
              {t("dash.overview.statusLine", {
                version: status.version,
                uptime: formatUptime(status.uptime_secs, i18n.language),
              })}
            </>
          )
        }
        actions={
          <>
            <Button variant="outline" size="sm" asChild>
              <a href="#/settings">
                <SettingsIcon />
                {t("nav.settings")}
              </a>
            </Button>
            <Button size="sm" asChild>
              <a href="#/chat">
                <BotMessageSquareIcon />
                {t("dash.overview.actions.chat")}
              </a>
            </Button>
          </>
        }
        stats={status && config ? overviewStats({ status, config, schedule: schedule ?? null, voices: voices ?? null }, t) : undefined}
      />
      {resource.state === "loading" && <PageSkeleton tiles={5} blocks={["h-80", "h-56"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {data && <OverviewBody data={data} />}
    </Page>
  )
}

/**
 * A command-centre bento: the gateway hero with live sparklines beside it,
 * then what is coming up and the LLM chain, then the smaller resources.
 */
function OverviewBody({ data }: { data: OverviewData }) {
  const [status, config, voices, schedule, watches, recognition, sounds, browser] = data
  return (
    <BentoGrid>
      <BentoTile size="wide">
        <GatewayTile status={status} />
      </BentoTile>
      {LIVE_TILES.map((tile) => (
        <BentoTile key={tile.id} size={tile.size}>
          {tile.render()}
        </BentoTile>
      ))}
      {schedule && (
        <BentoTile size="wide">
          <UpcomingCard schedule={schedule} />
        </BentoTile>
      )}
      <BentoTile size="wide">
        <ProviderTable providers={config.llm.providers} />
      </BentoTile>
      <BentoTile>
        <McpCard servers={status.mcp} />
      </BentoTile>
      <BentoTile>
        <QuickActions />
      </BentoTile>
      <BentoTile>
        <SpeechStat voices={voices} recognition={recognition} />
      </BentoTile>
      <BentoTile>
        <SoundpadStat sounds={sounds} />
      </BentoTile>
      <BentoTile>
        <BrowserStat browser={browser} />
      </BentoTile>
      {watches && (
        <BentoTile>
          <WatchesCard watches={watches} />
        </BentoTile>
      )}
      <BentoTile size="wide">
        <VoiceCard config={config} />
      </BentoTile>
    </BentoGrid>
  )
}
