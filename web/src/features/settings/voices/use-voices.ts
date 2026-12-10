import { useCallback, useEffect, useRef, useState } from "react"

import { useClient } from "@/features/auth/session-context"
import { ApiError } from "@/shared/api/client"
import type { VoiceSettings, Voices } from "@/shared/api/voices-schema"

const POLL_MS = 1500

function message(error: unknown): string {
  return error instanceof ApiError ? error.message : String(error)
}

/** The voice catalog: downloads polled while they run, one preview playing at a time. */
export function useVoices() {
  const client = useClient()
  const [voices, setVoices] = useState<Voices | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [previewing, setPreviewing] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)
  const audio = useRef<HTMLAudioElement | null>(null)

  const refresh = useCallback(async () => {
    try {
      setVoices(await client.voices())
    } catch (e) {
      setError(message(e))
    }
  }, [client])

  useEffect(() => {
    let cancelled = false
    client.voices().then(
      (data) => !cancelled && setVoices(data),
      (e: unknown) => !cancelled && setError(message(e)),
    )
    return () => {
      cancelled = true
    }
  }, [client])

  const downloading = voices?.voices.some((v) => v.download.state === "running") ?? false
  useEffect(() => {
    if (!downloading) return
    const timer = window.setInterval(() => void refresh(), POLL_MS)
    return () => window.clearInterval(timer)
  }, [downloading, refresh])

  useEffect(() => () => audio.current?.pause(), [])

  const download = useCallback(
    async (name: string) => {
      setError(null)
      try {
        await client.downloadVoice(name)
        await refresh()
      } catch (e) {
        setError(message(e))
      }
    },
    [client, refresh],
  )

  const preview = useCallback(
    async (name: string, rate: number) => {
      setError(null)
      setPreviewing(name)
      audio.current?.pause()
      try {
        const url = URL.createObjectURL(await client.previewVoice(name, rate))
        const player = new Audio(url)
        player.onended = () => URL.revokeObjectURL(url)
        audio.current = player
        await player.play()
      } catch (e) {
        setError(message(e))
      } finally {
        setPreviewing(null)
      }
    },
    [client],
  )

  const save = useCallback(
    async (settings: VoiceSettings): Promise<boolean> => {
      setError(null)
      setSaving(true)
      try {
        setVoices(await client.saveVoiceSettings(settings))
        return true
      } catch (e) {
        setError(message(e))
        return false
      } finally {
        setSaving(false)
      }
    },
    [client],
  )

  return { voices, error, previewing, saving, download, preview, save }
}
