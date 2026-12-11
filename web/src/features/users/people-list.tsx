import { useTranslation } from "react-i18next"
import { PencilIcon, Trash2Icon, UsersIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import { displayName } from "@/features/users/domain/person-draft"
import { OWNER_ROLE, type Person } from "@/shared/api/users-schema"
import { initials } from "@/shared/lib/initials"
import { ConfirmAction } from "@/shared/ui/confirm-action"
import { EmptyState } from "@/shared/ui/empty-state"

type PeopleListProps = {
  people: Person[]
  onEdit: (person: Person) => void
  onRemove: (person: Person) => void
}

/** Everyone acl.toml lists, with their roles and linked accounts. */
export function PeopleList({ people, onEdit, onRemove }: PeopleListProps) {
  const { t } = useTranslation()
  if (people.length === 0) {
    return <EmptyState framed icon={UsersIcon} title={t("users.emptyTitle")} description={t("users.emptyText")} />
  }
  const owners = people.filter((p) => p.roles.includes(OWNER_ROLE)).length

  return (
    <ItemGroup className="gap-2">
      {people.map((person) => {
        const lastOwner = owners === 1 && person.roles.includes(OWNER_ROLE)
        const name = displayName(person)
        return (
          <Item key={person.id} variant="outline" className="bg-card">
            <ItemMedia>
              <Avatar className="size-10">
                <AvatarFallback className={person.roles.includes(OWNER_ROLE) ? "bg-primary text-primary-foreground" : undefined}>
                  {initials({ id: person.id, name })}
                </AvatarFallback>
              </Avatar>
            </ItemMedia>
            <ItemContent className="min-w-0 gap-2">
              <ItemTitle className="flex flex-wrap items-center gap-2">
                <span>{name}</span>
                {name !== person.id && <span className="font-mono text-xs text-muted-foreground">{person.id}</span>}
                {person.roles.map((role) => (
                  <Badge key={role} variant={role === OWNER_ROLE ? "default" : "secondary"}>
                    {role}
                  </Badge>
                ))}
              </ItemTitle>
              <ItemDescription className="flex flex-wrap gap-1.5">
                {person.accounts.length === 0 && <span>{t("users.noAccounts")}</span>}
                {person.accounts.map((account) => (
                  <Badge key={account} variant="outline" className="font-mono">
                    {account}
                  </Badge>
                ))}
                {person.locale && <Badge variant="outline">{person.locale.toUpperCase()}</Badge>}
                {person.timezone && <Badge variant="outline">{person.timezone}</Badge>}
              </ItemDescription>
            </ItemContent>
            <ItemActions>
              <Button variant="ghost" size="icon-sm" aria-label={t("users.edit", { name })} title={t("users.edit", { name })} onClick={() => onEdit(person)}>
                <PencilIcon />
              </Button>
              <ConfirmAction
                destructive
                title={t("users.removeTitle", { name })}
                description={t("users.removeText")}
                confirmLabel={t("users.remove")}
                onConfirm={() => onRemove(person)}
              >
                <Button
                  variant="ghost"
                  size="icon-sm"
                  disabled={lastOwner}
                  aria-label={t("users.removeLabel", { name })}
                  title={lastOwner ? t("users.lastOwner") : t("users.removeLabel", { name })}
                >
                  <Trash2Icon />
                </Button>
              </ConfirmAction>
            </ItemActions>
          </Item>
        )
      })}
    </ItemGroup>
  )
}
