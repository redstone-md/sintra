import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ListOrderedIcon, PlusIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { FieldError } from "@/components/ui/field"
import { RuleRow } from "@/features/users/rule-row"
import type { Rule } from "@/shared/api/users-schema"
import { errorText } from "@/shared/lib/notify"
import { SettingsCard } from "@/shared/ui/settings-card"

type RulesCardProps = {
  rules: Rule[]
  knownRoles: string[]
  onSave: (rules: Rule[]) => Promise<void>
}

const NEW_RULE: Rule = { roles: [], allow: [], min_assurance: "room", confirm: "none", max_audience: null }

/** The ordered rules of acl.toml: the first rule whose role and capability match decides. */
export function RulesCard({ rules, knownRoles, onSave }: RulesCardProps) {
  const { t } = useTranslation()
  const [draft, setDraft] = useState(rules)
  // Bumped on save and reset so the uncontrolled capability boxes show the saved text.
  const [version, setVersion] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const dirty = JSON.stringify(draft) !== JSON.stringify(rules)
  const incomplete = draft.some((r) => r.roles.length === 0 || r.allow.length === 0)

  const move = (from: number, to: number) =>
    setDraft((d) => {
      const next = [...d]
      const [rule] = next.splice(from, 1)
      next.splice(to, 0, rule)
      return next
    })
  const save = async () => {
    setBusy(true)
    setError(null)
    try {
      await onSave(draft)
      setVersion((v) => v + 1)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <SettingsCard icon={ListOrderedIcon} title={t("users.rules.title")} description={t("users.rules.hint")}>
      <div className="flex flex-col gap-3">
        {draft.map((rule, index) => (
          <RuleRow
            key={`${version}-${index}-${draft.length}`}
            index={index}
            count={draft.length}
            rule={rule}
            knownRoles={knownRoles}
            onChange={(next) => setDraft((d) => d.map((r, i) => (i === index ? next : r)))}
            onMove={(to) => move(index, to)}
            onRemove={() => setDraft((d) => d.filter((_, i) => i !== index))}
          />
        ))}
        {incomplete && <FieldError>{t("users.rules.incomplete")}</FieldError>}
        {error && <FieldError>{error}</FieldError>}
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="outline" size="sm" onClick={() => setDraft((d) => [...d, NEW_RULE])}>
            <PlusIcon />
            {t("users.rules.add")}
          </Button>
          <div className="ml-auto flex gap-2">
            <Button
              variant="ghost"
              size="sm"
              disabled={!dirty || busy}
              onClick={() => {
                setDraft(rules)
                setVersion((v) => v + 1)
              }}
            >
              {t("users.discard")}
            </Button>
            <Button size="sm" disabled={!dirty || incomplete || busy} onClick={() => void save()}>
              {busy ? t("users.saving") : t("users.save")}
            </Button>
          </div>
        </div>
      </div>
    </SettingsCard>
  )
}
