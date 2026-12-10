import { useCallback, useEffect, useRef, useState } from "react"

import { notifyError } from "@/shared/lib/notify"

/** Where a preview's audio comes from: a remote URL or a blob fetched with the token. */
export type AudioSource = () => Promise<string | Blob>

export type Player = {
  /** Key of the preview playing now, or null. */
  playing: string | null
  /** Plays `key`, or stops it when it is already playing; one preview at a time. */
  toggle: (key: string, source: AudioSource) => void
}

/** One shared `<audio>` for the page's previews; blob URLs are revoked when replaced. */
export function usePlayer(): Player {
  const audio = useRef<HTMLAudioElement | null>(null)
  const objectUrl = useRef<string | null>(null)
  // Bumped on every stop, so a preview still loading does not start after another was chosen.
  const generation = useRef(0)
  const [playing, setPlaying] = useState<string | null>(null)

  const stop = useCallback(() => {
    generation.current += 1
    audio.current?.pause()
    audio.current = null
    if (objectUrl.current) URL.revokeObjectURL(objectUrl.current)
    objectUrl.current = null
    setPlaying(null)
  }, [])

  useEffect(() => stop, [stop])

  const toggle = useCallback(
    (key: string, source: AudioSource) => {
      const again = playing === key
      stop()
      if (again) return
      setPlaying(key)
      const mine = generation.current
      void (async () => {
        try {
          const loaded = await source()
          if (mine !== generation.current) return
          const url = typeof loaded === "string" ? loaded : URL.createObjectURL(loaded)
          if (typeof loaded !== "string") objectUrl.current = url
          const element = new Audio(url)
          element.onended = () => setPlaying((current) => (current === key ? null : current))
          audio.current = element
          await element.play()
        } catch (e) {
          setPlaying(null)
          notifyError(e)
        }
      })()
    },
    [playing, stop],
  )

  return { playing, toggle }
}
