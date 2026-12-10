import { useCallback, useEffect, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import type { Recognition, RecognitionSettings } from "@/shared/api/recognition-schema"
import type { KeySource } from "@/shared/api/schema"
import { errorText } from "@/shared/lib/notify"

/** The final-transcript settings: load, save, and the key's state after storing it. */
export function useRecognition() {
  const client = useClient()
  const [saved, setSaved] = useState<Recognition | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)

  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let cancelled = false
    client.recognition().then(
      (data) => !cancelled && setSaved(data),
      (e: unknown) => !cancelled && setError(errorText(e)),
    )
    return () => {
      cancelled = true
    }
  }, [client, attempt])

  const reload = useCallback(() => {
    setError(null)
    setAttempt((n) => n + 1)
  }, [])

  const save = useCallback(
    async (settings: RecognitionSettings): Promise<boolean> => {
      setError(null)
      setSaving(true)
      try {
        setSaved(await client.saveRecognition(settings))
        return true
      } catch (e) {
        setError(errorText(e))
        return false
      } finally {
        setSaving(false)
      }
    },
    [client],
  )

  const setKeySource = useCallback((source: KeySource) => {
    setSaved((current) => current && { ...current, key_source: source })
  }, [])

  return { saved, error, saving, save, reload, setKeySource }
}

export type RecognitionState = ReturnType<typeof useRecognition>
