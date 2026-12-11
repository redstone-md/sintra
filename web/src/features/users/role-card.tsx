import { useTranslation } from "react-i18next"
import { ShieldIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import { Button } from "@/components/ui/button"
import type { RoleView } from "@/shared/api/users-schema"
import { SettingsCard } from "@/shared/ui/settings-card"

/** One role: who holds it and which capabilities the rules give it. */
export function RoleCard({ role, names }: { role: RoleView; names: Record<string, string> }) {
  const { t } = useTranslation()
  const allowed = role.access.filter((a) => a.decision === "allow")
  const confirmed = role.access.filter((a) => a.decision === "confirm")
  const denied = role.access.filter((a) => a.decision === "deny")
  const holders = role.people.map((id) => names[id] ?? id)

  return (
    <SettingsCard
      icon={ShieldIcon}
      title={<span className="font-mono">{role.name}</span>}
      description={
        holders.length > 0 || role.guests
          ? [...holders, ...(role.guests ? [t("users.access.guests")] : [])].join(", ")
          : t("users.access.nobody")
      }
      action={
        <Badge variant="secondary">
          {t("users.access.count", { allowed: allowed.length, total: role.access.length })}
        </Badge>
      }
    >
      <div className="flex flex-col gap-3 text-sm">
        {allowed.length === 0 && confirmed.length === 0 && <p className="text-muted-foreground">{t("users.access.none")}</p>}
        <Capabilities label={t("users.access.allowed")} items={allowed.map((a) => a.capability)} variant="outline" />
        <Capabilities label={t("users.access.confirmed")} items={confirmed.map((a) => a.capability)} variant="secondary" />
        {denied.length > 0 && (
          <Collapsible>
            <CollapsibleTrigger asChild>
              <Button variant="link" size="sm" className="h-auto p-0">
                {t("users.access.showDenied", { count: denied.length })}
              </Button>
            </CollapsibleTrigger>
            <CollapsibleContent className="pt-2">
              <Capabilities items={denied.map((a) => a.capability)} variant="ghost" />
            </CollapsibleContent>
          </Collapsible>
        )}
      </div>
    </SettingsCard>
  )
}

type CapabilitiesProps = { label?: string; items: string[]; variant: "outline" | "secondary" | "ghost" }

function Capabilities({ label, items, variant }: CapabilitiesProps) {
  if (items.length === 0) return null
  return (
    <div className="flex flex-col gap-1.5">
      {label && <span className="text-xs font-medium text-muted-foreground">{label}</span>}
      <div className="flex flex-wrap gap-1">
        {items.map((item) => (
          <Badge key={item} variant={variant} className="font-mono">
            {item}
          </Badge>
        ))}
      </div>
    </div>
  )
}
