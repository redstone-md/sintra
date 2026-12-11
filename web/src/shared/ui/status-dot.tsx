import { cn } from "cn"

export type Tone = "success" | "live" | "warning" | "danger" | "pending" | "muted"

const TONES = {
  success: "bg-success",
  live: "bg-success",
  warning: "bg-warning",
  danger: "bg-destructive",
  pending: "bg-warning motion-safe:animate-pulse",
  muted: "bg-muted-foreground/40",
} as const satisfies Record<Tone, string>

/**
 * A small coloured dot for a live state; the text next to it names the state.
 * `live` adds a slow ring for something running right now, such as the gateway
 * or a connected bot; it stops when the system asks for reduced motion.
 */
export function StatusDot({ tone, className }: { tone: Tone; className?: string }) {
  const dot = <span aria-hidden className={cn("inline-block size-2 shrink-0 rounded-full", TONES[tone], className)} />
  if (tone !== "live") return dot
  return (
    <span aria-hidden className="relative inline-flex size-2 shrink-0">
      <span className="absolute inline-flex size-full rounded-full bg-success/60 [animation-duration:2.4s] motion-safe:animate-ping" />
      {dot}
    </span>
  )
}
