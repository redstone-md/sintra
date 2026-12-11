import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"

import { useClient } from "@/features/auth/session-context"
import { displayName } from "@/features/users/domain/person-draft"
import { RoleCard } from "@/features/users/role-card"
import { RulesCard } from "@/features/users/rules-card"
import type { Person, Roles, Rule } from "@/shared/api/users-schema"
import { notifySuccess } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { MasonryGrid } from "@/shared/ui/masonry-grid"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** What each role may use, and the rules that decide it. */
export function RolesTab({ people }: { people: Person[] }) {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.users.roles(), [client])
  const [resource, reload] = useResource(load)
  const [saved, setSaved] = useState<Roles | null>(null)
  const names = Object.fromEntries(people.map((p) => [p.id, displayName(p)]))

  if (resource.state === "loading") return <PageSkeleton blocks={["h-48", "h-48", "h-96"]} />
  if (resource.state === "error") return <LoadError error={resource.error} onRetry={reload} />
  const roles = saved ?? resource.data
  const save = async (rules: Rule[]) => {
    setSaved(await client.users.saveRules(rules))
    notifySuccess(t("users.rules.saved"))
  }
  return (
    <div className="flex flex-col gap-4">
      <MasonryGrid>
        {roles.roles.map((role) => (
          <RoleCard key={role.name} role={role} names={names} />
        ))}
      </MasonryGrid>
      <RulesCard
        key={JSON.stringify(roles.rules)}
        rules={roles.rules}
        knownRoles={roles.roles.map((r) => r.name)}
        onSave={save}
      />
    </div>
  )
}
