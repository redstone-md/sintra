import { useCallback, useEffect, useMemo, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import {
  keySourcesOf,
  sameConfig,
  toDraft,
  toInput,
  type Draft,
  type KeySources,
} from "@/features/settings/domain/draft"
import { ApiError } from "@/shared/api/client"
import type { ConfigView, KeySource } from "@/shared/api/schema"

const SAVED_NOTICE_MS = 3000

/** One draft for the whole configuration, saved with a single PUT. */
export function useSettings(initial: ConfigView) {
  const client = useClient()
  const [view, setView] = useState(initial)
  const [base, setBase] = useState<Draft>(() => toDraft(initial))
  const [draft, setDraft] = useState<Draft>(base)
  const [keySources, setKeySources] = useState<KeySources>(() => keySourcesOf(initial))
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [justSaved, setJustSaved] = useState(false)

  useEffect(() => {
    if (!justSaved) return
    const timer = window.setTimeout(() => setJustSaved(false), SAVED_NOTICE_MS)
    return () => window.clearTimeout(timer)
  }, [justSaved])

  const update = useCallback((patch: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...patch }))
    setJustSaved(false)
  }, [])

  const reset = useCallback(() => {
    setDraft(base)
    setError(null)
  }, [base])

  const save = useCallback(async () => {
    setSaving(true)
    setError(null)
    try {
      const next = await client.saveConfig(toInput(draft))
      const nextDraft = toDraft(next)
      setView(next)
      setBase(nextDraft)
      setDraft(nextDraft)
      setKeySources(keySourcesOf(next))
      setJustSaved(true)
    } catch (e) {
      setError(e instanceof ApiError ? e.message : String(e))
    } finally {
      setSaving(false)
    }
  }, [client, draft])

  // Keys are stored at once, outside the draft; an environment variable keeps winning.
  const setKeySource = useCallback((env: string, stored: boolean) => {
    setKeySources((current) => {
      const now: KeySource = current[env] === "env" ? "env" : stored ? "file" : null
      return { ...current, [env]: now }
    })
  }, [])

  const dirty = useMemo(() => !sameConfig(draft, base), [draft, base])
  return { view, draft, update, reset, save, dirty, saving, error, justSaved, keySources, setKeySource }
}
