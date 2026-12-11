/** Milliseconds as "640 ms" or "1.8 s". */
export function ms(value: number | null | undefined, locale: string): string {
  if (value == null || !Number.isFinite(value)) return "–"
  if (value < 1000) return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(value)} ms`
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(value / 1000)} s`
}

/** Bytes in binary units: "212 MiB". */
export function bytes(value: number | null | undefined, locale: string): string {
  if (value == null || !Number.isFinite(value)) return "–"
  const units = ["B", "KiB", "MiB", "GiB"]
  let size = value
  let unit = 0
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024
    unit += 1
  }
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: size < 10 ? 1 : 0 }).format(size)} ${units[unit]}`
}

/** A percentage: "12.5 %". */
export function percent(value: number | null | undefined, locale: string): string {
  if (value == null || !Number.isFinite(value)) return "–"
  return new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 1 }).format(value / 100)
}

/** A plain count, compact above a thousand. */
export function count(value: number, locale: string): string {
  return new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 1 }).format(value)
}

/** Clock time of a unix second for axis ticks: "14:05" (or "14:05:30" for short windows). */
export function clock(t: number, locale: string, seconds = false): string {
  return new Intl.DateTimeFormat(locale, {
    hour: "2-digit",
    minute: "2-digit",
    second: seconds ? "2-digit" : undefined,
  }).format(t * 1000)
}
