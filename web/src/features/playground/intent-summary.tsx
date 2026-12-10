import type { TFunction } from "i18next"
import { useTranslation } from "react-i18next"
import type { FastIntent, VoiceChange, VolumeChange } from "@/shared/api/schema"

/** Human-readable description of a fast intent. */
export function IntentSummary({ intent }: { intent: FastIntent }) {
  const { t } = useTranslation()
  if (typeof intent === "string") return <span className="font-medium">{t(`intent.${intent}`)}</span>
  if ("Play" in intent) {
    const { text, source } = intent.Play
    return (
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
        <dt className="col-span-2 font-medium">{t("intent.play")}</dt>
        <dt className="text-muted-foreground">{t("intent.query")}</dt>
        <dd className="font-medium">{text || t("intent.emptyQuery")}</dd>
        <dt className="text-muted-foreground">{t("intent.source")}</dt>
        <dd className="font-medium">{source ?? t("intent.anySource")}</dd>
      </dl>
    )
  }
  if ("Voice" in intent) {
    return (
      <span className="font-medium">
        {t("intent.voice")}: {describeVoice(intent.Voice, t)}
      </span>
    )
  }
  return (
    <span className="font-medium">
      {t("intent.volume")}: {describeVolume(intent.Volume, t)}
    </span>
  )
}

function describeVoice(change: VoiceChange, t: TFunction): string {
  if (typeof change === "string") return t(`intent.voiceChange.${change}`)
  if (typeof change.Use === "string") return t(`intent.voiceChange.${change.Use}`)
  return change.Use.Named
}

function describeVolume(change: VolumeChange, t: TFunction): string {
  if (change === "Mute" || change === "Unmute") return t(`intent.${change}`)
  if ("Step" in change) {
    const delta = change.Step > 0 ? `+${change.Step}` : String(change.Step)
    return t("intent.step", { delta })
  }
  return t("intent.set", { level: change.Set })
}
