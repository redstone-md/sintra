import * as React from "react"
import { useTranslation } from "react-i18next"
import {
  AlarmClockIcon,
  AudioLinesIcon,
  BookOpenIcon,
  BrainIcon,
  BotMessageSquareIcon,
  LayoutDashboardIcon,
  LogOutIcon,
  MessageSquareTextIcon,
  PlugIcon,
  SettingsIcon,
  SparklesIcon,
} from "lucide-react"

import { NavMain } from "@/components/nav-main"
import { NavSecondary } from "@/components/nav-secondary"
import {
  Sidebar,
  SidebarContent,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar"
import { DOCS_URL } from "@/shared/lib/docs"
import type { Route } from "@/shared/lib/use-route"

type AppSidebarProps = React.ComponentProps<typeof Sidebar> & {
  route: Route
  onSignOut: () => void
}

export function AppSidebar({ route, onSignOut, ...props }: AppSidebarProps) {
  const { t } = useTranslation()
  const main = [
    { title: t("nav.overview"), url: "#/overview", icon: <LayoutDashboardIcon />, active: route === "overview" },
    { title: t("nav.chat"), url: "#/chat", icon: <BotMessageSquareIcon />, active: route === "chat" },
    { title: t("nav.schedule"), url: "#/schedule", icon: <AlarmClockIcon />, active: route === "schedule" },
    { title: t("nav.memory"), url: "#/memory", icon: <BrainIcon />, active: route === "memory" },
    { title: t("nav.playground"), url: "#/playground", icon: <MessageSquareTextIcon />, active: route === "playground" },
    { title: t("nav.mcp"), url: "#/mcp", icon: <PlugIcon />, active: route === "mcp" },
    { title: t("nav.skills"), url: "#/skills", icon: <SparklesIcon />, active: route === "skills" },
    { title: t("nav.settings"), url: "#/settings", icon: <SettingsIcon />, active: route === "settings" },
  ]
  const secondary = [
    { title: t("nav.docs"), url: DOCS_URL, icon: <BookOpenIcon /> },
    { title: t("nav.signOut"), url: "#", icon: <LogOutIcon />, onClick: onSignOut },
  ]

  return (
    <Sidebar collapsible="offcanvas" {...props}>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton asChild className="data-[slot=sidebar-menu-button]:p-1.5!">
              <a href="#/overview">
                <AudioLinesIcon className="size-5! text-primary" />
                <span className="text-base font-semibold">{t("app.name")}</span>
              </a>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <NavMain items={main} />
        <NavSecondary items={secondary} className="mt-auto" />
      </SidebarContent>
    </Sidebar>
  )
}
