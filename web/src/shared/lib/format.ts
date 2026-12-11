const UNITS = [
  ["day", 86_400],
  ["hour", 3_600],
  ["minute", 60],
  ["second", 1],
] as const

/** Formats a duration by its largest whole unit: "3 hours", "5 минут". */
export function formatUptime(seconds: number, locale: string): string {
  const [unit, size] = UNITS.find(([, s]) => seconds >= s) ?? UNITS[UNITS.length - 1]
  return new Intl.NumberFormat(locale, { style: "unit", unit, unitDisplay: "long" }).format(
    Math.floor(seconds / size),
  )
}

/** Host part of a URL, for compact tables. */
export function hostOf(url: string): string {
  try {
    return new URL(url).host
  } catch {
    return url
  }
}

/** Token counts in compact form: 131072 → "131K". */
export function formatTokens(tokens: number, locale: string): string {
  return new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 0 }).format(tokens)
}

/** US dollars per million tokens: "$0.15". */
export function formatCost(usd: number, locale: string): string {
  return new Intl.NumberFormat(locale, {
    style: "currency",
    currency: "USD",
    maximumFractionDigits: usd < 1 ? 3 : 2,
  }).format(usd)
}

/** Request latency: "640 ms" below a second, "1.8 s" above. */
export function formatDuration(ms: number, locale: string): string {
  const seconds = ms >= 1000
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit: seconds ? "second" : "millisecond",
    unitDisplay: "short",
    maximumFractionDigits: 1,
  }).format(seconds ? ms / 1000 : ms)
}

/** How long ago an RFC 3339 time was, by its largest whole unit: "5 minutes ago", "2 часа назад". */
export function formatRelative(iso: string, locale: string): string {
  const seconds = Math.max(0, Math.round((Date.now() - Date.parse(iso)) / 1000))
  const [unit, size] = UNITS.find(([, s]) => seconds >= s) ?? UNITS[UNITS.length - 1]
  return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(-Math.floor(seconds / size), unit)
}
