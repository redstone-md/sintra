import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { BotMessageSquareIcon, SettingsIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { useClient } from "@/features/auth/session-context"
import { ChannelsCard } from "@/features/overview/channels-card"
import { McpCard } from "@/features/overview/mcp-card"
import { OverviewCards } from "@/features/overview/overview-cards"
import { ProviderTable } from "@/features/overview/provider-table"
import { UpcomingCard } from "@/features/overview/upcoming-card"
import { VoiceCard } from "@/features/overview/voice-card"
import type { Schedule } from "@/shared/api/schedule-schema"
import type { ConfigView, Status } from "@/shared/api/schema"
import type { Voices } from "@/shared/api/voices-schema"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

// Voices and the schedule only add detail: when either fails the page still shows.
const optional = <T,>(request: Promise<T>) => request.catch(() => null)

export function OverviewPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(
    () => Promise.all([client.status(), client.config(), optional(client.voices()), optional(client.schedule())]),
    [client],
  )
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
      {resource.state === "loading" && <PageSkeleton tiles={4} blocks={["h-72"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <OverviewBody data={resource.data} />}
    </Page>
  )
}

type OverviewData = [Status, ConfigView, Voices | null, Schedule | null]

function OverviewBody({ data: [status, config, voices, schedule] }: { data: OverviewData }) {
  return (
    <>
      <OverviewCards status={status} config={config} voices={voices} />
      <div className="grid gap-4 xl:grid-cols-3">
        <div className="flex min-w-0 flex-col gap-4 xl:col-span-2">
          <ProviderTable providers={config.llm.providers} />
          <UpcomingCard schedule={schedule} />
        </div>
        <div className="flex min-w-0 flex-col gap-4">
          <ChannelsCard initial={status.channels} />
          <McpCard servers={status.mcp} />
          <VoiceCard config={config} />
        </div>
      </div>
    </>
  )
}
