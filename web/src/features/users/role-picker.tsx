import { useId, useState } from "react"
import { useTranslation } from "react-i18next"
import { PlusIcon } from "lucide-react"

import { Checkbox } from "@/components/ui/checkbox"
import { FieldError } from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"
import { Label } from "@/components/ui/label"
import { ID_PATTERN } from "@/features/users/domain/person-draft"

type RolePickerProps = {
  /** Roles acl.toml already names. */
  known: string[]
  value: string[]
  onChange: (roles: string[]) => void
}

/** Checkboxes for the known roles and a field for a new one. */
export function RolePicker({ known, value, onChange }: RolePickerProps) {
  const { t } = useTranslation()
  const id = useId()
  const [fresh, setFresh] = useState("")
  const options = [...new Set([...known, ...value])].sort()
  const name = fresh.trim().toLowerCase()
  const valid = name === "" || ID_PATTERN.test(name)
  const toggle = (role: string, on: boolean) =>
    onChange(on ? [...value, role] : value.filter((r) => r !== role))
  const add = () => {
    if (name === "" || !valid) return
    if (!value.includes(name)) onChange([...value, name])
    setFresh("")
  }

  return (
    <div className="flex flex-col gap-3">
      {options.length > 0 && (
        <div className="flex flex-wrap gap-x-4 gap-y-2">
          {options.map((role) => (
            <div key={role} className="flex items-center gap-2">
              <Checkbox
                id={`${id}-${role}`}
                checked={value.includes(role)}
                onCheckedChange={(checked) => toggle(role, checked === true)}
              />
              <Label htmlFor={`${id}-${role}`} className="font-mono font-normal">
                {role}
              </Label>
            </div>
          ))}
        </div>
      )}
      <InputGroup className="max-w-xs">
        <InputGroupInput
          aria-label={t("users.roles.new")}
          aria-invalid={!valid || undefined}
          placeholder={t("users.roles.newPlaceholder")}
          value={fresh}
          onChange={(e) => setFresh(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault()
              add()
            }
          }}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton size="icon-xs" aria-label={t("users.roles.add")} disabled={name === "" || !valid} onClick={add}>
            <PlusIcon />
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      {!valid && <FieldError>{t("users.roles.invalid")}</FieldError>}
    </div>
  )
}
