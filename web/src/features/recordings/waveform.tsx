import { useMemo, type KeyboardEvent, type PointerEvent } from "react"
import { cn } from "cn"

const BARS = 160
// Arrow keys move the position by this share of the recording.
const KEY_STEP = 0.02

type WaveformProps = {
  peaks: Uint8Array | undefined
  /** Played share, 0 to 1. */
  progress: number
  onSeek: (share: number) => void
  label: string
  /** Dims the layer when it is muted or another layer is soloed. */
  quiet?: boolean
  className?: string
}

/** Loudest peak in each of BARS equal slices, as 0..1 heights. */
function bars(peaks: Uint8Array | undefined): number[] {
  if (!peaks || peaks.length === 0) return Array.from({ length: BARS }, () => 0)
  const slice = peaks.length / BARS
  return Array.from({ length: BARS }, (_, bar) => {
    let loudest = 0
    const end = Math.max(Math.floor((bar + 1) * slice), Math.floor(bar * slice) + 1)
    for (let i = Math.floor(bar * slice); i < end && i < peaks.length; i += 1) loudest = Math.max(loudest, peaks[i])
    return loudest / 255
  })
}

/**
 * The layer's loudness over time, drawn from the recorder's peak file (one
 * byte per 100 ms) instead of decoding the audio, so long recordings stay
 * cheap; a click or the arrow keys seek.
 */
export function Waveform({ peaks, progress, onSeek, label, quiet = false, className }: WaveformProps) {
  const heights = useMemo(() => bars(peaks), [peaks])
  const played = Math.round(progress * BARS)

  const pointer = (event: PointerEvent<HTMLDivElement>) => {
    const box = event.currentTarget.getBoundingClientRect()
    onSeek(Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)))
  }
  const key = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = { ArrowLeft: -KEY_STEP, ArrowRight: KEY_STEP, Home: -1, End: 1 }[event.key]
    if (step === undefined) return
    event.preventDefault()
    onSeek(Math.min(1, Math.max(0, progress + step)))
  }

  return (
    <div
      role="slider"
      tabIndex={0}
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(progress * 100)}
      onPointerDown={pointer}
      onKeyDown={key}
      className={cn(
        "h-10 w-full min-w-0 cursor-pointer rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring/50",
        quiet && "opacity-40",
        className,
      )}
    >
      <svg viewBox={`0 0 ${BARS} 100`} preserveAspectRatio="none" className="size-full" aria-hidden>
        {heights.map((height, bar) => {
          const h = Math.max(4, height * 100)
          return (
            <rect
              key={bar}
              x={bar + 0.15}
              y={(100 - h) / 2}
              width={0.7}
              height={h}
              rx={0.3}
              className={bar < played ? "fill-primary" : "fill-muted-foreground/35"}
            />
          )
        })}
      </svg>
    </div>
  )
}
