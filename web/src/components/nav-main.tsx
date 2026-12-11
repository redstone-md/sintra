import { useTranslation } from "react-i18next"
import { ChevronRightIcon } from "lucide-react"
import { cn } from "cn"

import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  useSidebar,
} from "@/components/ui/sidebar"
import { hrefOf, NAV_GROUPS, NAVIGATION, type NavEntry } from "@/app/navigation"
import type { Count, NavCounts } from "@/app/shell/use-nav-counts"
import { CATEGORIES } from "@/features/settings/categories"
import type { Route } from "@/shared/lib/use-route"

// The current page keeps a neutral row and marks itself with the accent colour on its icon.
const ACTIVE = "data-[active=true]:[&>svg]:text-primary"

type NavMainProps = { route: Route; sub: string; counts: NavCounts }

/**
 * The pages in labelled groups (sidebar-07), each with a live count badge;
 * Settings unfolds into its categories so any of them is one click away.
 */
export function NavMain({ route, sub, counts }: NavMainProps) {
  const { t } = useTranslation()
  return (
    <>
      {NAV_GROUPS.map((group) => (
        <SidebarGroup key={group ?? "home"} className="py-1">
          {group && <SidebarGroupLabel>{t(`dash.groups.${group}`)}</SidebarGroupLabel>}
          <SidebarMenu>
            {NAVIGATION.filter((entry) => entry.group === group).map((entry) =>
              entry.route === "settings" ? (
                <SettingsItem key={entry.route} entry={entry} active={route === "settings"} sub={sub} />
              ) : (
                <PageItem key={entry.route} entry={entry} active={route === entry.route} count={entry.count && counts[entry.count]} />
              ),
            )}
          </SidebarMenu>
        </SidebarGroup>
      ))}
    </>
  )
}

function useCloseOnMobile() {
  const { isMobile, setOpenMobile } = useSidebar()
  return () => isMobile && setOpenMobile(false)
}

function PageItem({ entry, active, count }: { entry: NavEntry; active: boolean; count?: Count }) {
  const { t, i18n } = useTranslation()
  const close = useCloseOnMobile()
  const { route, icon: Icon } = entry
  const label = t(`nav.${route}`)
  const number = (value: number) => value.toLocaleString(i18n.language)
  const text = count && (count.total === undefined ? number(count.value) : `${number(count.value)}/${number(count.total)}`)
  return (
    <SidebarMenuItem>
      <SidebarMenuButton asChild tooltip={text ? `${label} · ${text}` : label} isActive={active} className={ACTIVE}>
        <a href={hrefOf(route)} aria-current={active ? "page" : undefined} onClick={close}>
          <Icon />
          <span>{label}</span>
        </a>
      </SidebarMenuButton>
      {count && (count.value > 0 || count.total !== undefined) && (
        <SidebarMenuBadge
          aria-label={t("dash.nav.count", { count: text })}
          className={cn("font-mono tabular-nums", count.attention && "text-warning")}
        >
          {count.attention && <span aria-hidden className="mr-1 size-1.5 rounded-full bg-warning" />}
          {text}
        </SidebarMenuBadge>
      )}
    </SidebarMenuItem>
  )
}

function SettingsItem({ entry, active, sub }: { entry: NavEntry; active: boolean; sub: string }) {
  const { t } = useTranslation()
  const close = useCloseOnMobile()
  const { icon: Icon } = entry
  const current = CATEGORIES.some((c) => c.id === sub) ? sub : "assistant"
  return (
    <Collapsible asChild defaultOpen={active} className="group/collapsible">
      <SidebarMenuItem>
        <SidebarMenuButton asChild tooltip={t("nav.settings")} isActive={active} className={ACTIVE}>
          <a href={hrefOf("settings")} aria-current={active ? "page" : undefined} onClick={close}>
            <Icon />
            <span>{t("nav.settings")}</span>
          </a>
        </SidebarMenuButton>
        <CollapsibleTrigger asChild>
          <SidebarMenuAction className="data-[state=open]:rotate-90" aria-label={t("dash.nav.categories")}>
            <ChevronRightIcon />
          </SidebarMenuAction>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <SidebarMenuSub>
            {CATEGORIES.map(({ id }) => (
              <SidebarMenuSubItem key={id}>
                <SidebarMenuSubButton asChild isActive={active && current === id}>
                  <a href={hrefOf("settings", id)} onClick={close}>
                    <span>{t(`layout.categories.${id}.title`)}</span>
                  </a>
                </SidebarMenuSubButton>
              </SidebarMenuSubItem>
            ))}
          </SidebarMenuSub>
        </CollapsibleContent>
      </SidebarMenuItem>
    </Collapsible>
  )
}
