import { useState } from "react"
import { useTranslation } from "react-i18next"
import { CloudUploadIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"
import { Spinner } from "@/components/ui/spinner"
import { KeyField } from "@/features/settings/keys/key-field"
import { useRecognition } from "@/features/settings/recognition/use-recognition"
import {
  CLOUD_LANGUAGES,
  FINAL_RECOGNIZERS,
  MAX_TIMEOUT_MS,
  MIN_TIMEOUT_MS,
  type Recognition,
  type RecognitionSettings,
} from "@/shared/api/recognition-schema"
import { docsPage } from "@/shared/lib/docs"
import { LoadError } from "@/shared/ui/load-error"

const KEYS_URL = "https://build.nvidia.com/openai/whisper-large-v3"

function settingsOf({ final_recognizer, language, timeout_ms }: Recognition): RecognitionSettings {
  return { final_recognizer, language, timeout_ms }
}

/** Who gives the final transcript of each utterance: the local model or NVIDIA's hosted Whisper. */
export function RecognitionSection() {
  const { t } = useTranslation()
  const state = useRecognition()
  const [edits, setEdits] = useState<RecognitionSettings | null>(null)
  const { saved } = state

  if (!saved) {
    return state.error ? (
      <LoadError error={state.error} onRetry={state.reload} />
    ) : (
      <Skeleton className="h-96" aria-busy="true" />
    )
  }
  const draft = edits ?? settingsOf(saved)
  const dirty = JSON.stringify(draft) !== JSON.stringify(settingsOf(saved))
  const timeoutOk = draft.timeout_ms >= MIN_TIMEOUT_MS && draft.timeout_ms <= MAX_TIMEOUT_MS
  const cloud = draft.final_recognizer === "nvidia"
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.recognition.title")}</CardTitle>
        <CardDescription>{t("settings.recognition.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor="final-recognizer">{t("settings.recognition.final")}</FieldLabel>
            <Select
              value={draft.final_recognizer}
              onValueChange={(value) =>
                setEdits({ ...draft, final_recognizer: value as RecognitionSettings["final_recognizer"] })
              }
            >
              <SelectTrigger id="final-recognizer" className="w-full sm:w-80">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {FINAL_RECOGNIZERS.map((kind) => (
                  <SelectItem key={kind} value={kind}>
                    {t(`settings.recognition.kinds.${kind}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <FieldDescription>{t(`settings.recognition.kindHints.${draft.final_recognizer}`)}</FieldDescription>
          </Field>
          {cloud && (
            <Alert>
              <CloudUploadIcon />
              <AlertTitle>{t("settings.recognition.privacyTitle")}</AlertTitle>
              <AlertDescription>{t("settings.recognition.privacy", { endpoint: saved.endpoint })}</AlertDescription>
            </Alert>
          )}
          <KeyField
            id="nvidia-key"
            env={saved.key_name}
            label={saved.key_name}
            source={saved.key_source}
            onStored={(_, stored) => state.setKeySource(stored ? "file" : null)}
          />
          <FieldDescription>
            {t("settings.recognition.keyHow")}{" "}
            <a className="underline underline-offset-4" href={KEYS_URL} target="_blank" rel="noreferrer">
              build.nvidia.com
            </a>
            {" · "}
            <a
              className="underline underline-offset-4"
              href={docsPage("speech.md", "cloud-final-transcripts")}
              target="_blank"
              rel="noreferrer"
            >
              {t("settings.recognition.docs")}
            </a>
          </FieldDescription>
          <Field>
            <FieldLabel htmlFor="cloud-language">{t("settings.recognition.language")}</FieldLabel>
            <Select
              value={draft.language}
              onValueChange={(value) => setEdits({ ...draft, language: value as RecognitionSettings["language"] })}
            >
              <SelectTrigger id="cloud-language" className="w-full sm:w-80">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {CLOUD_LANGUAGES.map((language) => (
                  <SelectItem key={language} value={language}>
                    {t(`settings.recognition.languages.${language}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field data-invalid={timeoutOk ? undefined : true}>
            <FieldLabel htmlFor="cloud-timeout">{t("settings.recognition.timeout")}</FieldLabel>
            <Input
              id="cloud-timeout"
              type="number"
              min={MIN_TIMEOUT_MS}
              max={MAX_TIMEOUT_MS}
              step={100}
              className="w-full sm:w-40"
              value={draft.timeout_ms}
              onChange={(e) => setEdits({ ...draft, timeout_ms: Math.round(Number(e.target.value)) })}
            />
            <FieldDescription>
              {t("settings.recognition.timeoutHint", { min: MIN_TIMEOUT_MS, max: MAX_TIMEOUT_MS })}
            </FieldDescription>
          </Field>
          {state.error && <FieldError>{state.error}</FieldError>}
          <div className="flex items-center gap-3">
            <Button
              disabled={!dirty || !timeoutOk || state.saving}
              onClick={() => void state.save(draft).then((ok) => ok && setEdits(null))}
            >
              {state.saving && <Spinner />}
              {t("settings.recognition.save")}
            </Button>
            <FieldDescription>{t("settings.recognition.saveHint")}</FieldDescription>
          </div>
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
