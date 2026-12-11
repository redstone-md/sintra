import { useTranslation } from "react-i18next"
import { BrainIcon, UsersRoundIcon } from "lucide-react"

import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Switch } from "@/components/ui/switch"
import { GROUP_SHARING, MEMORY_LIMITS, type Draft } from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Memory = Draft["memory"]
type Limited = keyof typeof MEMORY_LIMITS
type Toggle = "enabled" | "auto_remember" | "shared_context"
type MemoryProps = { memory: Memory; onChange: (memory: Memory) => void }

/** Switches and bounded numbers of `[memory]`, shared by both memory cards. */
function MemoryToggle({ name, memory, onChange }: MemoryProps & { name: Toggle }) {
  const { t } = useTranslation()
  return (
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel htmlFor={`memory-${name}`}>{t(`settings.memory.${name}`)}</FieldLabel>
        <FieldDescription>{t(`settings.memory.${name}Hint`)}</FieldDescription>
      </FieldContent>
      <Switch
        id={`memory-${name}`}
        checked={memory[name]}
        onCheckedChange={(on) => onChange({ ...memory, [name]: on })}
      />
    </Field>
  )
}

function MemoryNumber({ name, memory, onChange }: MemoryProps & { name: Limited }) {
  const { t } = useTranslation()
  const { min, max } = MEMORY_LIMITS[name]
  return (
    <Field>
      <FieldLabel htmlFor={`memory-${name}`}>{t(`settings.memory.${name}`)}</FieldLabel>
      <Input
        id={`memory-${name}`}
        type="number"
        min={min}
        max={max}
        className="w-full sm:w-40"
        value={memory[name]}
        onChange={(e) => {
          const n = Math.round(Number(e.target.value))
          if (e.target.value.trim() !== "" && n >= min && n <= max) onChange({ ...memory, [name]: n })
        }}
      />
      <FieldDescription>{t(`settings.memory.${name}Hint`, { min, max })}</FieldDescription>
    </Field>
  )
}

/** Long-term facts: on or off, what is remembered and how much reaches the prompt. */
export function MemoryCard(props: MemoryProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={BrainIcon} title={t("settings.memory.title")} description={t("settings.memory.description")}>
      <FieldGroup>
        <MemoryToggle name="enabled" {...props} />
        <MemoryToggle name="auto_remember" {...props} />
        <MemoryNumber name="max_facts_per_person" {...props} />
        <MemoryNumber name="prompt_budget_chars" {...props} />
        <MemoryNumber name="prompt_facts" {...props} />
      </FieldGroup>
    </SettingsCard>
  )
}

/** What one conversation may see of the person's other conversations. */
export function SharedContextCard(props: MemoryProps) {
  const { t } = useTranslation()
  const { memory, onChange } = props
  return (
    <SettingsCard
      icon={UsersRoundIcon}
      title={t("layout.cards.sharedContext.title")}
      description={t("layout.cards.sharedContext.description")}
    >
      <FieldGroup>
        <MemoryToggle name="shared_context" {...props} />
        <MemoryNumber name="shared_context_messages" {...props} />
        <MemoryNumber name="shared_context_hours" {...props} />
        <MemoryNumber name="shared_context_chars" {...props} />
        <Field>
          <FieldLabel htmlFor="memory-shared_context_in_groups">{t("settings.memory.shared_context_in_groups")}</FieldLabel>
          <Select
            value={memory.shared_context_in_groups}
            onValueChange={(next) =>
              onChange({ ...memory, shared_context_in_groups: next as Memory["shared_context_in_groups"] })
            }
          >
            <SelectTrigger id="memory-shared_context_in_groups" className="w-full">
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
    </SettingsCard>
  )
}
