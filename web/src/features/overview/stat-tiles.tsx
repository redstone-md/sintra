import { useTranslation } from "react-i18next"
import { AudioLinesIcon, GlobeIcon, KeyRoundIcon, Volume2Icon } from "lucide-react"

import { StatCard } from "@/components/section-cards"
import type { BrowserState } from "@/shared/api/browser-schema"
import type { Recognition } from "@/shared/api/recognition-schema"
import type { ConfigView } from "@/shared/api/schema"
import type { Sounds } from "@/shared/api/sounds-schema"
import type { Voices } from "@/shared/api/voices-schema"
import { StatusDot } from "@/shared/ui/status-dot"

/** LLM providers in the chain and how many can answer. */
export function ProvidersStat({ config }: { config: ConfigView }) {
  const { t } = useTranslation()
  const providers = config.llm.providers
  const ready = providers.filter((p) => p.key_source !== null || !p.api_key_env).length
  return (
    <StatCard
      label={t("overview.providers")}
      icon={KeyRoundIcon}
      value={providers.length}
      footer={
        <>
          <StatusDot tone={ready === providers.length ? "success" : "warning"} />
          {t("overview.providersReady", { ready, total: providers.length })}
        </>
      }
      hint={providers[0] && t("overviewCards.first", { name: providers[0].name })}
      href="#/settings/models"
    />
  )
}

/** Installed voices, the speaking rate and who writes final transcripts. */
export function SpeechStat({ voices, recognition }: { voices: Voices | null; recognition: Recognition | null }) {
  const { t } = useTranslation()
  const installed = voices?.voices.filter((v) => v.installed).length ?? 0
  const parts = [
    voices && t("overviewCards.rate", { rate: voices.rate }),
    recognition && t(`settings.recognition.kinds.${recognition.final_recognizer}`),
  ].filter(Boolean)
  return (
    <StatCard
      label={t("overviewCards.speech")}
      icon={AudioLinesIcon}
      value={voices ? installed : "—"}
      footer={
        voices ? (
          <>
            <StatusDot tone={installed ? "success" : "warning"} />
            {t("overviewCards.voicesInstalled", { count: installed })}
          </>
        ) : (
          t("overviewCards.voicesUnknown")
        )
      }
      hint={parts.join(" · ") || undefined}
      href="#/settings/speech"
    />
  )
}

/** Stored sounds and whether Freesound search is available. */
export function SoundpadStat({ sounds }: { sounds: Sounds | null }) {
  const { t } = useTranslation()
  return (
    <StatCard
      label={t("nav.soundpad")}
      icon={Volume2Icon}
      value={sounds ? sounds.sounds.length : "—"}
      footer={
        sounds ? (
          <>
            <StatusDot tone={sounds.sounds.length ? "success" : "muted"} />
            {t("layout.overview.sounds", { count: sounds.sounds.length })}
          </>
        ) : (
          t("layout.overview.unavailable")
        )
      }
      hint={sounds && (sounds.freesound ? t("layout.overview.freesoundOn") : t("layout.overview.freesoundOff"))}
      href="#/soundpad"
    />
  )
}

/** The built-in browser: running or not, and tabs in use. */
export function BrowserStat({ browser }: { browser: BrowserState | null }) {
  const { t } = useTranslation()
  const on = browser?.enabled ?? false
  return (
    <StatCard
      label={t("nav.browser")}
      icon={GlobeIcon}
      value={browser && on ? browser.tabs.length : "—"}
      footer={
        browser ? (
          <>
            <StatusDot tone={!on ? "muted" : browser.running ? "live" : "muted"} />
            {!on ? t("layout.overview.browserOff") : browser.running ? t("browser.running") : t("browser.stopped")}
          </>
        ) : (
          t("layout.overview.unavailable")
        )
      }
      hint={browser && on ? t("browser.tabsCount", { count: browser.tabs.length, max: browser.max_tabs }) : undefined}
      href="#/browser"
    />
  )
}
