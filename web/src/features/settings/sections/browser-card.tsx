import { useTranslation } from "react-i18next"
import { GlobeIcon } from "lucide-react"

import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { BROWSER_ENGINES, type Draft } from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Browser = Draft["browser"]

/** `[browser] engine`; the rest of `[browser]` stays in sintra.toml. */
export function BrowserEngineCard({ browser, onChange }: { browser: Browser; onChange: (browser: Browser) => void }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={GlobeIcon} title={t("browser.settings.title")} description={t("browser.settings.description")}>
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="browser-engine">{t("browser.settings.engine")}</FieldLabel>
          <Select
            value={browser.engine}
            onValueChange={(engine) => onChange({ ...browser, engine: engine as Browser["engine"] })}
          >
            <SelectTrigger id="browser-engine" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {BROWSER_ENGINES.map((engine) => (
                <SelectItem key={engine} value={engine}>
                  {t(`browser.engines.${engine}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <FieldDescription>{t("browser.settings.engineHint")}</FieldDescription>
        </Field>
      </FieldGroup>
    </SettingsCard>
  )
}
