import { useEffect } from "react"
import { useTranslation } from "react-i18next"
import { BookOpenIcon, LanguagesIcon, LogOutIcon } from "lucide-react"

import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from "@/components/ui/command"
import { hrefOf, NAVIGATION } from "@/app/navigation"
import { THEME_ICONS } from "@/shared/ui/theme-icons"
import { LANGUAGES, setLanguage } from "@/shared/i18n"
import { DOCS_URL } from "@/shared/lib/docs"
import { setTheme, THEMES } from "@/shared/lib/theme"

type CommandMenuProps = { open: boolean; onOpenChange: (open: boolean) => void; onSignOut: () => void }

/** ⌘K / Ctrl+K: jump to a page, switch theme or language, sign out. */
export function CommandMenu({ open, onOpenChange, onSignOut }: CommandMenuProps) {
  const { t } = useTranslation()

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key.toLowerCase() === "k" && (event.metaKey || event.ctrlKey)) {
        event.preventDefault()
        onOpenChange(!open)
      }
    }
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  }, [open, onOpenChange])

  const run = (action: () => void) => () => {
    onOpenChange(false)
    action()
  }

  return (
    <CommandDialog
      open={open}
      onOpenChange={onOpenChange}
      title={t("shell.commandTitle")}
      description={t("shell.commandHint")}
    >
      <Command>
        <CommandInput placeholder={t("shell.searchPlaceholder")} />
        <CommandList>
          <CommandEmpty>{t("shell.searchEmpty")}</CommandEmpty>
          <CommandGroup heading={t("shell.pages")}>
            {NAVIGATION.map(({ route, icon: Icon }) => (
              <CommandItem
                key={route}
                value={`page ${route} ${t(`nav.${route}`)}`}
                onSelect={run(() => (window.location.hash = hrefOf(route)))}
              >
                <Icon />
                {t(`nav.${route}`)}
              </CommandItem>
            ))}
          </CommandGroup>
          <CommandSeparator />
          <CommandGroup heading={t("shell.actions")}>
            {THEMES.map((choice) => {
              const Icon = THEME_ICONS[choice]
              return (
                <CommandItem
                  key={choice}
                  value={`theme ${choice} ${t(`shell.theme.${choice}`)}`}
                  onSelect={run(() => setTheme(choice))}
                >
                  <Icon />
                  {t("shell.theme.label")}: {t(`shell.theme.${choice}`)}
                </CommandItem>
              )
            })}
            {LANGUAGES.map((lang) => (
              <CommandItem
                key={lang}
                value={`language ${lang} ${t(`shell.languages.${lang}`)}`}
                onSelect={run(() => setLanguage(lang))}
              >
                <LanguagesIcon />
                {t("shell.language")}: {t(`shell.languages.${lang}`)}
              </CommandItem>
            ))}
            <CommandItem value="docs" onSelect={run(() => window.open(DOCS_URL, "_blank", "noreferrer"))}>
              <BookOpenIcon />
              {t("nav.docs")}
            </CommandItem>
            <CommandItem value="sign out" onSelect={run(onSignOut)}>
              <LogOutIcon />
              {t("nav.signOut")}
            </CommandItem>
          </CommandGroup>
        </CommandList>
      </Command>
    </CommandDialog>
  )
}
