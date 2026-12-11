import { useTranslation } from "react-i18next"
import { AudioLinesIcon, CircleAlertIcon, LibraryIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Slider } from "@/components/ui/slider"
import { Spinner } from "@/components/ui/spinner"
import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { VoiceRow } from "@/features/settings/voices/voice-row"
import type { VoiceDraft } from "@/features/settings/voices/use-voice-draft"
import { MAX_RATE, MIN_RATE, type Voice } from "@/shared/api/voices-schema"
import { SettingsCard } from "@/shared/ui/settings-card"

const LOCALES = ["ru", "en"] as const

/** The default voice per language and the speaking rate, saved with their own button. */
export function VoiceDefaultsCard({ state }: { state: VoiceDraft }) {
  const { t } = useTranslation()
  const { voices, draft } = state
  if (!voices || !draft) return null
  return (
    <SettingsCard
      icon={AudioLinesIcon}
      title={t("settings.voices.title")}
      description={t("layout.cards.voiceDefaults.description")}
    >
      <FieldGroup>
        {state.error && <ErrorNote message={state.error} />}
        {LOCALES.map((locale) => (
          <DefaultVoiceField
            key={locale}
            locale={locale}
            voices={voices.voices.filter((v) => v.locale === locale && v.installed)}
            value={draft.defaults[locale]}
            onChange={(name) => state.setDraft({ ...draft, defaults: { ...draft.defaults, [locale]: name } })}
          />
        ))}
        <Field>
          <div className="flex items-center justify-between">
            <FieldLabel htmlFor="voice-rate">{t("settings.voices.rate")}</FieldLabel>
            <span className="font-mono text-sm tabular-nums">{draft.rate} %</span>
          </div>
          <Slider
            id="voice-rate"
            min={MIN_RATE}
            max={MAX_RATE}
            step={5}
            value={[draft.rate]}
            onValueChange={([rate]) => state.setDraft({ ...draft, rate })}
          />
          <FieldDescription>{t("settings.voices.rateHint")}</FieldDescription>
        </Field>
        <div className="flex flex-wrap items-center gap-3">
          <Button disabled={!state.dirty || state.saving} onClick={state.saveDraft}>
            {state.saving && <Spinner />}
            {t("settings.voices.save")}
          </Button>
          <FieldDescription>{t("settings.voices.saveHint")}</FieldDescription>
        </div>
      </FieldGroup>
    </SettingsCard>
  )
}

/** Every catalog voice: install, preview at the chosen rate, licence. */
export function VoiceLibraryCard({ state }: { state: VoiceDraft }) {
  const { t } = useTranslation()
  const { voices, draft } = state
  if (!voices || !draft) return null
  return (
    <SettingsCard
      icon={LibraryIcon}
      title={t("layout.cards.voiceLibrary.title")}
      description={t("settings.voices.description", { dir: voices.models_dir })}
    >
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>{t("settings.voices.columns.voice")}</TableHead>
            <TableHead>{t("settings.voices.columns.language")}</TableHead>
            <TableHead className="hidden md:table-cell">{t("settings.voices.columns.licence")}</TableHead>
            <TableHead className="sr-only">{t("settings.voices.columns.action")}</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {voices.voices.map((voice) => (
            <VoiceRow
              key={voice.name}
              voice={voice}
              previewing={state.previewing === voice.name}
              onDownload={() => void state.download(voice.name)}
              onPreview={() => void state.preview(voice.name, draft.rate)}
            />
          ))}
        </TableBody>
      </Table>
    </SettingsCard>
  )
}

type DefaultVoiceFieldProps = {
  locale: (typeof LOCALES)[number]
  voices: Voice[]
  value: string | undefined
  onChange: (name: string) => void
}

function DefaultVoiceField({ locale, voices, value, onChange }: DefaultVoiceFieldProps) {
  const { t } = useTranslation()
  const id = `default-voice-${locale}`
  return (
    <Field>
      <FieldLabel htmlFor={id}>{t(`settings.voices.defaultFor.${locale}`)}</FieldLabel>
      <Select value={value} onValueChange={onChange} disabled={voices.length === 0}>
        <SelectTrigger id={id} className="w-full">
          <SelectValue placeholder={t("settings.voices.noneInstalled")} />
        </SelectTrigger>
        <SelectContent>
          {voices.map((v) => (
            <SelectItem key={v.name} value={v.name}>
              {v.speaker} ({v.region}, {t(`settings.voices.gender.${v.gender}`)})
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  )
}

/** A failed load, download or preview. */
export function ErrorNote({ message }: { message: string }) {
  return (
    <Alert variant="destructive">
      <CircleAlertIcon />
      <AlertDescription>{message}</AlertDescription>
    </Alert>
  )
}
