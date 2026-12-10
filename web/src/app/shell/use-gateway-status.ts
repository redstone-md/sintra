import { useEffect, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { Status } from "@/shared/api/schema"

// The header only shows whether the gateway answers; a slow poll is enough for that.
const POLL_MS = 15000

export type GatewayHealth = { state: "checking" } | { state: "online"; status: Status } | { state: "offline" }

/** Polls `GET /api/v1/status` for the header badge. */
export function useGatewayStatus(): GatewayHealth {
  const client = useClient()
  const [health, setHealth] = useState<GatewayHealth>({ state: "checking" })

  useEffect(() => {
    const controller = new AbortController()
    const poll = () =>
      client.status(AbortSignal.any([controller.signal, AbortSignal.timeout(POLL_MS)])).then(
        (status) => !controller.signal.aborted && setHealth({ state: "online", status }),
        () => !controller.signal.aborted && setHealth({ state: "offline" }),
      )
    void poll()
    const timer = window.setInterval(() => void poll(), POLL_MS)
    return () => {
      controller.abort()
      window.clearInterval(timer)
    }
  }, [client])

  return health
}
