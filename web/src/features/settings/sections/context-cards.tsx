import { useTranslation } from "react-i18next"
import { GaugeIcon, HistoryIcon } from "lucide-react"

import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { CONTEXT_LIMITS, type Draft } from "@/features/settings/domain/draft"
import { BoundedNumberInput } from "@/features/settings/sections/bounded-number-input"
import { SettingsCard } from "@/shared/ui/settings-card"

type Agent = Draft["agent"]
type Limited = Exclude<keyof typeof CONTEXT_LIMITS, "context_budget">
type AgentProps = { agent: Agent; onChange: (agent: Agent) => void }

/** A fixed budget the select starts from, the old default. */
const FIXED_BUDGET = 6000

/** One bounded number of `[agent]`, labelled and hinted from the context strings. */
function ContextNumber({ name, agent, onChange }: AgentProps & { name: Limited }) {
  const { t } = useTranslation()
  const { min, max } = CONTEXT_LIMITS[name]
  return (
    <Field>
      <FieldLabel htmlFor={`agent-${name}`}>{t(`settings.context.${name}`)}</FieldLabel>
      <BoundedNumberInput
        id={`agent-${name}`}
        value={agent[name]}
        min={min}
        max={max}
        onChange={(n) => n !== null && onChange({ ...agent, [name]: n })}
      />
      <FieldDescription>{t(`settings.context.${name}Hint`, { min, max })}</FieldDescription>
    </Field>
  )
}

/** How many tokens of the model's window a reply may fill: the budget and its inputs. */
export function ContextBudgetCard(props: AgentProps) {
  const { t } = useTranslation()
  const { agent, onChange } = props
  const budget = CONTEXT_LIMITS.context_budget
  const fixed = agent.context_budget !== "auto"
  return (
    <SettingsCard icon={GaugeIcon} title={t("settings.context.title")} description={t("settings.context.description")}>
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="agent-context_budget">{t("settings.context.context_budget")}</FieldLabel>
          <Select
            value={fixed ? "fixed" : "auto"}
            onValueChange={(mode) => onChange({ ...agent, context_budget: mode === "auto" ? "auto" : FIXED_BUDGET })}
          >
            <SelectTrigger id="agent-context_budget" className="w-full">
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
        {!fixed && <ContextNumber name="context_percent" {...props} />}
        {!fixed && <ContextNumber name="default_context_window" {...props} />}
        <ContextNumber name="active_skills_chars" {...props} />
      </FieldGroup>
    </SettingsCard>
  )
}

/** How many messages are carried and when older ones are summarized. */
export function HistoryCard(props: AgentProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard
      icon={HistoryIcon}
      title={t("layout.cards.history.title")}
      description={t("layout.cards.history.description")}
    >
      <FieldGroup>
        <ContextNumber name="history_messages" {...props} />
        <ContextNumber name="soft_compact_percent" {...props} />
        <ContextNumber name="summary_keep_messages" {...props} />
      </FieldGroup>
    </SettingsCard>
  )
}
