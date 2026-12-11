import { useState } from "react"
import { useTranslation } from "react-i18next"
import { DoorOpenIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Field, FieldContent, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { RolePicker } from "@/features/users/role-picker"
import type { Guests } from "@/shared/api/users-schema"
import { SettingsCard } from "@/shared/ui/settings-card"

type GuestsCardProps = {
  guests: Guests | null
  knownRoles: string[]
  onSave: (guests: Guests | null) => Promise<boolean>
}

/** Whether strangers get answers, and with which roles. */
export function GuestsCard({ guests, knownRoles, onSave }: GuestsCardProps) {
  const { t } = useTranslation()
  const [enabled, setEnabled] = useState(guests !== null)
  const [roles, setRoles] = useState(guests?.roles ?? ["guest"])
  const [busy, setBusy] = useState(false)
  const changed =
    enabled !== (guests !== null) || (enabled && roles.join() !== (guests?.roles ?? []).join())

  const save = async () => {
    setBusy(true)
    await onSave(enabled ? { roles } : null)
    setBusy(false)
  }

  return (
    <SettingsCard icon={DoorOpenIcon} title={t("users.guests.title")} description={t("users.guests.hint")}>
      <div className="flex flex-col gap-4">
        <Field orientation="horizontal">
          <FieldContent>
            <FieldLabel htmlFor="guests-enabled">{t("users.guests.enabled")}</FieldLabel>
            <FieldDescription>{t("users.guests.warning")}</FieldDescription>
          </FieldContent>
          <Switch id="guests-enabled" checked={enabled} onCheckedChange={setEnabled} />
        </Field>
        {enabled && <RolePicker known={knownRoles} value={roles} onChange={setRoles} />}
        <Button className="self-end" size="sm" disabled={!changed || busy || (enabled && roles.length === 0)} onClick={() => void save()}>
          {busy ? t("users.saving") : t("users.save")}
        </Button>
      </div>
    </SettingsCard>
  )
}
