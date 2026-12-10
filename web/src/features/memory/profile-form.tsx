import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { ApiError } from "@/shared/api/client"
import { notifySuccess } from "@/shared/lib/notify"
import { ADDRESS_FORMS, LANGUAGES, REPLY_LENGTHS, type MemoryProfile } from "@/shared/api/memory-schema"

/** The value a select shows for an unset field. */
const UNSET = "unset"

type TextField = "call_me" | "home_city" | "timezone" | "tone"
type ChoiceField = "language" | "address" | "length"

const CHOICES = { language: LANGUAGES, address: ADDRESS_FORMS, length: REPLY_LENGTHS } as const

/** A person's profile, saved as a whole. */
export function ProfileForm({
  id,
  saved,
  aclTimezone,
}: {
  id: string
  saved: MemoryProfile
  aclTimezone: string | null
}) {
  const { t } = useTranslation()
  const client = useClient()
  const [profile, setProfile] = useState(saved)
  const [base, setBase] = useState(saved)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const dirty = JSON.stringify(profile) !== JSON.stringify(base)

  const save = () => {
    setSaving(true)
    setError(null)
    client.saveProfile(id, profile).then(
      (next) => {
        setSaving(false)
        setBase(next)
        setProfile(next)
        notifySuccess(t("toast.profileSaved"))
      },
      (e: unknown) => {
        setSaving(false)
        setError(e instanceof ApiError ? e.message : String(e))
      },
    )
  }

  const text = (field: TextField, placeholder?: string, hint?: string) => (
    <Field>
      <FieldLabel htmlFor={`profile-${field}`}>{t(`memory.fields.${field}`)}</FieldLabel>
      <Input
        id={`profile-${field}`}
        maxLength={100}
        placeholder={placeholder ?? t(`memory.placeholders.${field}`)}
        value={profile[field] ?? ""}
        onChange={(e) => setProfile({ ...profile, [field]: e.target.value.trim() === "" ? null : e.target.value })}
      />
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
  const choice = (field: ChoiceField) => (
    <Field>
      <FieldLabel htmlFor={`profile-${field}`}>{t(`memory.fields.${field}`)}</FieldLabel>
      <Select
        value={profile[field] ?? UNSET}
        onValueChange={(value) => setProfile({ ...profile, [field]: value === UNSET ? null : value })}
      >
        <SelectTrigger id={`profile-${field}`} className="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={UNSET}>{t("memory.unset")}</SelectItem>
          {CHOICES[field].map((value) => (
            <SelectItem key={value} value={value}>
              {t(`memory.choices.${field}.${value}`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  )

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("memory.profileTitle")}</CardTitle>
        <CardDescription>{t("memory.profileDescription")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          {text("call_me")}
          {text("home_city")}
          {text(
            "timezone",
            aclTimezone ?? "Europe/Moscow",
            aclTimezone ? t("memory.aclTimezone", { zone: aclTimezone }) : undefined,
          )}
          {text("tone")}
          <div className="grid gap-4 sm:grid-cols-3">
            {choice("language")}
            {choice("address")}
            {choice("length")}
          </div>
          <FieldDescription>{t("memory.speedHint")}</FieldDescription>
        </FieldGroup>
      </CardContent>
      <CardFooter className="flex items-center gap-2">
        <Button disabled={!dirty || saving} onClick={save}>
          {saving && <Spinner />}
          {t("memory.saveProfile")}
        </Button>
        {error && <p className="text-sm text-destructive">{error}</p>}
      </CardFooter>
    </Card>
  )
}
