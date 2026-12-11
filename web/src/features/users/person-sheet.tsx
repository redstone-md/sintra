import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSet, FieldLegend } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { AccountFields } from "@/features/users/account-fields"
import { ID_PATTERN, accountValid, toPerson, type PersonDraft } from "@/features/users/domain/person-draft"
import { RolePicker } from "@/features/users/role-picker"
import { OWNER_ROLE, type Person } from "@/shared/api/users-schema"
import { errorText } from "@/shared/lib/notify"

export type PersonEditing = { draft: PersonDraft; original: string | null }

type PersonSheetProps = {
  editing: PersonEditing | null
  knownRoles: string[]
  takenIds: string[]
  /** Saves and resolves when the gateway applied the change. */
  onSubmit: (original: string | null, person: Person) => Promise<void>
  onClose: () => void
}

export function PersonSheet({ editing, onClose, ...rest }: PersonSheetProps) {
  return (
    <Sheet open={editing !== null} onOpenChange={(open) => !open && onClose()}>
      <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-lg">
        {editing && <PersonForm key={editing.original ?? "new"} editing={editing} onClose={onClose} {...rest} />}
      </SheetContent>
    </Sheet>
  )
}

type FormProps = Omit<PersonSheetProps, "editing"> & { editing: PersonEditing }

function PersonForm({ editing, knownRoles, takenIds, onSubmit, onClose }: FormProps) {
  const { t } = useTranslation()
  const { original } = editing
  const [draft, setDraft] = useState(editing.draft)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const set = (patch: Partial<PersonDraft>) => setDraft((d) => ({ ...d, ...patch }))
  const id = draft.id.trim()
  const idInvalid = original === null && id !== "" && !ID_PATTERN.test(id)
  const idTaken = original === null && takenIds.includes(id)
  const accountsOk = draft.accounts.every(accountValid)
  const complete = id !== "" && !idInvalid && !idTaken && accountsOk
  const noAccounts = draft.accounts.every((a) => a.user.trim() === "") && !draft.roles.includes(OWNER_ROLE)

  const save = async () => {
    setBusy(true)
    setError(null)
    try {
      await onSubmit(original, toPerson(draft))
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (complete && !busy) void save()
      }}
    >
      <SheetHeader>
        <SheetTitle>{original ? t("users.person.editTitle", { name: original }) : t("users.person.addTitle")}</SheetTitle>
        <SheetDescription>{t("users.person.hint")}</SheetDescription>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor="person-name">{t("users.person.name")}</FieldLabel>
            <Input id="person-name" value={draft.name} maxLength={64} onChange={(e) => set({ name: e.target.value })} />
          </Field>
          <Field data-invalid={idInvalid || idTaken || undefined}>
            <FieldLabel htmlFor="person-id">{t("users.person.id")}</FieldLabel>
            <Input
              id="person-id"
              className="font-mono"
              value={draft.id}
              disabled={original !== null}
              required
              autoCapitalize="none"
              spellCheck={false}
              onChange={(e) => set({ id: e.target.value.toLowerCase() })}
            />
            {idInvalid && <FieldError>{t("users.person.idInvalid")}</FieldError>}
            {idTaken && <FieldError>{t("users.person.idTaken")}</FieldError>}
            <FieldDescription>{original ? t("users.person.idFixed") : t("users.person.idHint")}</FieldDescription>
          </Field>
          <FieldSet>
            <FieldLegend variant="label">{t("users.person.roles")}</FieldLegend>
            <FieldDescription>{t("users.person.rolesHint")}</FieldDescription>
            <RolePicker known={knownRoles} value={draft.roles} onChange={(roles) => set({ roles })} />
          </FieldSet>
          <FieldSet>
            <FieldLegend variant="label">{t("users.person.accounts")}</FieldLegend>
            <FieldDescription>{t("users.person.accountsHint")}</FieldDescription>
            <AccountFields value={draft.accounts} onChange={(accounts) => set({ accounts })} />
            {noAccounts && (
              <Alert>
                <AlertDescription>{t("users.person.noAccounts")}</AlertDescription>
              </Alert>
            )}
          </FieldSet>
          <div className="flex flex-col gap-4">
            <Field>
              <FieldLabel htmlFor="person-locale">{t("users.person.locale")}</FieldLabel>
              <Select value={draft.locale || "auto"} onValueChange={(v) => set({ locale: v === "auto" ? "" : (v as "ru" | "en") })}>
                <SelectTrigger id="person-locale" className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="auto">{t("users.person.localeAuto")}</SelectItem>
                  <SelectItem value="ru">Русский</SelectItem>
                  <SelectItem value="en">English</SelectItem>
                </SelectContent>
              </Select>
            </Field>
            <Field>
              <FieldLabel htmlFor="person-timezone">{t("users.person.timezone")}</FieldLabel>
              <Input
                id="person-timezone"
                placeholder="Europe/Moscow"
                list="person-timezones"
                value={draft.timezone}
                onChange={(e) => set({ timezone: e.target.value })}
              />
              <datalist id="person-timezones">
                {Intl.supportedValuesOf("timeZone").map((zone) => (
                  <option key={zone} value={zone} />
                ))}
              </datalist>
              <FieldDescription>{t("users.person.timezoneHint")}</FieldDescription>
            </Field>
          </div>
          {error && <FieldError>{error}</FieldError>}
        </FieldGroup>
      </div>
      <SheetFooter className="flex-row justify-end border-t">
        <Button type="button" variant="ghost" onClick={onClose}>
          {t("confirm.cancel")}
        </Button>
        <Button type="submit" disabled={!complete || busy}>
          {busy ? t("users.saving") : t("users.save")}
        </Button>
      </SheetFooter>
    </form>
  )
}
