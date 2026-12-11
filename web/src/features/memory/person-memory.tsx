import { useCallback } from "react"

import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { FactTable } from "@/features/memory/fact-table"
import { ProfileForm } from "@/features/memory/profile-form"
import { useResource } from "@/shared/lib/use-resource"
import { Reveal } from "@/shared/ui/motion"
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
    // The facts lead; the profile sits beside them when the column is wide enough, below them when not.
    <div className="@container min-w-0">
      <div className="grid items-start gap-4 @3xl:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
        <Reveal index={0}>
          <FactTable id={id} facts={memory.facts} onChanged={reload} />
        </Reveal>
        <Reveal index={1}>
          <ProfileForm id={id} saved={memory.profile} aclTimezone={memory.acl_timezone} />
        </Reveal>
      </div>
    </div>
  )
}
