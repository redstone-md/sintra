import { useTranslation } from "react-i18next"
import { UserRoundIcon } from "lucide-react"

import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Textarea } from "@/components/ui/textarea"
import { PERSONA_LIMITS, type Draft } from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Persona = Draft["agent"]["persona"]

/** The `[agent.persona]` section: the assistant's name, character and default tone. */
export function PersonaCard({ persona, onChange }: { persona: Persona; onChange: (persona: Persona) => void }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={UserRoundIcon} title={t("settings.persona.title")} description={t("settings.persona.description")}>
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="persona-name">{t("settings.persona.name")}</FieldLabel>
          <Input
            id="persona-name"
            maxLength={PERSONA_LIMITS.name}
            value={persona.name}
            onChange={(e) => onChange({ ...persona, name: e.target.value })}
          />
        </Field>
        <Field>
          <FieldLabel htmlFor="persona-personality">{t("settings.persona.personality")}</FieldLabel>
          <Textarea
            id="persona-personality"
            rows={3}
            maxLength={PERSONA_LIMITS.personality}
            placeholder={t("settings.persona.personalityPlaceholder")}
            value={persona.personality}
            onChange={(e) => onChange({ ...persona, personality: e.target.value })}
          />
        </Field>
        <Field>
          <FieldLabel htmlFor="persona-tone">{t("settings.persona.tone")}</FieldLabel>
          <Input
            id="persona-tone"
            maxLength={PERSONA_LIMITS.tone}
            placeholder={t("settings.persona.tonePlaceholder")}
            value={persona.tone}
            onChange={(e) => onChange({ ...persona, tone: e.target.value })}
          />
          <FieldDescription>{t("settings.persona.toneHint")}</FieldDescription>
        </Field>
      </FieldGroup>
    </SettingsCard>
  )
}
