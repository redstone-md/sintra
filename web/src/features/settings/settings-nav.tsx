import { useTranslation } from "react-i18next"

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { TabsList, TabsTrigger } from "@/components/ui/tabs"
import { CATEGORIES, type CategoryId } from "@/features/settings/categories"

type SettingsNavProps = { value: CategoryId; onChange: (id: CategoryId) => void }

/** Categories as a tab row on wide screens; a select on narrow ones, where eight tabs do not fit. */
export function SettingsNav({ value, onChange }: SettingsNavProps) {
  const { t } = useTranslation()
  return (
    <>
      <Select value={value} onValueChange={(id) => onChange(id as CategoryId)}>
        <SelectTrigger aria-label={t("settingsNav.label")} className="w-full xl:hidden">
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
      <div className="hidden overflow-x-auto border-b xl:block">
        <TabsList variant="line" aria-label={t("settingsNav.label")} className="h-10! w-max gap-1">
          {CATEGORIES.map(({ id, icon: Icon }) => (
            <TabsTrigger key={id} value={id} className="flex-none px-3">
              <Icon />
              {t(`layout.categories.${id}.title`)}
            </TabsTrigger>
          ))}
        </TabsList>
      </div>
    </>
  )
}
