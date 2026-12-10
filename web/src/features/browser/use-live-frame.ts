import { useCallback, useEffect, useRef, useState } from "react"

import { useClient } from "@/features/auth/session-context"

/** Time between frames; a screenshot per second keeps a Pi's CPU free. */
const FRAME_MS = 1000
/** Back-off after a failed frame. */
const RETRY_MS = 3000

export type LiveFrame = { src: string | null; failed: boolean; refresh: () => void }

/**
 * Polls the tab's screenshot while the page is visible and not paused, and
 * keeps one object URL alive at a time.
 */
export function useLiveFrame(tabId: string | null, paused: boolean): LiveFrame {
  const client = useClient()
  const [src, setSrc] = useState<string | null>(null)
  const [failed, setFailed] = useState(false)
  const [nudge, setNudge] = useState(0)
  const current = useRef<string | null>(null)

  useEffect(() => {
    if (!tabId || paused) return
    let stopped = false
    let timer: ReturnType<typeof setTimeout> | undefined
    const controller = new AbortController()
    const tick = async () => {
      if (document.visibilityState !== "visible") {
        timer = setTimeout(tick, FRAME_MS)
        return
      }
      try {
        const blob = await client.browser.screenshot(tabId, controller.signal)
        if (stopped) return
        const url = URL.createObjectURL(blob)
        if (current.current) URL.revokeObjectURL(current.current)
        current.current = url
        setSrc(url)
        setFailed(false)
        timer = setTimeout(tick, FRAME_MS)
      } catch {
        if (stopped) return
        setFailed(true)
        timer = setTimeout(tick, RETRY_MS)
      }
    }
    void tick()
    return () => {
      stopped = true
      controller.abort()
      clearTimeout(timer)
    }
  }, [client, tabId, paused, nudge])

  useEffect(
    () => () => {
      if (current.current) URL.revokeObjectURL(current.current)
    },
    [],
  )

  const refresh = useCallback(() => setNudge((n) => n + 1), [])
  return { src, failed, refresh }
}
