import { useTranslation } from "react-i18next"
import { LinkIcon, UserPlusIcon, UserSearchIcon, XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { displayName } from "@/features/users/domain/person-draft"
import type { Person, UnknownAccount } from "@/shared/api/users-schema"
import { formatRelative } from "@/shared/lib/format"
import { SettingsCard } from "@/shared/ui/settings-card"

type UnknownCardProps = {
  unknown: UnknownAccount[]
  people: Person[]
  onAdd: (account: UnknownAccount) => void
  onLink: (account: UnknownAccount, person: Person) => void
  onDismiss: (account: UnknownAccount) => void
}

/** Accounts that wrote but acl.toml does not list: add them in one click instead of copying ids from the log. */
export function UnknownCard({ unknown, people, onAdd, onLink, onDismiss }: UnknownCardProps) {
  const { t, i18n } = useTranslation()
  return (
    <SettingsCard icon={UserSearchIcon} title={t("users.unknown.title")} description={t("users.unknown.hint")}>
        {unknown.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("users.unknown.empty")}</p>
        ) : (
          <ItemGroup className="gap-2">
            {unknown.map((entry) => (
              <Item key={entry.account} variant="muted" size="sm" className="flex-wrap">
                <ItemContent className="min-w-0">
                  <ItemTitle className="flex flex-wrap items-center gap-2">
                    <span className="truncate">{entry.name || entry.account}</span>
                    <Badge variant="outline">{t(`users.channel.${entry.channel}`, { defaultValue: entry.channel })}</Badge>
                  </ItemTitle>
                  <ItemDescription className="flex flex-col">
                    <span className="font-mono break-all">{entry.account}</span>
                    {t("users.unknown.seen", { count: entry.messages, when: formatRelative(entry.last_seen, i18n.language) })}
                  </ItemDescription>
                </ItemContent>
                <ItemActions className="flex-wrap">
                  <Button size="sm" onClick={() => onAdd(entry)}>
                    <UserPlusIcon />
                    {t("users.unknown.add")}
                  </Button>
                  {people.length > 0 && (
                    <DropdownMenu>
                      <DropdownMenuTrigger asChild>
                        <Button size="sm" variant="outline">
                          <LinkIcon />
                          {t("users.unknown.link")}
                        </Button>
                      </DropdownMenuTrigger>
                      <DropdownMenuContent align="end">
                        <DropdownMenuLabel>{t("users.unknown.linkTo")}</DropdownMenuLabel>
                        {people.map((person) => (
                          <DropdownMenuItem key={person.id} onSelect={() => onLink(entry, person)}>
                            {displayName(person)}
                          </DropdownMenuItem>
                        ))}
                      </DropdownMenuContent>
                    </DropdownMenu>
                  )}
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    aria-label={t("users.unknown.dismiss")}
                    title={t("users.unknown.dismiss")}
                    onClick={() => onDismiss(entry)}
                  >
                    <XIcon />
                  </Button>
                </ItemActions>
              </Item>
            ))}
          </ItemGroup>
        )}
    </SettingsCard>
  )
}
