/** Capability globs from the text box: one per line or comma separated. */
export function parseAllow(text: string): string[] {
  return text
    .split(/[\n,]/)
    .map((s) => s.trim())
    .filter(Boolean)
}
