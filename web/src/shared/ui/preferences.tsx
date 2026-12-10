import { useTranslation } from "react-i18next"

import { DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem } from "@/components/ui/dropdown-menu"
import { LANGUAGES, setLanguage, type Language } from "@/shared/i18n"
import { THEMES, useTheme, type ThemeChoice } from "@/shared/lib/theme"
import { THEME_ICONS } from "@/shared/ui/theme-icons"

/** Light, dark or the system setting, as radio items for any dropdown. */
export function ThemeItems({ label = false }: { label?: boolean }) {
  const { t } = useTranslation()
  const { theme, setTheme } = useTheme()
  return (
    <>
      {label && <DropdownMenuLabel>{t("shell.theme.label")}</DropdownMenuLabel>}
      <DropdownMenuRadioGroup value={theme} onValueChange={(value) => setTheme(value as ThemeChoice)}>
        {THEMES.map((choice) => {
          const Icon = THEME_ICONS[choice]
          return (
            <DropdownMenuRadioItem key={choice} value={choice}>
              <Icon />
              {t(`shell.theme.${choice}`)}
            </DropdownMenuRadioItem>
          )
        })}
      </DropdownMenuRadioGroup>
    </>
  )
}

/** The interface language, as radio items for any dropdown. */
export function LanguageItems({ label = false }: { label?: boolean }) {
  const { t, i18n } = useTranslation()
  return (
    <>
      {label && <DropdownMenuLabel>{t("shell.language")}</DropdownMenuLabel>}
      <DropdownMenuRadioGroup value={i18n.language} onValueChange={(lang) => setLanguage(lang as Language)}>
        {LANGUAGES.map((lang) => (
          <DropdownMenuRadioItem key={lang} value={lang} lang={lang}>
            {t(`shell.languages.${lang}`)}
          </DropdownMenuRadioItem>
        ))}
      </DropdownMenuRadioGroup>
    </>
  )
}
