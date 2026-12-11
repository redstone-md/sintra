import type { ReactNode } from "react"
import { useTranslation } from "react-i18next"
import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { NumberTicker } from "@/components/ui/number-ticker"

export type StatCardProps = {
  label: string
  icon: LucideIcon
  /** A number counts up on arrival; anything else is shown as given. */
  value: ReactNode
  footer: ReactNode
  hint?: ReactNode
  href?: string
  className?: string
}

/** One KPI tile from dashboard-01's section cards: label, big value, a status line. */
export function StatCard({ label, icon: Icon, value, footer, hint, href, className }: StatCardProps) {
  const { i18n } = useTranslation()
  return (
    <Card
      className={cn(
        "relative transition-[background-color,box-shadow] has-[a:hover]:bg-accent/40 has-[a:hover]:shadow-md",
        className,
      )}
    >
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
        <CardTitle className="text-2xl font-semibold tracking-tight tabular-nums">
          {typeof value === "number" ? <NumberTicker value={value} locale={i18n.language} /> : value}
        </CardTitle>
        <CardAction>
          <Icon className="size-4 text-muted-foreground" aria-hidden />
        </CardAction>
      </CardHeader>
      <CardFooter className="mt-auto flex-col items-start gap-1 border-t-0 bg-transparent pt-0 text-sm">
        <div className="flex min-w-0 items-center gap-2 font-medium">{footer}</div>
        {/* Up to two lines; anything longer is clamped and shown whole on hover. */}
        {hint && (
          <div className="line-clamp-2 max-w-full break-words text-muted-foreground" title={typeof hint === "string" ? hint : undefined}>
            {hint}
          </div>
        )}
      </CardFooter>
    </Card>
  )
}
