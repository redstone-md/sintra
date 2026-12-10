import { useTranslation } from "react-i18next"

import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { CONTEXT_WINDOW } from "@/features/settings/domain/draft"
import { BoundedNumberInput } from "@/features/settings/sections/bounded-number-input"

type ContextWindowFieldProps = { value: number | null; onChange: (value: number | null) => void }

/** The provider's `context_window`; empty leaves it to models.dev. */
export function ContextWindowField({ value, onChange }: ContextWindowFieldProps) {
  const { t } = useTranslation()
  return (
    <Field>
      <FieldLabel htmlFor="provider-window">{t("providers.contextWindow")}</FieldLabel>
      <BoundedNumberInput id="provider-window" value={value} nullable {...CONTEXT_WINDOW} onChange={onChange} />
      <FieldDescription>{t("providers.contextWindowHint")}</FieldDescription>
    </Field>
  )
}
