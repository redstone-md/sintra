import { useCallback } from "react"
import type { TFunction } from "i18next"
import { useTranslation } from "react-i18next"
import { MessagesSquareIcon } from "lucide-react"

import { useClient } from "@/features/auth/session-context"
import { ChannelTile } from "@/features/channels/channel-tile"
import { useChannelStatus, type ChannelStatusFeed } from "@/features/channels/use-channel-status"
import { ChannelsCategory } from "@/features/settings/categories/channels-category"
import { SaveBar } from "@/features/settings/save-bar"
import { useSettings } from "@/features/settings/use-settings"
import { CHANNELS } from "@/features/settings/domain/draft"
import type { ConfigView } from "@/shared/api/schema"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader, Section } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import type { Stat } from "@/shared/ui/stat-strip"

function channelStats(feed: ChannelStatusFeed, t: TFunction): Stat[] {
  const channels = feed.channels ?? []
  const enabled = channels.filter((c) => c.enabled)
  const connected = enabled.filter((c) => c.state === "connected").length
  const problems = enabled.filter((c) => c.state === "error" || c.state === "missing_token").length
  return [
    { label: t("dash.channels.connected"), value: connected, tone: connected ? "live" : "muted" },
    { label: t("dash.channels.enabled"), value: enabled.length, hint: t("dash.channels.ofTotal", { total: channels.length }) },
    { label: t("dash.channels.problems"), value: problems, tone: problems ? "warning" : "success" },
    { label: t("dash.channels.feed"), value: feed.stale ? t("dash.channels.stale") : t("dash.channels.live"), tone: feed.stale ? "warning" : "live" },
  ]
}

/** The chat bots as an operations screen: live state on top, their setup below. */
export function ChannelsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.config(), [client])
  const [resource, reload] = useResource(load)
  const feed = useChannelStatus()

  return (
    <Page>
      <PageHeader
        icon={MessagesSquareIcon}
        title={t("nav.channels")}
        description={t("dash.channels.description")}
        stats={channelStats(feed, t)}
      />
      <BentoGrid>
        {CHANNELS.map((id) => (
          <BentoTile key={id} size="wide">
            <ChannelTile id={id} status={feed.channels?.find((c) => c.id === id) ?? null} />
          </BentoTile>
        ))}
      </BentoGrid>
      <Section title={t("dash.channels.setup")} description={t("layout.categories.channels.description")}>
        {resource.state === "loading" && <PageSkeleton blocks={["h-72"]} />}
        {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
        {resource.state === "ready" && <ChannelSetup saved={resource.data} feed={feed} />}
      </Section>
    </Page>
  )
}

function ChannelSetup({ saved, feed }: { saved: ConfigView; feed: ChannelStatusFeed }) {
  const settings = useSettings(saved)
  return (
    <>
      <ChannelsCategory settings={settings} feed={feed} />
      <SaveBar
        dirty={settings.dirty}
        saving={settings.saving}
        error={settings.error}
        saved={settings.justSaved}
        onSave={() => void settings.save().then(feed.refresh)}
        onReset={settings.reset}
      />
    </>
  )
}
