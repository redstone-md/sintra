import { useCallback } from "react"

import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { FactTable } from "@/features/memory/fact-table"
import { ProfileForm } from "@/features/memory/profile-form"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"

/** One person's profile and facts. */
export function PersonMemoryCard({ id }: { id: string }) {
  const client = useClient()
  const load = useCallback(() => client.personMemory(id), [client, id])
  const [resource, reload] = useResource(load)

  if (resource.state === "loading") return <Skeleton className="h-96" aria-busy="true" />
  if (resource.state === "error") return <LoadError error={resource.error} onRetry={reload} />
  const memory = resource.data
  return (
    // Bento: the profile form beside the wider fact table.
    <BentoGrid columns={3}>
      <BentoTile>
        <ProfileForm id={id} saved={memory.profile} aclTimezone={memory.acl_timezone} />
      </BentoTile>
      <BentoTile size="wide">
        <FactTable id={id} facts={memory.facts} onChanged={reload} />
      </BentoTile>
    </BentoGrid>
  )
}
