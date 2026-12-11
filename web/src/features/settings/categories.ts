import type { LucideIcon } from "lucide-react"
import {
  AudioLinesIcon,
  BotIcon,
  CpuIcon,
  KeyRoundIcon,
  MessagesSquareIcon,
  MicIcon,
  MusicIcon,
  WorkflowIcon,
} from "lucide-react"

import type { ChannelStatusFeed } from "@/features/channels/use-channel-status"
import type { useSettings } from "@/features/settings/use-settings"

/** Settings categories in the order the navigation lists them. */
export const CATEGORIES = [
  { id: "assistant", icon: BotIcon },
  { id: "models", icon: KeyRoundIcon },
  { id: "voice", icon: MicIcon },
  { id: "speech", icon: AudioLinesIcon },
  { id: "media", icon: MusicIcon },
  { id: "automation", icon: WorkflowIcon },
  { id: "channels", icon: MessagesSquareIcon },
  { id: "system", icon: CpuIcon },
] as const satisfies readonly { id: string; icon: LucideIcon }[]

export type CategoryId = (typeof CATEGORIES)[number]["id"]

export function isCategory(value: string): value is CategoryId {
  return CATEGORIES.some((category) => category.id === value)
}

/** What every category page gets: the shared draft and the live channel states. */
export type CategoryProps = { settings: ReturnType<typeof useSettings>; feed: ChannelStatusFeed }
