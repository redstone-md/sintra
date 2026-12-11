import type { ReactNode } from "react"
import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { DotPattern } from "@/components/ui/dot-pattern"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"

type EmptyStateProps = {
  icon: LucideIcon
  title: string
  description?: ReactNode
  action?: ReactNode
  className?: string
  /** A dashed frame over a faint dot grid when the state stands alone on the page rather than inside a card. */
  framed?: boolean
  /** Red icon tile, for a failure rather than an absence. */
  tone?: "default" | "danger"
}

/** Nothing to show yet: what is missing and how to get it. */
export function EmptyState({ icon: Icon, title, description, action, className, framed = false, tone = "default" }: EmptyStateProps) {
  return (
    <Empty className={cn(framed && "relative overflow-hidden border border-dashed bg-card/40 py-12", className)}>
      {framed && (
        <DotPattern
          width={18}
          height={18}
          className="text-muted-foreground/25 [mask-image:radial-gradient(320px_circle_at_center,white,transparent)]"
        />
      )}
      <EmptyHeader className="relative">
        <EmptyMedia
          variant="icon"
          className={cn(
            "size-11 rounded-xl ring-4 [&_svg:not([class*='size-'])]:size-5",
            tone === "danger" ? "bg-destructive/10 text-destructive ring-destructive/5" : "bg-primary/10 text-primary ring-primary/5",
          )}
        >
          <Icon />
        </EmptyMedia>
        <EmptyTitle>{title}</EmptyTitle>
        {description && <EmptyDescription>{description}</EmptyDescription>}
      </EmptyHeader>
      {action && <EmptyContent className="relative">{action}</EmptyContent>}
    </Empty>
  )
}
