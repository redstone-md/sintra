import { useTranslation } from "react-i18next"

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { TabsList, TabsTrigger } from "@/components/ui/tabs"
import { CATEGORIES, type CategoryId } from "@/features/settings/categories"

type SettingsNavProps = { value: CategoryId; onChange: (id: CategoryId) => void }

/**
 * Categories as a vertical rail beside the cards on wide screens, each with
 * its icon and a line on what it holds; a select on narrow ones.
 */
export function SettingsNav({ value, onChange }: SettingsNavProps) {
  const { t } = useTranslation()
  return (
    <>
      <Select value={value} onValueChange={(id) => onChange(id as CategoryId)}>
        <SelectTrigger aria-label={t("settingsNav.label")} className="w-full lg:hidden">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {CATEGORIES.map(({ id, icon: Icon }) => (
            <SelectItem key={id} value={id}>
              <Icon />
              {t(`layout.categories.${id}.title`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <nav className="hidden w-60 shrink-0 lg:sticky lg:top-[calc(var(--header-height)+1rem)] lg:block lg:self-start">
        <TabsList aria-label={t("settingsNav.label")} className="w-full gap-0.5 rounded-xl border bg-card p-1.5">
          {CATEGORIES.map(({ id, icon: Icon }) => (
            <TabsTrigger
              key={id}
              value={id}
              className="h-auto items-start gap-3 rounded-lg px-3 py-2 text-left whitespace-normal data-active:[&>svg]:text-primary"
            >
              <Icon className="mt-0.5" />
              <span className="flex min-w-0 flex-col gap-0.5">
                <span>{t(`layout.categories.${id}.title`)}</span>
                <span className="line-clamp-1 text-xs font-normal text-muted-foreground">{t(`dash.settings.short.${id}`)}</span>
              </span>
            </TabsTrigger>
          ))}
        </TabsList>
      </nav>
    </>
  )
}
