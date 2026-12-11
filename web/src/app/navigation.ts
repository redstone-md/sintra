import type { LucideIcon } from "lucide-react"
import {
  ActivityIcon,
  AlarmClockIcon,
  BotMessageSquareIcon,
  BrainIcon,
  DiscIcon,
  GlobeIcon,
  LayoutDashboardIcon,
  MessageSquareTextIcon,
  PlugIcon,
  SettingsIcon,
  SparklesIcon,
  UsersIcon,
  Volume2Icon,
} from "lucide-react"

import type { Route } from "@/shared/lib/use-route"

export type NavGroup = "assistant" | "extensions" | "system" | null
export type NavEntry = { route: Route; icon: LucideIcon; group: NavGroup }

/** Sidebar order; the command menu and breadcrumbs read the same list. */
export const NAVIGATION: readonly NavEntry[] = [
  { route: "overview", icon: LayoutDashboardIcon, group: null },
  { route: "chat", icon: BotMessageSquareIcon, group: "assistant" },
  { route: "memory", icon: BrainIcon, group: "assistant" },
  { route: "schedule", icon: AlarmClockIcon, group: "assistant" },
  { route: "playground", icon: MessageSquareTextIcon, group: "assistant" },
  { route: "mcp", icon: PlugIcon, group: "extensions" },
  { route: "skills", icon: SparklesIcon, group: "extensions" },
  { route: "soundpad", icon: Volume2Icon, group: "extensions" },
  { route: "recordings", icon: DiscIcon, group: "extensions" },
  { route: "browser", icon: GlobeIcon, group: "extensions" },
  { route: "monitoring", icon: ActivityIcon, group: "system" },
  { route: "users", icon: UsersIcon, group: "system" },
  { route: "settings", icon: SettingsIcon, group: "system" },
]

export function entryOf(route: Route): NavEntry {
  return NAVIGATION.find((entry) => entry.route === route) ?? NAVIGATION[0]
}

export function hrefOf(route: Route): string {
  return `#/${route}`
}
