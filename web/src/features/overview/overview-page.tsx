import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { CircleCheckIcon, CpuIcon, KeyRoundIcon, MusicIcon } from "lucide-react"

import { SectionCards, type StatCard } from "@/components/section-cards"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { ChannelsCard } from "@/features/overview/channels-card"
import { ProviderTable } from "@/features/overview/provider-table"
import { VoiceCard } from "@/features/overview/voice-card"
import type { ConfigView, Status } from "@/shared/api/schema"
import { formatUptime } from "@/shared/lib/format"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

export function OverviewPage() {
  const client = useClient()
  const load = useCallback(() => Promise.all([client.status(), client.config()]), [client])
  const [resource, reload] = useResource(load)

  if (resource.state === "loading") return <OverviewSkeleton />
  if (resource.state === "error") {
    return (
      <div className="px-4 lg:px-6">
        <LoadError error={resource.error} onRetry={reload} />
      </div>
    )
  }
  const [status, config] = resource.data
  return (
    <>
      <OverviewCards status={status} config={config} />
      <div className="grid gap-4 px-4 lg:px-6 @5xl/main:grid-cols-3">
        <ProviderTable providers={config.llm.providers} className="@5xl/main:col-span-2" />
        <div className="flex flex-col gap-4">
          <VoiceCard config={config} />
          <ChannelsCard initial={status.channels} />
        </div>
      </div>
    </>
  )
}

function OverviewCards({ status, config }: { status: Status; config: ConfigView }) {
  const { t, i18n } = useTranslation()
  const providers = config.llm.providers
  const ready = providers.filter((p) => p.key_source !== null || !p.api_key_env).length
  const cards: StatCard[] = [
    {
      label: t("overview.status"),
      value: t("overview.online"),
      badge: (
        <>
          <CircleCheckIcon className="text-primary" />v{status.version}
        </>
      ),
      footer: t("overview.uptime", { uptime: formatUptime(status.uptime_secs, i18n.language) }),
    },
    {
      label: t("overview.profile"),
      value: t(`overview.profiles.${status.profile}`, { defaultValue: status.profile }),
      badge: <CpuIcon />,
      footer: t(`overview.profileNames.${status.profile}`, { defaultValue: status.profile }),
      hint: t("overview.profileHint"),
    },
    {
      label: t("overview.providers"),
      value: providers.length,
      badge: (
        <>
          <KeyRoundIcon />
          {ready}/{providers.length}
        </>
      ),
      footer: t("overview.providersReady", { ready, total: providers.length }),
    },
    {
      label: t("overview.sources"),
      value: config.music.sources.length,
      badge: <MusicIcon />,
      footer: config.music.sources.join(", "),
      hint: t("overview.sourcesHint"),
    },
  ]
  return <SectionCards cards={cards} />
}

function OverviewSkeleton() {
  const { t } = useTranslation()
  return (
    <div className="flex flex-col gap-4 px-4 lg:px-6" aria-busy="true" aria-label={t("common.loading")}>
      <div className="grid gap-4 @xl/main:grid-cols-2 @5xl/main:grid-cols-4">
        {[0, 1, 2, 3].map((i) => (
          <Skeleton key={i} className="h-36 rounded-xl" />
        ))}
      </div>
      <Skeleton className="h-64 rounded-xl" />
    </div>
  )
}
