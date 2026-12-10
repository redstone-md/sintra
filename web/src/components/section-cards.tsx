import type { ReactNode } from "react"
import type { LucideIcon } from "lucide-react"

import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"

export type StatCard = {
  label: string
  icon: LucideIcon
  value: ReactNode
  footer: ReactNode
  hint?: ReactNode
  href?: string
}

export function SectionCards({ cards }: { cards: StatCard[] }) {
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {cards.map(({ label, icon: Icon, value, footer, hint, href }) => (
        <Card key={label} className="relative transition-colors has-[a:hover]:bg-accent/40">
          <CardHeader>
            <CardDescription>
              {href ? (
                // The link covers the whole card; the label names it for screen readers.
                <a
                  href={href}
                  className="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring"
                >
                  {label}
                </a>
              ) : (
                label
              )}
            </CardDescription>
            <CardTitle className="text-2xl font-semibold tracking-tight tabular-nums">{value}</CardTitle>
            <CardAction>
              <Icon className="size-4 text-muted-foreground" aria-hidden />
            </CardAction>
          </CardHeader>
          <CardFooter className="flex-col items-start gap-1 border-t-0 bg-transparent pt-0 text-sm">
            <div className="flex min-w-0 items-center gap-2 font-medium">{footer}</div>
            {hint && <div className="truncate text-muted-foreground">{hint}</div>}
          </CardFooter>
        </Card>
      ))}
    </div>
  )
}
