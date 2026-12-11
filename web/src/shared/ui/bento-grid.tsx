import { Children, isValidElement, type ReactNode } from "react"
import { cn } from "cn"

import { RevealOrder } from "@/shared/lib/motion"
import { Reveal } from "@/shared/ui/motion"

const COLUMNS = {
  3: "@xl:grid-cols-2 @5xl:grid-cols-3",
  4: "@xl:grid-cols-2 @5xl:grid-cols-4",
} as const

/** Tile footprints; spans apply only where the grid has room for them. */
const SIZES = {
  /** One cell. */
  sm: "",
  /** Two cells side by side. */
  wide: "@xl:col-span-2",
  /** One column, two rows. */
  tall: "@5xl:row-span-2",
  /** Two columns, two rows: the hero of the grid. */
  lg: "@xl:col-span-2 @5xl:row-span-2",
  /** Three columns on the widest grid. */
  xl: "@xl:col-span-2 @5xl:col-span-3",
  /** The whole row. */
  full: "col-span-full",
} as const

export type BentoSize = keyof typeof SIZES

type BentoGridProps = { children: ReactNode; columns?: keyof typeof COLUMNS; className?: string }

/** Tiles of different sizes on one grid; dense flow fills the gaps big tiles leave. */
export function BentoGrid({ children, columns = 4, className }: BentoGridProps) {
  return (
    <div className="@container min-w-0">
      <div className={cn("grid grid-flow-row-dense grid-cols-1 gap-4", COLUMNS[columns], className)}>
        {Children.toArray(children).map((child, index) => (
          <RevealOrder.Provider key={isValidElement(child) && child.key !== null ? child.key : index} value={index}>
            {child}
          </RevealOrder.Provider>
        ))}
      </div>
    </div>
  )
}

type BentoTileProps = { children: ReactNode; size?: BentoSize; className?: string }

/** One tile; its card stretches to the row so neighbouring tiles line up. */
export function BentoTile({ children, size = "sm", className }: BentoTileProps) {
  return <Reveal className={cn("flex min-w-0 flex-col *:flex-1", SIZES[size], className)}>{children}</Reveal>
}
