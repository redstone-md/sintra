import { useTranslation } from "react-i18next"
import { CloudSunIcon, WrenchIcon } from "lucide-react"

import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { TOOL_GROUPS, toggle, type Draft } from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Tools = Draft["tools"]
type ToolsProps = { tools: Tools; onChange: (tools: Tools) => void }

/** Everyday tool groups the agent may call; applied after a restart. */
export function ToolGroupsCard({ tools, onChange }: ToolsProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={WrenchIcon} title={t("settings.tools.title")} description={t("settings.tools.description")}>
      <FieldGroup className="gap-4">
        {TOOL_GROUPS.map((group) => (
          <Field key={group} orientation="horizontal">
            <FieldContent>
              <FieldLabel htmlFor={`tools-${group}`}>{t(`settings.tools.groups.${group}`)}</FieldLabel>
              <FieldDescription>{t(`settings.tools.groupHints.${group}`)}</FieldDescription>
            </FieldContent>
            <Switch
              id={`tools-${group}`}
              checked={tools.groups.includes(group)}
              onCheckedChange={(on) => onChange({ ...tools, groups: toggle(tools.groups, group, on) })}
            />
          </Field>
        ))}
        <FieldDescription>{t("settings.tools.restartHint")}</FieldDescription>
      </FieldGroup>
    </SettingsCard>
  )
}

/** The place the weather tool uses when nobody names one. */
export function WeatherCard({ tools, onChange }: ToolsProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={CloudSunIcon} title={t("layout.cards.weather.title")}>
      <Field>
        <FieldLabel htmlFor="tools-location">{t("settings.tools.location")}</FieldLabel>
        <Input
          id="tools-location"
          value={tools.weather.default_location ?? ""}
          maxLength={100}
          placeholder={t("settings.tools.locationPlaceholder")}
          onChange={(e) => onChange({ ...tools, weather: { default_location: e.target.value } })}
        />
        <FieldDescription>{t("settings.tools.locationHint")}</FieldDescription>
      </Field>
    </SettingsCard>
  )
}
