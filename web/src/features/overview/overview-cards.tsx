import { useTranslation } from "react-i18next"
import { AudioLinesIcon, KeyRoundIcon, MessagesSquareIcon, ServerIcon } from "lucide-react"

import { SectionCards, type StatCard } from "@/components/section-cards"
import type { ConfigView, Status } from "@/shared/api/schema"
import type { Voices } from "@/shared/api/voices-schema"
import { formatUptime } from "@/shared/lib/format"
import { StatusDot } from "@/shared/ui/status-dot"

type OverviewCardsProps = { status: Status; config: ConfigView; voices: Voices | null }

/** Four tiles: the gateway, chat channels, the LLM chain and local speech. */
export function OverviewCards({ status, config, voices }: OverviewCardsProps) {
  const { t, i18n } = useTranslation()
  const providers = config.llm.providers
  const ready = providers.filter((p) => p.key_source !== null || !p.api_key_env).length
  const enabled = status.channels.filter((c) => c.enabled)
  const connected = enabled.filter((c) => c.state === "connected").length
  const failing = enabled.some((c) => c.state === "error" || c.state === "missing_token")
  const installed = voices?.voices.filter((v) => v.installed).length ?? 0

  const cards: StatCard[] = [
    {
      label: t("overviewCards.gateway"),
      icon: ServerIcon,
      value: t("overview.online"),
      footer: (
        <>
          <StatusDot tone="success" />
          <span className="font-mono text-xs">v{status.version}</span>
          <span className="text-muted-foreground">·</span>
          {t(`overview.profiles.${status.profile}`, { defaultValue: status.profile })}
        </>
      ),
      hint: t("overview.uptime", { uptime: formatUptime(status.uptime_secs, i18n.language) }),
    },
    {
      label: t("overviewCards.channels"),
      icon: MessagesSquareIcon,
      value: `${connected}/${enabled.length}`,
      footer: enabled.length ? (
        <>
          <StatusDot tone={failing ? "warning" : connected ? "success" : "muted"} />
          {t("overviewCards.channelsConnected", { connected, total: enabled.length })}
        </>
      ) : (
        t("overviewCards.channelsNone")
      ),
      hint: enabled.map((c) => t(`channels.names.${c.id}`, { defaultValue: c.id })).join(", "),
      href: "#/settings",
    },
    {
      label: t("overview.providers"),
      icon: KeyRoundIcon,
      value: providers.length,
      footer: (
        <>
          <StatusDot tone={ready === providers.length ? "success" : "warning"} />
          {t("overview.providersReady", { ready, total: providers.length })}
        </>
      ),
      hint: providers[0] && t("overviewCards.first", { name: providers[0].name }),
      href: "#/settings",
    },
    {
      label: t("overviewCards.speech"),
      icon: AudioLinesIcon,
      value: voices ? installed : "—",
      footer: voices ? (
        <>
          <StatusDot tone={installed ? "success" : "warning"} />
          {t("overviewCards.voicesInstalled", { count: installed })}
        </>
      ) : (
        t("overviewCards.voicesUnknown")
      ),
      hint: voices ? t("overviewCards.rate", { rate: voices.rate }) : undefined,
      href: "#/settings",
    },
  ]
  return <SectionCards cards={cards} />
}
