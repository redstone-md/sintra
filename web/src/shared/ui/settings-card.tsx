import type { ReactNode } from "react"
import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"

type SettingsCardProps = {
  title: ReactNode
  description?: ReactNode
  icon?: LucideIcon
  /** Id of the title, for a card that names a group of controls. */
  titleId?: string
  /** Buttons or a badge in the header's corner. */
  action?: ReactNode
  children?: ReactNode
  className?: string
  contentClassName?: string
} & Omit<React.ComponentProps<typeof Card>, "title" | "children">

/** One titled group of related controls or facts; every grid on every page uses it. */
export function SettingsCard({
  title,
  description,
  icon: Icon,
  titleId,
  action,
  children,
  className,
  contentClassName,
  ...props
}: SettingsCardProps) {
  return (
    <Card className={className} {...props}>
      <CardHeader>
        <CardTitle id={titleId} className="flex items-center gap-2">
          {Icon && <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
          {title}
        </CardTitle>
        {description && <CardDescription>{description}</CardDescription>}
        {action && <CardAction>{action}</CardAction>}
      </CardHeader>
      {children !== undefined && <CardContent className={cn("min-w-0", contentClassName)}>{children}</CardContent>}
    </Card>
  )
}
