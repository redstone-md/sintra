import * as React from "react"

import { InstanceSwitcher } from "@/components/instance-switcher"
import { NavMain } from "@/components/nav-main"
import { NavSecondary } from "@/components/nav-secondary"
import { NavUser } from "@/components/nav-user"
import { Sidebar, SidebarContent, SidebarFooter, SidebarHeader, SidebarRail } from "@/components/ui/sidebar"
import type { GatewayHealth } from "@/app/shell/use-gateway-status"
import type { NavCounts } from "@/app/shell/use-nav-counts"
import type { Route } from "@/shared/lib/use-route"

type AppSidebarProps = React.ComponentProps<typeof Sidebar> & {
  route: Route
  sub: string
  health: GatewayHealth
  counts: NavCounts
  onSearch: () => void
  onSignOut: () => void
}

/**
 * Inset sidebar (sidebar-08) that collapses to icons (sidebar-07): the
 * instance on top, the grouped pages with live counts, then search, docs and
 * the owner's menu. On a phone the same content opens as a sheet.
 */
export function AppSidebar({ route, sub, health, counts, onSearch, onSignOut, ...props }: AppSidebarProps) {
  return (
    <Sidebar variant="inset" collapsible="icon" {...props}>
      <SidebarHeader>
        <InstanceSwitcher health={health} />
      </SidebarHeader>
      <SidebarContent>
        <NavMain route={route} sub={sub} counts={counts} />
        <NavSecondary className="mt-auto" onSearch={onSearch} />
      </SidebarContent>
      <SidebarFooter>
        <NavUser onSignOut={onSignOut} />
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  )
}
