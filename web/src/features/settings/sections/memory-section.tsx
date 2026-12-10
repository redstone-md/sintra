import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Switch } from "@/components/ui/switch"
import { GROUP_SHARING, MEMORY_LIMITS, type Draft } from "@/features/settings/domain/draft"

type Memory = Draft["memory"]
type Limited = keyof typeof MEMORY_LIMITS
type Toggle = "enabled" | "auto_remember" | "shared_context"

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
          {toggle("shared_context")}
          {number("shared_context_messages")}
          {number("shared_context_hours")}
          {number("shared_context_chars")}
          <Field>
            <FieldLabel htmlFor="memory-shared_context_in_groups">{t("settings.memory.shared_context_in_groups")}</FieldLabel>
            <Select
              value={memory.shared_context_in_groups}
              onValueChange={(next) =>
                onChange({ ...memory, shared_context_in_groups: next as Memory["shared_context_in_groups"] })
              }
            >
              <SelectTrigger id="memory-shared_context_in_groups" className="w-full sm:w-64">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {GROUP_SHARING.map((option) => (
                  <SelectItem key={option} value={option}>
                    {t(`settings.memory.groupSharing.${option}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <FieldDescription>{t("settings.memory.shared_context_in_groupsHint")}</FieldDescription>
          </Field>
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
