import { useCallback, useEffect, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { ChatReply } from "@/shared/api/agent-schema"

export type ChatEntry =
  | { id: number; role: "user"; text: string }
  | { id: number; role: "assistant"; reply: ChatReply }

type Stored = { session: string | null; entries: ChatEntry[] }

// Per tab: the gateway keeps sessions in memory, so a new tab starts afresh.
const STORAGE_KEY = "sintra.chat"

function load(): Stored {
  try {
    const raw = sessionStorage.getItem(STORAGE_KEY)
    if (raw) return JSON.parse(raw) as Stored
  } catch {
    // A corrupt entry is dropped below.
  }
  return { session: null, entries: [] }
}

/** One conversation with the agent through `POST /api/v1/chat`. */
export function useChat() {
  const client = useClient()
  const [stored, setStored] = useState<Stored>(load)
  const [pending, setPending] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(stored))
  }, [stored])

  const send = useCallback(
    async (text: string) => {
      const message = text.trim()
      if (!message || pending) return
      const id = Date.now()
      setStored((s) => ({ ...s, entries: [...s.entries, { id, role: "user", text: message }] }))
      setPending(true)
      setError(null)
      try {
        const reply = await client.chat(message, stored.session)
        setStored((s) => ({
          session: reply.session,
          entries: [...s.entries, { id: id + 1, role: "assistant", reply }],
        }))
      } catch (e) {
        setError(e instanceof Error ? e.message : String(e))
      } finally {
        setPending(false)
      }
    },
    [client, pending, stored.session],
  )

  const reset = useCallback(async () => {
    const session = stored.session
    setStored({ session: null, entries: [] })
    setError(null)
    // Forgetting the server copy is best effort: an unknown session is fine.
    if (session) await client.resetChat(session).catch(() => undefined)
  }, [client, stored.session])

  return { entries: stored.entries, pending, error, send, reset }
}
