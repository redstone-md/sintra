import { Children, isValidElement, type ReactNode } from "react"
import { cn } from "cn"

import { Reveal } from "@/shared/ui/motion"

const COLUMNS = {
  2: "columns-1 @xl:columns-2",
  3: "columns-1 @xl:columns-2 @5xl:columns-3",
} as const

type MasonryGridProps = {
  children: ReactNode
  /** Most columns on a wide container; narrow containers drop to two, then one. */
  columns?: keyof typeof COLUMNS
  className?: string
}

/**
 * Cards of different heights packed into columns with CSS multi-column layout.
 * Columns follow the container, not the viewport, because the sidebar takes a
 * varying share of the screen.
 */
export function MasonryGrid({ children, columns = 3, className }: MasonryGridProps) {
  return (
    <div className="@container min-w-0">
      <div className={cn("-mb-4 gap-4", COLUMNS[columns], className)}>
        {Children.toArray(children).map((child, index) => (
          <Reveal
            key={isValidElement(child) && child.key !== null ? child.key : index}
            index={index}
            layout
            className="mb-4 break-inside-avoid"
          >
            {child}
          </Reveal>
        ))}
      </div>
    </div>
  )
}
