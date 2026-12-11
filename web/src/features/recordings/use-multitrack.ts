import { useCallback, useEffect, useRef, useState } from "react"

import type { RecordingsClient } from "@/shared/api/recordings-client"
import type { Layer, Recording } from "@/shared/api/recordings-schema"

/** What the listener set for one layer. */
export type TrackMix = { volume: number; muted: boolean; solo: boolean }

export type Multitrack = {
  /** False until every layer's audio and peaks arrived. */
  ready: boolean
  error: unknown
  playing: boolean
  /** Playback position in milliseconds. */
  position: number
  peaks: Record<string, Uint8Array>
  mix: Record<string, TrackMix>
  toggle: () => void
  seek: (ms: number) => void
  change: (layer: string, change: Partial<TrackMix>) => void
}

// Layers drift apart a little while playing; past this they are pulled back to the clock layer.
const DRIFT_SECONDS = 0.08
const DEFAULT_MIX: TrackMix = { volume: 1, muted: false, solo: false }

/** The volume a layer plays at: silent when muted or when another layer is soloed. */
function audible(mix: TrackMix, anySolo: boolean): number {
  return mix.muted || (anySolo && !mix.solo) ? 0 : mix.volume
}

/**
 * Plays every layer of a recording in step, one `<audio>` per layer, so each
 * can be muted, soloed or turned down. Layers share one timeline because the
 * recorder pads them with silence from the start, so positions line up.
 */
export function useMultitrack(client: RecordingsClient, recording: Recording, layers: Layer[]): Multitrack {
  const elements = useRef<Map<string, HTMLAudioElement>>(new Map())
  const [ready, setReady] = useState(false)
  const [error, setError] = useState<unknown>(null)
  const [playing, setPlaying] = useState(false)
  const [position, setPosition] = useState(0)
  const [peaks, setPeaks] = useState<Record<string, Uint8Array>>({})
  const [mix, setMix] = useState<Record<string, TrackMix>>(() =>
    Object.fromEntries(layers.map((layer) => [layer.id, DEFAULT_MIX])),
  )

  useEffect(() => {
    let cancelled = false
    const urls: string[] = []
    const loaded = new Map<string, HTMLAudioElement>()
    void (async () => {
      try {
        const tracks = await Promise.all(
          layers.map(async (layer) => {
            const [blob, peak] = await Promise.all([
              client.audio(recording.id, layer.id),
              client.peaks(recording.id, layer.id),
            ])
            return { layer, blob, peak }
          }),
        )
        if (cancelled) return
        for (const { layer, blob } of tracks) {
          const url = URL.createObjectURL(blob)
          urls.push(url)
          const element = new Audio(url)
          element.preload = "auto"
          loaded.set(layer.id, element)
        }
        elements.current = loaded
        setPeaks(Object.fromEntries(tracks.map(({ layer, peak }) => [layer.id, peak])))
        setReady(true)
      } catch (e) {
        if (!cancelled) setError(e)
      }
    })()
    return () => {
      cancelled = true
      loaded.forEach((element) => element.pause())
      urls.forEach((url) => URL.revokeObjectURL(url))
      elements.current = new Map()
    }
  }, [client, recording.id, layers])

  // Volumes follow the mix settings whenever they change.
  useEffect(() => {
    const anySolo = Object.values(mix).some((track) => track.solo)
    elements.current.forEach((element, id) => {
      element.volume = audible(mix[id] ?? DEFAULT_MIX, anySolo)
    })
  }, [mix, ready])

  // While playing, the first layer is the clock: the others follow it and the position tracks it.
  useEffect(() => {
    if (!playing) return
    let frame = 0
    const tick = () => {
      const [clock, ...rest] = elements.current.values()
      if (clock) {
        const now = clock.currentTime
        for (const element of rest) {
          if (Math.abs(element.currentTime - now) > DRIFT_SECONDS) element.currentTime = now
        }
        setPosition(now * 1000)
        if (clock.ended || now * 1000 >= recording.duration_ms) {
          elements.current.forEach((element) => element.pause())
          setPlaying(false)
          return
        }
      }
      frame = requestAnimationFrame(tick)
    }
    frame = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(frame)
  }, [playing, recording.duration_ms])

  const seek = useCallback((ms: number) => {
    const seconds = Math.max(0, ms) / 1000
    elements.current.forEach((element) => {
      element.currentTime = seconds
    })
    setPosition(seconds * 1000)
  }, [])

  const toggle = useCallback(() => {
    const all = [...elements.current.values()]
    if (playing) {
      all.forEach((element) => element.pause())
      setPlaying(false)
      return
    }
    const from = position >= recording.duration_ms ? 0 : position
    all.forEach((element) => {
      element.currentTime = from / 1000
    })
    Promise.all(all.map((element) => element.play()))
      .then(() => setPlaying(true))
      .catch((e: unknown) => {
        all.forEach((element) => element.pause())
        setError(e)
      })
  }, [playing, position, recording.duration_ms])

  const change = useCallback((layer: string, update: Partial<TrackMix>) => {
    setMix((current) => ({ ...current, [layer]: { ...(current[layer] ?? DEFAULT_MIX), ...update } }))
  }, [])

  return { ready, error, playing, position, peaks, mix, toggle, seek, change }
}
