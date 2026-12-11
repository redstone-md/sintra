import { useTranslation } from "react-i18next"
import { ActivityIcon, AudioLinesIcon, ChevronsUpDownIcon, LayoutDashboardIcon, MessagesSquareIcon } from "lucide-react"

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from "@/components/ui/sidebar"
import { hrefOf } from "@/app/navigation"
import type { GatewayHealth } from "@/app/shell/use-gateway-status"
import { formatUptime } from "@/shared/lib/format"
import { StatusDot } from "@/shared/ui/status-dot"

const TONE = { checking: "pending", online: "live", offline: "danger" } as const

/**
 * The instance this dashboard talks to, after sidebar-07's team switcher:
 * name, build and live state, with a menu of its vital facts.
 */
export function InstanceSwitcher({ health }: { health: GatewayHealth }) {
  const { t, i18n } = useTranslation()
  const { isMobile } = useSidebar()
  const status = health.state === "online" ? health.status : null
  const subtitle = status
    ? `v${status.version} · ${t(`overview.profiles.${status.profile}`, { defaultValue: status.profile })}`
    : t(`shell.status.${health.state}`)
  const facts = status && [
    [t("dash.instance.uptime"), formatUptime(status.uptime_secs, i18n.language)],
    [t("dash.instance.channels"), `${status.channels.filter((c) => c.state === "connected").length}/${status.channels.filter((c) => c.enabled).length}`],
    [t("dash.instance.mcp"), `${status.mcp.filter((s) => s.state === "connected").length}/${status.mcp.length}`],
  ]

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton
              size="lg"
              aria-label={t("dash.instance.menu")}
              className="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
            >
              <div className="relative flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
                <AudioLinesIcon className="size-4" />
                <span className="absolute -right-0.5 -bottom-0.5 rounded-full bg-sidebar p-0.5">
                  <StatusDot tone={TONE[health.state]} />
                </span>
              </div>
              <div className="grid flex-1 text-left text-sm leading-tight">
                <span className="truncate font-semibold">{status?.name ?? t("app.name")}</span>
                <span className="truncate font-mono text-xs text-muted-foreground">{subtitle}</span>
              </div>
              <ChevronsUpDownIcon className="ml-auto" />
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          <DropdownMenuContent
            className="w-(--radix-dropdown-menu-trigger-width) min-w-60 rounded-lg"
            align="start"
            side={isMobile ? "bottom" : "right"}
            sideOffset={4}
          >
            <DropdownMenuLabel className="flex items-center gap-2 text-xs text-muted-foreground">
              <StatusDot tone={TONE[health.state]} />
              {t(`shell.status.${health.state}`)}
            </DropdownMenuLabel>
            {facts && (
              <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 px-2 pb-2 text-xs">
                {facts.map(([label, value]) => (
                  <div key={label} className="contents">
                    <dt className="text-muted-foreground">{label}</dt>
                    <dd className="text-right font-mono tabular-nums">{value}</dd>
                  </div>
                ))}
              </dl>
            )}
            <DropdownMenuSeparator />
            {(
              [
                ["overview", LayoutDashboardIcon],
                ["monitoring", ActivityIcon],
                ["channels", MessagesSquareIcon],
              ] as const
            ).map(([route, Icon]) => (
              <DropdownMenuItem key={route} asChild>
                <a href={hrefOf(route)}>
                  <Icon />
                  {t(`nav.${route}`)}
                </a>
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  )
}
