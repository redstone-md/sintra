import type { ReactNode } from "react"
import { cn } from "cn"

type PageProps = {
  children: ReactNode
  className?: string
  /** Fills the viewport height instead of growing with the content, as the chat does. */
  fill?: boolean
  /** Wide pages (tables, two columns) use the full width up to a cap. */
  width?: "default" | "narrow"
}

/** Content column of a page: one width, padding and rhythm for every route. */
export function Page({ children, className, fill = false, width = "default" }: PageProps) {
  return (
    <div
      className={cn(
        "mx-auto flex w-full flex-col gap-6 px-4 py-6 md:px-6 lg:px-8",
        width === "narrow" ? "max-w-4xl" : "max-w-7xl",
        fill ? "min-h-0 flex-1" : "pb-12",
        className,
      )}
    >
      {children}
    </div>
  )
}

type PageHeaderProps = { title: string; description?: ReactNode; actions?: ReactNode }

/** Title, one line on what the page is for, and the page's main actions. */
export function PageHeader({ title, description, actions }: PageHeaderProps) {
  return (
    <header className="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
      <div className="flex min-w-0 flex-col gap-1">
        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
        {description && <p className="max-w-2xl text-sm text-muted-foreground">{description}</p>}
      </div>
      {actions && <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>}
    </header>
  )
}
