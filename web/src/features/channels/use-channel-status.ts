import { useCallback, useEffect, useRef, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { ChannelStatus } from "@/shared/api/schema"

// The supervisor reconciles every few seconds, so a faster poll would only repeat itself.
const POLL_MS = 3000

export type ChannelStatusFeed = {
  /** Latest states, or `null` before the first answer. */
  channels: ChannelStatus[] | null
  /** Whether the last poll failed; the previous states stay shown. */
  stale: boolean
  /** Polls at once, for example after a token was stored. */
  refresh: () => void
}

/** Live channel states from `GET /api/v1/status`, polled while mounted. */
export function useChannelStatus(): ChannelStatusFeed {
  const client = useClient()
  const [channels, setChannels] = useState<ChannelStatus[] | null>(null)
  const [stale, setStale] = useState(false)
  const alive = useRef(true)
  // Polls overlap (the timer, a stored token, a save); only the newest answer may land.
  const issued = useRef(0)
  const applied = useRef(0)

  const refresh = useCallback(() => {
    const request = ++issued.current
    const current = () => {
      if (!alive.current || request < applied.current) return false
      applied.current = request
      return true
    }
    client.status().then(
      (status) => {
        if (!current()) return
        setChannels(status.channels)
        setStale(false)
      },
      () => current() && setStale(true),
    )
  }, [client])

  useEffect(() => {
    alive.current = true
    refresh()
    const timer = window.setInterval(refresh, POLL_MS)
    return () => {
      alive.current = false
      window.clearInterval(timer)
    }
  }, [refresh])

  return { channels, stale, refresh }
}
