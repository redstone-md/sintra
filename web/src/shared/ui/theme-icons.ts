import { MonitorIcon, MoonIcon, SunIcon, type LucideIcon } from "lucide-react"

import type { ThemeChoice } from "@/shared/lib/theme"

export const THEME_ICONS = { light: SunIcon, dark: MoonIcon, system: MonitorIcon } as const satisfies Record<
  ThemeChoice,
  LucideIcon
>
