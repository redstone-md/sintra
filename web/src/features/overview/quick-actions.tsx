import { useTranslation } from "react-i18next"
import { ArrowUpRightIcon, BotMessageSquareIcon, DiscIcon, PlugIcon, SparklesIcon, type LucideIcon } from "lucide-react"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Item, ItemActions, ItemContent, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"

const ACTIONS: { key: string; href: string; icon: LucideIcon }[] = [
  { key: "chat", href: "#/chat", icon: BotMessageSquareIcon },
  { key: "mcp", href: "#/mcp", icon: PlugIcon },
  { key: "skill", href: "#/skills", icon: SparklesIcon },
  { key: "record", href: "#/recordings", icon: DiscIcon },
]

/** The few things the owner comes here to do, one click each. */
export function QuickActions() {
  const { t } = useTranslation()
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("dash.overview.quick")}</CardTitle>
        <CardDescription>{t("dash.overview.quickHint")}</CardDescription>
      </CardHeader>
      <CardContent>
        <ItemGroup className="gap-1">
          {ACTIONS.map(({ key, href, icon: Icon }) => (
            <Item key={key} asChild size="sm" className="hover:bg-accent/60">
              <a href={href}>
                <ItemMedia variant="icon">
                  <Icon />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle>{t(`dash.overview.actions.${key}`)}</ItemTitle>
                </ItemContent>
                <ItemActions>
                  <ArrowUpRightIcon className="size-4 text-muted-foreground" />
                </ItemActions>
              </a>
            </Item>
          ))}
        </ItemGroup>
      </CardContent>
    </Card>
  )
}
