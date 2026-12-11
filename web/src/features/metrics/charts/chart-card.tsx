import type { ReactNode } from "react"
import { useTranslation } from "react-i18next"

import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"

type ChartCardProps = {
  title: string
  hint?: string
  action?: ReactNode
  /** Nothing to draw yet: the card keeps its height and says so. */
  empty?: boolean
  children: ReactNode
}

/** A titled card around one chart, with a fixed plot height so live updates never shift the layout. */
export function ChartCard({ title, hint, action, empty = false, children }: ChartCardProps) {
  const { t } = useTranslation()
  return (
    <Card className="min-w-0 gap-4">
      <CardHeader>
        <CardTitle>{title}</CardTitle>
        {hint && <CardDescription>{hint}</CardDescription>}
        {action && <CardAction>{action}</CardAction>}
      </CardHeader>
      <CardContent className="min-w-0">
        {empty ? (
          <div className="flex h-56 items-center justify-center rounded-lg border border-dashed text-sm text-muted-foreground">
            {t("metrics.noData")}
          </div>
        ) : (
          children
        )}
      </CardContent>
    </Card>
  )
}
