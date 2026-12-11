import type { Point, Series } from "@/features/metrics/api/metrics-schema"

export type Row = { t: number; [key: string]: number | null }

/** A column of a chart: which series feeds it and how a bucket becomes a number. */
export type Column = { key: string; series: Series | undefined; value: (point: Point, step: number) => number | null }

/** Rows for recharts, one per bucket start, with each column's value or null for a gap. */
export function toRows(columns: Column[]): Row[] {
  const byTime = new Map<number, Row>()
  for (const { key, series, value } of columns) {
    if (!series) continue
    for (const point of series.points) {
      let row = byTime.get(point.t)
      if (!row) {
        row = { t: point.t }
        byTime.set(point.t, row)
      }
      row[key] = value(point, series.step)
    }
  }
  return [...byTime.values()].sort((a, b) => a.t - b.t)
}

/**
 * Drops buckets before the first value. A stacked chart draws gaps as zero,
 * which would read as "used nothing" for the time before Sintra started.
 */
export function trimLeading(rows: Row[], keys: string[]): Row[] {
  const first = rows.findIndex((row) => keys.some((key) => row[key] != null))
  return first < 0 ? [] : rows.slice(first)
}

/** Merges a histogram's buckets over the window: count and count-weighted percentiles. */
export function overall(series: Series | undefined): { n: number; p50: number | null; p90: number | null } {
  let n = 0
  let p50 = 0
  let p90 = 0
  for (const point of series?.points ?? []) {
    const count = point.n ?? 0
    if (count === 0 || point.p50 == null || point.p90 == null) continue
    n += count
    p50 += point.p50 * count
    p90 += point.p90 * count
  }
  return n === 0 ? { n, p50: null, p90: null } : { n, p50: p50 / n, p90: p90 / n }
}

/** Sum of a counter over the window. */
export function total(series: Series | undefined): number {
  return (series?.points ?? []).reduce((sum, p) => sum + (p.v ?? 0), 0)
}

/** The newest value of a gauge. */
export function latest(series: Series | undefined): number | null {
  const points = series?.points ?? []
  for (let i = points.length - 1; i >= 0; i -= 1) {
    if (points[i].v != null) return points[i].v ?? null
  }
  return null
}
