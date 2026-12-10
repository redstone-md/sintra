/** Seconds with one decimal, as sounds are short. */
export function seconds(ms: number): string {
  return `${(ms / 1000).toFixed(1)} s`
}
