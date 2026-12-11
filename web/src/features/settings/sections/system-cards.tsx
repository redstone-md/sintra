import { useTranslation } from "react-i18next"
import { CpuIcon, FileCogIcon, PaletteIcon } from "lucide-react"

import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { PROFILES } from "@/features/settings/domain/draft"
import { LANGUAGES, setLanguage, type Language } from "@/shared/i18n"
import { THEMES, useTheme, type ThemeChoice } from "@/shared/lib/theme"
import { SettingsCard } from "@/shared/ui/settings-card"

/** The hardware profile: how many speech decodes and which models the engine runs. */
export function ProfileCard({ profile, onChange }: { profile: string; onChange: (profile: string) => void }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={CpuIcon} title={t("overview.profile")} description={t("layout.cards.profile.description")}>
      <Field>
        <FieldLabel htmlFor="profile" className="sr-only">
          {t("overview.profile")}
        </FieldLabel>
        <Select value={profile} onValueChange={onChange}>
          <SelectTrigger id="profile" className="w-full">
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
    </SettingsCard>
  )
}

/** Where the configuration lives; read-only. */
export function ConfigFileCard({ path }: { path: string }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={FileCogIcon} title={t("layout.cards.configFile.title")} description={t("layout.cards.configFile.description")}>
      <Field>
        <FieldLabel htmlFor="config-path">{t("settings.general.path")}</FieldLabel>
        <Input id="config-path" value={path} readOnly className="font-mono text-xs" />
        <FieldDescription>{t("settings.general.pathHint")}</FieldDescription>
      </Field>
    </SettingsCard>
  )
}

/** Theme and language of this dashboard; kept in the browser, not in sintra.toml. */
export function InterfaceCard() {
  const { t, i18n } = useTranslation()
  const { theme, setTheme } = useTheme()
  return (
    <SettingsCard
      icon={PaletteIcon}
      title={t("layout.cards.interface.title")}
      description={t("layout.cards.interface.description")}
    >
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="ui-theme">{t("shell.theme.label")}</FieldLabel>
          <Select value={theme} onValueChange={(value) => setTheme(value as ThemeChoice)}>
            <SelectTrigger id="ui-theme" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {THEMES.map((choice) => (
                <SelectItem key={choice} value={choice}>
                  {t(`shell.theme.${choice}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Field>
        <Field>
          <FieldLabel htmlFor="ui-language">{t("shell.language")}</FieldLabel>
          <Select value={i18n.language} onValueChange={(lang) => setLanguage(lang as Language)}>
            <SelectTrigger id="ui-language" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {LANGUAGES.map((lang) => (
                <SelectItem key={lang} value={lang} lang={lang}>
                  {t(`shell.languages.${lang}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Field>
      </FieldGroup>
    </SettingsCard>
  )
}
