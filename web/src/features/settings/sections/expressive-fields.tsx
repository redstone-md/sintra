import { useTranslation } from "react-i18next"

import { Field, FieldContent, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import type { Draft } from "@/features/settings/domain/draft"

type Voice = Draft["voice"]

/** Whether the agent marks up mood, volume and sounds in spoken replies. */
export function ExpressiveFields({ voice, onChange }: { voice: Voice; onChange: (voice: Voice) => void }) {
  const { t } = useTranslation()
  return (
    <>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel htmlFor="voice-expressive">{t("settings.voice.expressive")}</FieldLabel>
          <FieldDescription>{t("settings.voice.expressiveHint")}</FieldDescription>
        </FieldContent>
        <Switch
          id="voice-expressive"
          checked={voice.expressive}
          onCheckedChange={(expressive) => onChange({ ...voice, expressive })}
        />
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel htmlFor="voice-expressive-sounds">{t("settings.voice.expressiveSounds")}</FieldLabel>
          <FieldDescription>{t("settings.voice.expressiveSoundsHint")}</FieldDescription>
        </FieldContent>
        <Switch
          id="voice-expressive-sounds"
          checked={voice.expressive_sounds}
          disabled={!voice.expressive}
          onCheckedChange={(expressive_sounds) => onChange({ ...voice, expressive_sounds })}
        />
      </Field>
    </>
  )
}
