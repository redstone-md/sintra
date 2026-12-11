import type { ReactNode } from "react"
import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Reveal } from "@/shared/ui/motion"
import { StatStrip, type Stat } from "@/shared/ui/stat-strip"

type PageProps = {
  children: ReactNode
  className?: string
  /** Fills the viewport height instead of growing with the content, as the chat does. */
  fill?: boolean
  /** Forms and reading pages use a narrower column. */
  width?: "default" | "narrow" | "wide"
}

const WIDTHS = { default: "max-w-7xl", narrow: "max-w-4xl", wide: "max-w-[96rem]" } as const

/** Content column of a page: one width, padding and rhythm for every route. */
export function Page({ children, className, fill = false, width = "default" }: PageProps) {
  return (
    <div
      className={cn(
        "mx-auto flex w-full flex-col gap-6 px-4 py-5 md:px-6 md:py-6 lg:px-8",
        WIDTHS[width],
        fill ? "min-h-0 flex-1" : "pb-12",
        className,
      )}
    >
      {children}
    </div>
  )
}

type PageHeaderProps = {
  title: string
  description?: ReactNode
  /** The page's icon from the navigation, shown in a tinted tile. */
  icon?: LucideIcon
  /** A short live line above the title, such as "3 of 4 connected". */
  status?: ReactNode
  actions?: ReactNode
  /** The page's key figures, as a strip under the title. */
  stats?: Stat[]
}

/**
 * The top of every page: icon, title, one line on what the page is for, the
 * main actions on the right and, when the page has them, its key figures.
 * Actions wrap under the title on phones so the title never truncates.
 */
export function PageHeader({ title, description, icon: Icon, status, actions, stats }: PageHeaderProps) {
  return (
    <header className="flex flex-col gap-5">
      <Reveal index={0} className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="flex min-w-0 items-start gap-4">
          {Icon && (
            <div
              aria-hidden
              className="hidden size-11 shrink-0 items-center justify-center rounded-xl border bg-primary/10 text-primary ring-4 ring-primary/5 sm:flex"
            >
              <Icon className="size-5" />
            </div>
          )}
          <div className="flex min-w-0 flex-col gap-1">
            {status && <div className="flex items-center gap-2 text-xs text-muted-foreground">{status}</div>}
            <h1 className="text-2xl font-semibold tracking-tight text-balance md:text-[1.75rem]">{title}</h1>
            {description && <p className="max-w-2xl text-sm text-pretty text-muted-foreground">{description}</p>}
          </div>
        </div>
        {actions && <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>}
      </Reveal>
      {stats && <StatStrip stats={stats} />}
    </header>
  )
}

type SectionProps = { title: ReactNode; description?: ReactNode; actions?: ReactNode; children: ReactNode; className?: string }

/** A titled band inside a page, for pages with several groups of tiles. */
export function Section({ title, description, actions, children, className }: SectionProps) {
  return (
    <section className={cn("flex flex-col gap-3", className)}>
      <div className="flex flex-wrap items-end justify-between gap-2">
        <div className="flex flex-col gap-0.5">
          <h2 className="text-sm font-semibold tracking-wide text-muted-foreground uppercase">{title}</h2>
          {description && <p className="text-sm text-muted-foreground">{description}</p>}
        </div>
        {actions}
      </div>
      {children}
    </section>
  )
}
