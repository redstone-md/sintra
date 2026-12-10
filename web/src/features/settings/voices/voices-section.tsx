import { useState } from "react"
import { useTranslation } from "react-i18next"
import { CircleAlertIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"
import { Slider } from "@/components/ui/slider"
import { Spinner } from "@/components/ui/spinner"
import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { VoiceRow } from "@/features/settings/voices/voice-row"
import { useVoices } from "@/features/settings/voices/use-voices"
import { MAX_RATE, MIN_RATE, type Voice, type VoiceSettings, type Voices } from "@/shared/api/voices-schema"

const LOCALES = ["ru", "en"] as const

function settingsOf(voices: Voices): VoiceSettings {
  const defaults: VoiceSettings["defaults"] = {}
  for (const v of voices.voices) if (v.default) defaults[v.locale] = v.name
  return { defaults, rate: voices.rate }
}

/** Speech voices: install, preview, and the default per language and speaking rate. */
export function VoicesSection() {
  const { t } = useTranslation()
  const state = useVoices()
  // Edits stay apart from the list, which polling replaces during downloads.
  const [edits, setDraft] = useState<VoiceSettings | null>(null)
  const { voices } = state

  if (!voices) {
    return state.error ? <ErrorNote message={state.error} /> : <Skeleton className="h-96" aria-busy="true" />
  }
  const saved = settingsOf(voices)
  const draft = edits ?? saved
  const dirty = JSON.stringify(draft) !== JSON.stringify(saved)
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.voices.title")}</CardTitle>
        <CardDescription>{t("settings.voices.description", { dir: voices.models_dir })}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        {state.error && <ErrorNote message={state.error} />}
        <FieldGroup>
          {LOCALES.map((locale) => (
            <DefaultVoiceField
              key={locale}
              locale={locale}
              voices={voices.voices.filter((v) => v.locale === locale && v.installed)}
              value={draft.defaults[locale]}
              onChange={(name) => setDraft({ ...draft, defaults: { ...draft.defaults, [locale]: name } })}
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
              onValueChange={([rate]) => setDraft({ ...draft, rate })}
            />
            <FieldDescription>{t("settings.voices.rateHint")}</FieldDescription>
          </Field>
          <div className="flex items-center gap-3">
            <Button disabled={!dirty || state.saving} onClick={() => void state.save(draft).then((ok) => ok && setDraft(null))}>
              {state.saving && <Spinner />}
              {t("settings.voices.save")}
            </Button>
            <FieldDescription>{t("settings.voices.saveHint")}</FieldDescription>
          </div>
        </FieldGroup>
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
      </CardContent>
    </Card>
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
        <SelectTrigger id={id} className="w-full sm:w-80">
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

function ErrorNote({ message }: { message: string }) {
  return (
    <Alert variant="destructive">
      <CircleAlertIcon />
      <AlertDescription>{message}</AlertDescription>
    </Alert>
  )
}
