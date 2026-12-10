import type { Job } from "@/shared/api/schedule-schema"

/**
 * A gateway time ("2026-12-10T09:00:00+03:00[Europe/Moscow]") shown in the job's own
 * zone. `Date` does not read the bracketed zone name, so it is cut off first.
 */
export function formatRunTime(value: string, zone: string, locale: string): string {
  const date = new Date(value.replace(/\[.*\]$/, ""))
  if (Number.isNaN(date.getTime())) return value
  const options: Intl.DateTimeFormatOptions = { dateStyle: "medium", timeStyle: "short" }
  try {
    return new Intl.DateTimeFormat(locale, { ...options, timeZone: zone }).format(date)
  } catch {
    // The browser may not know a zone the server does; fall back to the viewer's.
    return new Intl.DateTimeFormat(locale, options).format(date)
  }
}

/** Active jobs first, then the rest by their latest time. */
export function byRelevance(a: Job, b: Job): number {
  const active = Number(b.state === "active") - Number(a.state === "active")
  if (active !== 0) return active
  const when = (job: Job) => job.next_run ?? job.last_run ?? job.created_at
  return a.state === "active" ? when(a).localeCompare(when(b)) : when(b).localeCompare(when(a))
}
