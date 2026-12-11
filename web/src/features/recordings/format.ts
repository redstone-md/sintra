import type { Layer, Recording } from "@/shared/api/recordings-schema"

/** A playback position or length as m:ss, or h:mm:ss past an hour. */
export function clock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const seconds = String(total % 60).padStart(2, "0")
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${seconds}` : `${minutes}:${seconds}`
}

/** File sizes in binary units: "12.4 MB". */
export function size(bytes: number, locale: string): string {
  const units = ["byte", "kilobyte", "megabyte", "gigabyte"] as const
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit: units[unit],
    unitDisplay: "short",
    maximumFractionDigits: unit < 2 ? 0 : 1,
  }).format(value)
}

/** When a recording started, in the browser's time zone. */
export function started(recording: Recording, locale: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(
    new Date(recording.started_at),
  )
}

/** Every byte the recording holds: the mix and its layers. */
export function totalBytes(recording: Recording): number {
  return recording.layers.reduce((sum, layer) => sum + layer.bytes, recording.mix.bytes)
}

/** The people who spoke, in the order they joined. */
export function speakers(recording: Recording): Layer[] {
  return recording.layers.filter((layer) => layer.kind === "speaker")
}
