import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { CONTEXT_LIMITS, type Draft } from "@/features/settings/domain/draft"
import { BoundedNumberInput } from "@/features/settings/sections/bounded-number-input"

type Agent = Draft["agent"]
type Limited = Exclude<keyof typeof CONTEXT_LIMITS, "context_budget">

/** A fixed budget the select starts from, the old default. */
const FIXED_BUDGET = 6000

/** The context keys of `[agent]`: history budget, summaries and active skills. */
export function ContextSection({ agent, onChange }: { agent: Agent; onChange: (agent: Agent) => void }) {
  const { t } = useTranslation()
  const number = (key: Limited) => {
    const { min, max } = CONTEXT_LIMITS[key]
    return (
      <Field>
        <FieldLabel htmlFor={`agent-${key}`}>{t(`settings.context.${key}`)}</FieldLabel>
        <BoundedNumberInput
          id={`agent-${key}`}
          value={agent[key]}
          min={min}
          max={max}
          onChange={(n) => n !== null && onChange({ ...agent, [key]: n })}
        />
        <FieldDescription>{t(`settings.context.${key}Hint`, { min, max })}</FieldDescription>
      </Field>
    )
  }
  const budget = CONTEXT_LIMITS.context_budget
  const fixed = agent.context_budget !== "auto"
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.context.title")}</CardTitle>
        <CardDescription>{t("settings.context.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor="agent-context_budget">{t("settings.context.context_budget")}</FieldLabel>
            <Select
              value={fixed ? "fixed" : "auto"}
              onValueChange={(mode) =>
                onChange({ ...agent, context_budget: mode === "auto" ? "auto" : FIXED_BUDGET })
              }
            >
              <SelectTrigger id="agent-context_budget" className="w-full sm:w-64">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="auto">{t("settings.context.budgetAuto")}</SelectItem>
                <SelectItem value="fixed">{t("settings.context.budgetFixed")}</SelectItem>
              </SelectContent>
            </Select>
            <FieldDescription>{t("settings.context.context_budgetHint")}</FieldDescription>
          </Field>
          {typeof agent.context_budget === "number" && (
            <Field>
              <FieldLabel htmlFor="agent-context_budget_tokens">{t("settings.context.context_budgetTokens")}</FieldLabel>
              <BoundedNumberInput
                id="agent-context_budget_tokens"
                value={agent.context_budget}
                {...budget}
                onChange={(n) => n !== null && onChange({ ...agent, context_budget: n })}
              />
              <FieldDescription>{t("settings.context.context_budgetTokensHint", budget)}</FieldDescription>
            </Field>
          )}
          {!fixed && number("context_percent")}
          {!fixed && number("default_context_window")}
          {number("history_messages")}
          {number("soft_compact_percent")}
          {number("summary_keep_messages")}
          {number("active_skills_chars")}
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
