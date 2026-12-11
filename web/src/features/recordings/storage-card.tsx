import { useTranslation } from "react-i18next"
import { HardDriveIcon } from "lucide-react"

import { AnimatedCircularProgressBar } from "@/components/ui/animated-circular-progress-bar"
import { size } from "@/features/recordings/format"
import type { Recordings } from "@/shared/api/recordings-schema"
import { SettingsCard } from "@/shared/ui/settings-card"

/** Storage used against the cap as a gauge, with the time and age limits beside it. */
export function StorageCard({ recordings }: { recordings: Recordings }) {
  const { t, i18n } = useTranslation()
  const cap = recordings.max_total_mb * 1024 * 1024
  const used = Math.min(100, Math.round((recordings.used_bytes / cap) * 100))
  const keep =
    recordings.keep_days === 0 ? t("recordings.keepForever") : t("recordings.keepDays", { count: recordings.keep_days })
  return (
    <SettingsCard icon={HardDriveIcon} title={t("recordings.storage")}>
      <div className="flex items-center gap-5">
        <div role="img" aria-label={t("dash.recordings.usedPercent", { percent: used })} className="shrink-0">
          <AnimatedCircularProgressBar
            value={used}
            gaugePrimaryColor={used > 85 ? "var(--destructive)" : "var(--primary)"}
            gaugeSecondaryColor="var(--muted)"
            className="size-24 text-lg"
          />
        </div>
        <dl className="grid min-w-0 grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
          <dt className="text-muted-foreground">{t("dash.recordings.used")}</dt>
          <dd className="text-right font-medium tabular-nums">
            {size(recordings.used_bytes, i18n.language)} / {size(cap, i18n.language)}
          </dd>
          <dt className="text-muted-foreground">{t("dash.recordings.longest")}</dt>
          <dd className="text-right font-medium tabular-nums">{t("dash.recordings.minutes", { count: recordings.max_minutes })}</dd>
          <dt className="text-muted-foreground">{t("dash.recordings.keep")}</dt>
          <dd className="text-right font-medium">{keep}</dd>
        </dl>
      </div>
      <p className="mt-3 font-mono text-xs break-all text-muted-foreground">{t("recordings.dir", { dir: recordings.dir })}</p>
    </SettingsCard>
  )
}
