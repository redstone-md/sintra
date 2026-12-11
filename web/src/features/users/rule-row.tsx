import { useTranslation } from "react-i18next"
import { ArrowDownIcon, ArrowUpIcon, Trash2Icon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Item, ItemContent, ItemHeader } from "@/components/ui/item"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Textarea } from "@/components/ui/textarea"
import { parseAllow } from "@/features/users/domain/rules"
import { RolePicker } from "@/features/users/role-picker"
import { ASSURANCES, CONFIRMS, type Rule } from "@/shared/api/users-schema"

type RuleRowProps = {
  index: number
  count: number
  rule: Rule
  knownRoles: string[]
  onChange: (rule: Rule) => void
  onMove: (to: number) => void
  onRemove: () => void
}

/** One `[[rules]]` entry: who, what, and on which conditions. */
export function RuleRow({ index, count, rule, knownRoles, onChange, onMove, onRemove }: RuleRowProps) {
  const { t } = useTranslation()
  const id = `rule-${index}`
  const set = (patch: Partial<Rule>) => onChange({ ...rule, ...patch })

  return (
    <Item variant="outline" className="flex-col items-stretch bg-card">
      <ItemHeader>
        <span className="text-sm font-medium">{t("users.rules.rule", { n: index + 1 })}</span>
        <div className="flex gap-1">
          <Button variant="ghost" size="icon-sm" aria-label={t("users.rules.up")} disabled={index === 0} onClick={() => onMove(index - 1)}>
            <ArrowUpIcon />
          </Button>
          <Button variant="ghost" size="icon-sm" aria-label={t("users.rules.down")} disabled={index === count - 1} onClick={() => onMove(index + 1)}>
            <ArrowDownIcon />
          </Button>
          <Button variant="ghost" size="icon-sm" aria-label={t("users.rules.remove")} title={t("users.rules.remove")} onClick={onRemove}>
            <Trash2Icon />
          </Button>
        </div>
      </ItemHeader>
      <ItemContent className="gap-4">
        <Field>
          <FieldLabel>{t("users.rules.roles")}</FieldLabel>
          <RolePicker known={knownRoles} value={rule.roles} onChange={(roles) => set({ roles })} />
        </Field>
        <Field>
          <FieldLabel htmlFor={`${id}-allow`}>{t("users.rules.allow")}</FieldLabel>
          <Textarea
            id={`${id}-allow`}
            className="font-mono text-xs"
            rows={3}
            defaultValue={rule.allow.join(", ")}
            onBlur={(e) => set({ allow: parseAllow(e.target.value) })}
          />
          <FieldDescription>{t("users.rules.allowHint")}</FieldDescription>
        </Field>
        <div className="grid gap-4 sm:grid-cols-3">
          <Field>
            <FieldLabel htmlFor={`${id}-assurance`}>{t("users.rules.assurance")}</FieldLabel>
            <Select value={rule.min_assurance} onValueChange={(v) => set({ min_assurance: v as Rule["min_assurance"] })}>
              <SelectTrigger id={`${id}-assurance`} className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {ASSURANCES.map((a) => (
                  <SelectItem key={a} value={a}>
                    {t(`users.rules.assurances.${a}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-confirm`}>{t("users.rules.confirm")}</FieldLabel>
            <Select value={rule.confirm} onValueChange={(v) => set({ confirm: v as Rule["confirm"] })}>
              <SelectTrigger id={`${id}-confirm`} className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {CONFIRMS.map((c) => (
                  <SelectItem key={c} value={c}>
                    {t(`users.rules.confirms.${c}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-audience`}>{t("users.rules.audience")}</FieldLabel>
            <Input
              id={`${id}-audience`}
              type="number"
              min={1}
              placeholder={t("users.rules.audienceAny")}
              value={rule.max_audience ?? ""}
              onChange={(e) => set({ max_audience: e.target.value === "" ? null : Math.max(1, Number(e.target.value)) })}
            />
          </Field>
        </div>
      </ItemContent>
    </Item>
  )
}
