import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { TOOL_GROUPS, toggle, type Draft, type KeySources } from "@/features/settings/domain/draft"
import { WebToolsCard } from "@/features/settings/sections/web-tools-card"

type Tools = Draft["tools"]

type ToolsSectionProps = {
  tools: Tools
  keySources: KeySources
  onChange: (tools: Tools) => void
  onKeyChange: (env: string, stored: boolean) => void
}

export function ToolsSection({ tools, keySources, onChange, onKeyChange }: ToolsSectionProps) {
  const { t } = useTranslation()
  return (
    <div className="grid gap-4 @5xl/main:grid-cols-2">
      <Card>
        <CardHeader>
          <CardTitle>{t("settings.tools.title")}</CardTitle>
          <CardDescription>{t("settings.tools.description")}</CardDescription>
        </CardHeader>
        <CardContent>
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
          </FieldGroup>
        </CardContent>
      </Card>
      <WebToolsCard
        web={tools.web}
        keySources={keySources}
        onChange={(web) => onChange({ ...tools, web })}
        onKeyChange={onKeyChange}
      />
    </div>
  )
}
