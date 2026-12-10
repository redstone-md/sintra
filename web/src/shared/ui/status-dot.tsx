import { cn } from "cn"

export type Tone = "success" | "warning" | "danger" | "pending" | "muted"

const TONES = {
  success: "bg-success",
  warning: "bg-warning",
  danger: "bg-destructive",
  pending: "bg-warning motion-safe:animate-pulse",
  muted: "bg-muted-foreground/40",
} as const satisfies Record<Tone, string>

/** A small coloured dot for a live state; the text next to it names the state. */
export function StatusDot({ tone, className }: { tone: Tone; className?: string }) {
  return <span aria-hidden className={cn("inline-block size-2 shrink-0 rounded-full", TONES[tone], className)} />
}
