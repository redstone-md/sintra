import { useTranslation } from "react-i18next"
import { BookOpenIcon, SearchIcon } from "lucide-react"

import { Kbd } from "@/components/ui/kbd"
import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar"
import { DOCS_URL } from "@/shared/lib/docs"

type NavSecondaryProps = React.ComponentProps<typeof SidebarGroup> & { onSearch: () => void }

/** Small links at the foot of the sidebar (sidebar-08): the command palette and the docs. */
export function NavSecondary({ onSearch, ...props }: NavSecondaryProps) {
  const { t } = useTranslation()
  return (
    <SidebarGroup {...props}>
      <SidebarGroupContent>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="sm" tooltip={t("shell.search")} onClick={onSearch}>
              <SearchIcon />
              <span>{t("shell.search")}</span>
              <Kbd className="ml-auto group-data-[collapsible=icon]:hidden">⌘K</Kbd>
            </SidebarMenuButton>
          </SidebarMenuItem>
          <SidebarMenuItem>
            <SidebarMenuButton size="sm" asChild tooltip={t("nav.docs")}>
              <a href={DOCS_URL} target="_blank" rel="noreferrer">
                <BookOpenIcon />
                <span>{t("nav.docs")}</span>
              </a>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarGroupContent>
    </SidebarGroup>
  )
}
