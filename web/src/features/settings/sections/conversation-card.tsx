import { useTranslation } from "react-i18next"
import { MessagesSquareIcon } from "lucide-react"

import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import {
  BARGE_IN_MS,
  BARGE_IN_SCOPES,
  CHAT_IDLE_MINUTES,
  FOLLOW_UP_SCOPES,
  FOLLOW_UP_SECONDS,
  type Draft,
} from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Voice = Draft["voice"]
type Range = { min: number; max: number }
type Scope = (typeof FOLLOW_UP_SCOPES)[number] | (typeof BARGE_IN_SCOPES)[number]

/** Follow-ups without the name, chat mode and barge-in. */
export function ConversationCard({ voice, onChange }: { voice: Voice; onChange: (voice: Voice) => void }) {
  const { t } = useTranslation()
  return (
    <SettingsCard
      icon={MessagesSquareIcon}
      title={t("settings.voice.conversation")}
      description={t("settings.voice.conversationHint")}
    >
      <FieldGroup>
        <NumberField
          id="follow-up-seconds"
          label={t("settings.voice.followUpSeconds")}
          hint={t("settings.voice.followUpSecondsHint", FOLLOW_UP_SECONDS)}
          range={FOLLOW_UP_SECONDS}
          value={voice.follow_up_seconds}
          onChange={(follow_up_seconds) => onChange({ ...voice, follow_up_seconds })}
        />
        <ScopeField
          id="follow-up-scope"
          label={t("settings.voice.followUpScope")}
          options={FOLLOW_UP_SCOPES}
          value={voice.follow_up_scope}
          disabled={voice.follow_up_seconds === 0}
          onChange={(follow_up_scope) => onChange({ ...voice, follow_up_scope })}
        />
        <NumberField
          id="chat-idle-minutes"
          label={t("settings.voice.chatIdleMinutes")}
          hint={t("settings.voice.chatIdleMinutesHint", CHAT_IDLE_MINUTES)}
          range={CHAT_IDLE_MINUTES}
          value={voice.chat_idle_minutes}
          onChange={(chat_idle_minutes) => onChange({ ...voice, chat_idle_minutes })}
        />
        <NumberField
          id="barge-in-ms"
          label={t("settings.voice.bargeInMs")}
          hint={t("settings.voice.bargeInMsHint", BARGE_IN_MS)}
          range={BARGE_IN_MS}
          step={50}
          value={voice.barge_in_ms}
          onChange={(barge_in_ms) => onChange({ ...voice, barge_in_ms })}
        />
        <ScopeField
          id="barge-in-scope"
          label={t("settings.voice.bargeInScope")}
          options={BARGE_IN_SCOPES}
          value={voice.barge_in_scope}
          onChange={(barge_in_scope) => onChange({ ...voice, barge_in_scope })}
        />
      </FieldGroup>
    </SettingsCard>
  )
}

type NumberFieldProps = {
  id: string
  label: string
  hint: string
  range: Range
  step?: number
  value: number
  onChange: (value: number) => void
}

function NumberField({ id, label, hint, range, step = 1, value, onChange }: NumberFieldProps) {
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Input
        id={id}
        type="number"
        min={range.min}
        max={range.max}
        step={step}
        className="w-full sm:w-40"
        value={value}
        onChange={(e) => {
          const next = Math.round(Number(e.target.value))
          if (next >= range.min && next <= range.max) onChange(next)
        }}
      />
      <FieldDescription>{hint}</FieldDescription>
    </Field>
  )
}

type ScopeFieldProps<T extends Scope> = {
  id: string
  label: string
  options: readonly T[]
  value: T
  disabled?: boolean
  onChange: (value: T) => void
}

function ScopeField<T extends Scope>({ id, label, options, value, disabled, onChange }: ScopeFieldProps<T>) {
  const { t } = useTranslation()
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Select value={value} disabled={disabled} onValueChange={(next) => onChange(next as T)}>
        <SelectTrigger id={id} className="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem key={option} value={option}>
              {t(`settings.voice.scopes.${option as Scope}`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <FieldDescription>{t(`settings.voice.scopeHints.${value as Scope}`)}</FieldDescription>
    </Field>
  )
}
