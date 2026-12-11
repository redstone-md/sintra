import { useTranslation } from "react-i18next"
import { EarIcon, RotateCcwIcon, Volume2Icon } from "lucide-react"

import { Checkbox } from "@/components/ui/checkbox"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Slider } from "@/components/ui/slider"
import { Switch } from "@/components/ui/switch"
import { LISTEN_MODES, MAX_RESTORE_AGE_MINUTES, MAX_VOLUME, toggle, type Draft } from "@/features/settings/domain/draft"
import { NamesField } from "@/features/settings/sections/names-field"
import { SettingsCard } from "@/shared/ui/settings-card"

type Voice = Draft["voice"]
export type VoiceProps = { voice: Voice; onChange: (voice: Voice) => void }

/** When speech in a voice room counts as meant for Sintra: the modes and the names. */
export function ListeningCard({ voice, onChange }: VoiceProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={EarIcon} title={t("layout.cards.listening.title")} description={t("layout.cards.listening.description")}>
      <FieldGroup>
        <FieldSet>
          <FieldLegend variant="label">{t("settings.voice.listen")}</FieldLegend>
          <FieldDescription>{t("settings.voice.listenHint")}</FieldDescription>
          <FieldGroup className="gap-3">
            {LISTEN_MODES.map((mode) => {
              const checked = voice.listen.includes(mode)
              const last = checked && voice.listen.length === 1
              return (
                <Field key={mode} orientation="horizontal">
                  <Checkbox
                    id={`listen-${mode}`}
                    checked={checked}
                    disabled={last}
                    onCheckedChange={(on) => onChange({ ...voice, listen: toggle(voice.listen, mode, on === true) })}
                  />
                  <FieldContent>
                    <FieldLabel htmlFor={`listen-${mode}`}>{t(`overview.modes.${mode}`)}</FieldLabel>
                    <FieldDescription>{t(`settings.voice.modeHints.${mode}`)}</FieldDescription>
                  </FieldContent>
                </Field>
              )
            })}
          </FieldGroup>
        </FieldSet>
        <NamesField names={voice.names} onChange={(names) => onChange({ ...voice, names })} />
      </FieldGroup>
    </SettingsCard>
  )
}

/** The loudest a voice command may set. */
export function VolumeCard({ voice, onChange }: VoiceProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={Volume2Icon} title={t("layout.cards.volume.title")}>
      <Field>
        <div className="flex items-center justify-between">
          <FieldLabel htmlFor="volume-ceiling">{t("overview.ceiling")}</FieldLabel>
          <span className="font-mono text-sm tabular-nums">{voice.volume_ceiling} %</span>
        </div>
        <Slider
          id="volume-ceiling"
          min={0}
          max={MAX_VOLUME}
          step={5}
          value={[voice.volume_ceiling]}
          onValueChange={([value]) => onChange({ ...voice, volume_ceiling: value })}
        />
        <FieldDescription>{t("settings.voice.ceilingHint", { max: MAX_VOLUME })}</FieldDescription>
      </Field>
    </SettingsCard>
  )
}

/** Rejoining voice rooms and bringing back the queue after a restart. */
export function RestoreCard({ voice, onChange }: VoiceProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={RotateCcwIcon} title={t("layout.cards.restore.title")}>
      <FieldGroup>
        <Field orientation="horizontal">
          <FieldContent>
            <FieldLabel htmlFor="voice-restore">{t("settings.voice.restore")}</FieldLabel>
            <FieldDescription>{t("settings.voice.restoreHint")}</FieldDescription>
          </FieldContent>
          <Switch
            id="voice-restore"
            checked={voice.restore}
            onCheckedChange={(restore) => onChange({ ...voice, restore })}
          />
        </Field>
        <Field>
          <FieldLabel htmlFor="voice-restore-age">{t("settings.voice.restoreMaxAge")}</FieldLabel>
          <Input
            id="voice-restore-age"
            type="number"
            min={1}
            max={MAX_RESTORE_AGE_MINUTES}
            className="w-full sm:w-40"
            disabled={!voice.restore}
            value={voice.restore_max_age_minutes}
            onChange={(e) => {
              const minutes = Math.round(Number(e.target.value))
              if (minutes >= 1 && minutes <= MAX_RESTORE_AGE_MINUTES) {
                onChange({ ...voice, restore_max_age_minutes: minutes })
              }
            }}
          />
          <FieldDescription>{t("settings.voice.restoreMaxAgeHint", { max: MAX_RESTORE_AGE_MINUTES })}</FieldDescription>
        </Field>
      </FieldGroup>
    </SettingsCard>
  )
}
