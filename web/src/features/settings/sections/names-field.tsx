import { useState } from "react"
import { useTranslation } from "react-i18next"
import { PlusIcon, XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"

/** The spellings Sintra answers to, as removable badges and a field to add one. */
export function NamesField({ names, onChange }: { names: string[]; onChange: (names: string[]) => void }) {
  const { t } = useTranslation()
  const [value, setValue] = useState("")
  const add = () => {
    const name = value.trim()
    if (name && !names.includes(name)) onChange([...names, name])
    setValue("")
  }
  return (
    <Field>
      <FieldLabel htmlFor="names">{t("settings.voice.names")}</FieldLabel>
      {names.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {names.map((name) => (
            <Badge key={name} variant="secondary" className="gap-1 pr-1">
              {name}
              <button
                type="button"
                className="rounded-sm opacity-70 hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                aria-label={t("settings.remove", { name })}
                onClick={() => onChange(names.filter((n) => n !== name))}
              >
                <XIcon className="size-3" />
              </button>
            </Badge>
          ))}
        </div>
      )}
      <InputGroup>
        <InputGroupInput
          id="names"
          value={value}
          placeholder={t("settings.voice.namesPlaceholder")}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault()
              add()
            }
          }}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton onClick={add} disabled={!value.trim()} aria-label={t("settings.add")}>
            <PlusIcon />
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>{t("settings.voice.namesHint")}</FieldDescription>
    </Field>
  )
}
