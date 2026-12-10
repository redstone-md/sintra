import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { MEMORY_LIMITS, type Draft } from "@/features/settings/domain/draft"

type Memory = Draft["memory"]
type Limited = keyof typeof MEMORY_LIMITS
type Toggle = "enabled" | "auto_remember"

/** The `[memory]` section. */
export function MemorySection({ memory, onChange }: { memory: Memory; onChange: (memory: Memory) => void }) {
  const { t } = useTranslation()
  const toggle = (key: Toggle) => (
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel htmlFor={`memory-${key}`}>{t(`settings.memory.${key}`)}</FieldLabel>
        <FieldDescription>{t(`settings.memory.${key}Hint`)}</FieldDescription>
      </FieldContent>
      <Switch
        id={`memory-${key}`}
        checked={memory[key]}
        onCheckedChange={(on) => onChange({ ...memory, [key]: on })}
      />
    </Field>
  )
  const number = (key: Limited) => {
    const { min, max } = MEMORY_LIMITS[key]
    return (
      <Field>
        <FieldLabel htmlFor={`memory-${key}`}>{t(`settings.memory.${key}`)}</FieldLabel>
        <Input
          id={`memory-${key}`}
          type="number"
          min={min}
          max={max}
          className="w-full sm:w-40"
          value={memory[key]}
          onChange={(e) => {
            const n = Math.round(Number(e.target.value))
            if (e.target.value.trim() !== "" && n >= min && n <= max) onChange({ ...memory, [key]: n })
          }}
        />
        <FieldDescription>{t(`settings.memory.${key}Hint`, { min, max })}</FieldDescription>
      </Field>
    )
  }
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.memory.title")}</CardTitle>
        <CardDescription>{t("settings.memory.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          {toggle("enabled")}
          {toggle("auto_remember")}
          {number("max_facts_per_person")}
          {number("prompt_budget_chars")}
          {number("prompt_facts")}
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
