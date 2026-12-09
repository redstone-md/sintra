import { useCallback, useEffect, useRef, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { ChannelStatus } from "@/shared/api/schema"

// The supervisor reconciles every few seconds, so a faster poll would only repeat itself.
const POLL_MS = 3000
// A poll that hangs this long counts as failed, so the states are marked out of date.
const POLL_TIMEOUT_MS = POLL_MS * 2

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
  // Aborted on unmount, cancelling every pending poll.
  const lifetime = useRef(new AbortController())
  const pending = useRef(0)
  // Polls overlap (the timer, a stored token, a save); only the newest answer may land.
  const issued = useRef(0)
  const applied = useRef(0)

  const poll = useCallback(
    (force: boolean) => {
      // The timer waits for a hanging poll instead of piling up connections.
      if (!force && pending.current > 0) return
      const life = lifetime.current.signal
      const request = ++issued.current
      const current = () => {
        if (life.aborted || request < applied.current) return false
        applied.current = request
        return true
      }
      pending.current += 1
      client
        .status(AbortSignal.any([life, AbortSignal.timeout(POLL_TIMEOUT_MS)]))
        .then(
          (status) => {
            if (!current()) return
            setChannels(status.channels)
            setStale(false)
          },
          () => current() && setStale(true),
        )
        .finally(() => {
          pending.current -= 1
        })
    },
    [client],
  )
  const refresh = useCallback(() => poll(true), [poll])

  useEffect(() => {
    const controller = new AbortController()
    lifetime.current = controller
    poll(true)
    const timer = window.setInterval(() => poll(false), POLL_MS)
    return () => {
      controller.abort()
      window.clearInterval(timer)
    }
  }, [poll])

  return { channels, stale, refresh }
}
