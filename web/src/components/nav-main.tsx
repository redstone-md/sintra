import { useTranslation } from "react-i18next"

import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar"
import { hrefOf, NAVIGATION, type NavGroup } from "@/app/navigation"
import type { Route } from "@/shared/lib/use-route"

const GROUPS: NavGroup[] = [null, "assistant", "extensions", "system"]

/** The pages, in labelled groups; the current one is highlighted. */
export function NavMain({ route }: { route: Route }) {
  const { t } = useTranslation()
  const { isMobile, setOpenMobile } = useSidebar()
  return (
    <>
      {GROUPS.map((group) => (
        <SidebarGroup key={group ?? "home"}>
          {group && <SidebarGroupLabel>{t(`shell.groups.${group}`)}</SidebarGroupLabel>}
          <SidebarGroupContent>
            <SidebarMenu>
              {NAVIGATION.filter((entry) => entry.group === group).map(({ route: target, icon: Icon }) => {
                const active = target === route
                return (
                  <SidebarMenuItem key={target}>
                    <SidebarMenuButton asChild tooltip={t(`nav.${target}`)} isActive={active}>
                      <a
                        href={hrefOf(target)}
                        aria-current={active ? "page" : undefined}
                        onClick={() => isMobile && setOpenMobile(false)}
                      >
                        <Icon />
                        <span>{t(`nav.${target}`)}</span>
                      </a>
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                )
              })}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      ))}
    </>
  )
}
