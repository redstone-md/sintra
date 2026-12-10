import { useCallback, useEffect, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { McpView } from "@/shared/api/extensions-schema"

/** How often server states refresh while the page is open. */
const REFRESH_MS = 5000

export type McpFeed =
  | { state: "loading" }
  | { state: "error"; error: unknown }
  | { state: "ready"; view: McpView }

/** The servers with their live status, refreshed in the background. */
export function useMcp(): { feed: McpFeed; refresh: () => Promise<void>; apply: (view: McpView) => void } {
  const client = useClient()
  const [feed, setFeed] = useState<McpFeed>({ state: "loading" })

  const refresh = useCallback(async () => {
    try {
      setFeed({ state: "ready", view: await client.mcp() })
    } catch (error) {
      // A failed background refresh keeps the last view on screen.
      setFeed((current) => (current.state === "ready" ? current : { state: "error", error }))
    }
  }, [client])

  useEffect(() => {
    void refresh()
    const timer = window.setInterval(() => void refresh(), REFRESH_MS)
    return () => window.clearInterval(timer)
  }, [refresh])

  const apply = useCallback((view: McpView) => setFeed({ state: "ready", view }), [])
  return { feed, refresh, apply }
}
