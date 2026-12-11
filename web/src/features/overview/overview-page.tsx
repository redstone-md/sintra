import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { BotMessageSquareIcon, SettingsIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { useClient } from "@/features/auth/session-context"
import { BrowserStat, ProvidersStat, SoundpadStat, SpeechStat } from "@/features/overview/stat-tiles"
import { ChannelsCard } from "@/features/overview/channels-card"
import { GatewayTile } from "@/features/overview/gateway-tile"
import { LIVE_TILES } from "@/features/overview/live-tiles"
import { McpCard } from "@/features/overview/mcp-card"
import { ProviderTable } from "@/features/overview/provider-table"
import { UpcomingCard } from "@/features/overview/upcoming-card"
import { VoiceCard } from "@/features/overview/voice-card"
import { WatchesCard } from "@/features/overview/watches-card"
import type { GatewayClient } from "@/shared/api/client"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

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

export function OverviewPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => loadOverview(client), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader
        title={t("nav.overview")}
        description={t("pages.overview")}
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
                {t("nav.chat")}
              </a>
            </Button>
          </>
        }
      />
      {resource.state === "loading" && <PageSkeleton tiles={4} blocks={["h-72", "h-48"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <OverviewBody data={resource.data} />}
    </Page>
  )
}

type OverviewData = Awaited<ReturnType<typeof loadOverview>>

/**
 * A bento of status tiles: the gateway as the hero, the LLM chain as the big
 * tile, small counters around them, then what is coming up.
 */
function OverviewBody({ data }: { data: OverviewData }) {
  const [status, config, voices, schedule, watches, recognition, sounds, browser] = data
  return (
    <BentoGrid>
      <BentoTile size="wide">
        <GatewayTile status={status} />
      </BentoTile>
      <BentoTile>
        <ProvidersStat config={config} />
      </BentoTile>
      <BentoTile>
        <SpeechStat voices={voices} recognition={recognition} />
      </BentoTile>
      <BentoTile size="lg">
        <ProviderTable providers={config.llm.providers} />
      </BentoTile>
      <BentoTile>
        <ChannelsCard initial={status.channels} />
      </BentoTile>
      <BentoTile>
        <McpCard servers={status.mcp} />
      </BentoTile>
      <BentoTile>
        <SoundpadStat sounds={sounds} />
      </BentoTile>
      <BentoTile>
        <BrowserStat browser={browser} />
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
      <BentoTile>
        <VoiceCard config={config} />
      </BentoTile>
      {watches && (
        <BentoTile>
          <WatchesCard watches={watches} />
        </BentoTile>
      )}
    </BentoGrid>
  )
}
