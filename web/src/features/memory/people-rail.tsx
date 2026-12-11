import { useTranslation } from "react-i18next"
import { cn } from "cn"

import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import type { People } from "@/shared/api/memory-schema"
import { initials } from "@/shared/lib/initials"

type Person = People["people"][number]

type PeopleRailProps = { people: Person[]; current: string | null; onChoose: (id: string) => void }

/** Everyone with memory, as a list to pick from beside the chosen person's memory. */
export function PeopleRail({ people, current, onChoose }: PeopleRailProps) {
  const { t } = useTranslation()
  return (
    <Card className="gap-3 py-4">
      <CardHeader className="px-4">
        <CardTitle className="text-sm">{t("dash.memory.people", { count: people.length })}</CardTitle>
      </CardHeader>
      <CardContent className="px-2">
        <ItemGroup className="gap-1" role="listbox" aria-label={t("memory.person")}>
          {people.map((person) => {
            const active = person.id === current
            return (
              <Item
                key={person.id}
                asChild
                size="sm"
                className={cn("cursor-pointer border-transparent", active ? "bg-accent" : "hover:bg-accent/50")}
              >
                <button type="button" role="option" aria-selected={active} onClick={() => onChoose(person.id)}>
                  <ItemMedia>
                    <Avatar className="size-8">
                      <AvatarFallback className={cn("text-xs", active && "bg-primary text-primary-foreground")}>
                        {initials(person)}
                      </AvatarFallback>
                    </Avatar>
                  </ItemMedia>
                  <ItemContent className="min-w-0 text-left">
                    <ItemTitle className={cn("truncate", !person.name && "font-mono")}>{person.name ?? person.id}</ItemTitle>
                    <ItemDescription className="font-mono text-xs">{person.id}</ItemDescription>
                  </ItemContent>
                  <ItemActions className="flex-col items-end gap-1">
                    <Badge variant="secondary" className="font-mono">
                      {person.facts}
                    </Badge>
                    {!person.listed && <Badge variant="outline">{t("memory.unlisted")}</Badge>}
                  </ItemActions>
                </button>
              </Item>
            )
          })}
        </ItemGroup>
      </CardContent>
    </Card>
  )
}
