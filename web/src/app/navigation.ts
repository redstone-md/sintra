import type { LucideIcon } from "lucide-react"
import {
  ActivityIcon,
  AlarmClockIcon,
  BotMessageSquareIcon,
  BrainIcon,
  DiscIcon,
  GlobeIcon,
  LayoutDashboardIcon,
  MessagesSquareIcon,
  PlugIcon,
  SettingsIcon,
  SparklesIcon,
  TextCursorInputIcon,
  UsersIcon,
  Volume2Icon,
} from "lucide-react"

import type { Route } from "@/shared/lib/use-route"

/** Sidebar sections; `null` is the unlabelled home row at the top. */
export type NavGroup = "assistant" | "media" | "integrations" | "operations" | null

/** Live counts the sidebar shows as badges; `app/shell/use-nav-counts.ts` fills them. */
export type NavCount =
  | "jobs"
  | "people"
  | "sounds"
  | "recordings"
  | "channels"
  | "mcp"
  | "skills"
  | "tabs"
  | "users"

export type NavEntry = { route: Route; icon: LucideIcon; group: NavGroup; count?: NavCount }

export const NAV_GROUPS: readonly NavGroup[] = [null, "assistant", "media", "integrations", "operations"]

/** Sidebar order; the command menu and breadcrumbs read the same list. */
export const NAVIGATION: readonly NavEntry[] = [
  { route: "overview", icon: LayoutDashboardIcon, group: null },
  { route: "chat", icon: BotMessageSquareIcon, group: "assistant" },
  { route: "memory", icon: BrainIcon, group: "assistant", count: "people" },
  { route: "schedule", icon: AlarmClockIcon, group: "assistant", count: "jobs" },
  { route: "soundpad", icon: Volume2Icon, group: "media", count: "sounds" },
  { route: "recordings", icon: DiscIcon, group: "media", count: "recordings" },
  { route: "channels", icon: MessagesSquareIcon, group: "integrations", count: "channels" },
  { route: "mcp", icon: PlugIcon, group: "integrations", count: "mcp" },
  { route: "skills", icon: SparklesIcon, group: "integrations", count: "skills" },
  { route: "browser", icon: GlobeIcon, group: "integrations", count: "tabs" },
  { route: "monitoring", icon: ActivityIcon, group: "operations" },
  { route: "users", icon: UsersIcon, group: "operations", count: "users" },
  { route: "playground", icon: TextCursorInputIcon, group: "operations" },
  { route: "settings", icon: SettingsIcon, group: "operations" },
]

export function entryOf(route: Route): NavEntry {
  return NAVIGATION.find((entry) => entry.route === route) ?? NAVIGATION[0]
}

export function hrefOf(route: Route, sub?: string): string {
  return sub ? `#/${route}/${sub}` : `#/${route}`
}
