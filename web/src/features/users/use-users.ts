import { useCallback, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { Users } from "@/shared/api/users-schema"
import { notifyError } from "@/shared/lib/notify"
import { useResource, type Resource } from "@/shared/lib/use-resource"

export type UsersState = {
  resource: Resource<Users>
  reload: () => void
  /** Runs a change and shows the file as the gateway saved it; `false` when it failed. */
  apply: (change: Promise<Users>, done?: () => void) => Promise<boolean>
  /** Shows a file the caller saved and checked for errors itself. */
  replace: (users: Users) => void
}

/** acl.toml as the gateway reads it, replaced by the answer of every save. */
export function useUsers(): UsersState {
  const client = useClient()
  const load = useCallback(() => client.users.view(), [client])
  const [resource, reload] = useResource(load)
  const [saved, setSaved] = useState<Users | null>(null)

  const apply = useCallback(async (change: Promise<Users>, done?: () => void) => {
    try {
      setSaved(await change)
      done?.()
      return true
    } catch (e) {
      notifyError(e)
      return false
    }
  }, [])
  const reloadAll = useCallback(() => {
    setSaved(null)
    reload()
  }, [reload])
  const current: Resource<Users> = saved ? { state: "ready", data: saved } : resource
  return { resource: current, reload: reloadAll, apply, replace: setSaved }
}
