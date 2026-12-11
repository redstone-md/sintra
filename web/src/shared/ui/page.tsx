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

/**
 * Title, one line on what the page is for, and the page's main actions.
 * The actions share the first row with the title at every width, so the
 * primary button stays in one place however long the description is; on
 * phones the description takes the full second row.
 */
export function PageHeader({ title, description, actions }: PageHeaderProps) {
  return (
    <header className="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-1 sm:items-end">
      <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
      {actions && (
        <div className="col-start-2 row-start-1 flex flex-wrap items-center justify-end gap-2 sm:row-span-2">
          {actions}
        </div>
      )}
      {description && (
        <p className="col-span-2 max-w-2xl text-sm text-muted-foreground sm:col-span-1">{description}</p>
      )}
    </header>
  )
}
