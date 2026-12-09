import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { PROFILES } from "@/features/settings/domain/draft"

type GeneralSectionProps = { profile: string; path: string; onChange: (profile: string) => void }

export function GeneralSection({ profile, path, onChange }: GeneralSectionProps) {
  const { t } = useTranslation()
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.general.title")}</CardTitle>
        <CardDescription>{t("settings.general.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor="profile">{t("overview.profile")}</FieldLabel>
            <Select value={profile} onValueChange={onChange}>
              <SelectTrigger id="profile" className="w-full sm:w-80">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {PROFILES.map((p) => (
                  <SelectItem key={p} value={p}>
                    {t(`overview.profileNames.${p}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <FieldDescription>{t(`settings.general.profileHints.${profile}`, { defaultValue: "" })}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="config-path">{t("settings.general.path")}</FieldLabel>
            <Input id="config-path" value={path} readOnly className="font-mono text-xs" />
            <FieldDescription>{t("settings.general.pathHint")}</FieldDescription>
          </Field>
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
