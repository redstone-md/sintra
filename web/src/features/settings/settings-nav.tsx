import { useTranslation } from "react-i18next"
import type { LucideIcon } from "lucide-react"
import {
  AlarmClockIcon,
  AudioLinesIcon,
  CpuIcon,
  KeyRoundIcon,
  MessagesSquareIcon,
  MicIcon,
  MusicIcon,
  SpeechIcon,
  UserRoundIcon,
  WrenchIcon,
} from "lucide-react"

import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { TabsList, TabsTrigger } from "@/components/ui/tabs"

export type SectionId =
  | "providers"
  | "persona"
  | "tools"
  | "schedule"
  | "voice"
  | "voices"
  | "recognition"
  | "music"
  | "channels"
  | "general"

type Group = "assistant" | "speech" | "connections" | "system"

const SECTIONS: { id: SectionId; icon: LucideIcon; group: Group }[] = [
  { id: "providers", icon: KeyRoundIcon, group: "assistant" },
  { id: "persona", icon: UserRoundIcon, group: "assistant" },
  { id: "tools", icon: WrenchIcon, group: "assistant" },
  { id: "schedule", icon: AlarmClockIcon, group: "assistant" },
  { id: "voice", icon: MicIcon, group: "speech" },
  { id: "voices", icon: AudioLinesIcon, group: "speech" },
  { id: "recognition", icon: SpeechIcon, group: "speech" },
  { id: "music", icon: MusicIcon, group: "speech" },
  { id: "channels", icon: MessagesSquareIcon, group: "connections" },
  { id: "general", icon: CpuIcon, group: "system" },
]
const GROUPS: Group[] = ["assistant", "speech", "connections", "system"]

/** Section list beside the form on wide screens; a select above it on phones. */
export function SettingsNav({ value, onChange }: { value: SectionId; onChange: (id: SectionId) => void }) {
  const { t } = useTranslation()
  return (
    <>
      <Select value={value} onValueChange={(id) => onChange(id as SectionId)}>
        <SelectTrigger aria-label={t("settingsNav.label")} className="w-full lg:hidden">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {GROUPS.map((group) => (
            <SelectGroup key={group}>
              <SelectLabel>{t(`settingsNav.groups.${group}`)}</SelectLabel>
              {SECTIONS.filter((s) => s.group === group).map(({ id, icon: Icon }) => (
                <SelectItem key={id} value={id}>
                  <Icon />
                  {t(`settings.tabs.${id}`)}
                </SelectItem>
              ))}
            </SelectGroup>
          ))}
        </SelectContent>
      </Select>
      <TabsList
        variant="line"
        aria-label={t("settingsNav.label")}
        className="sticky top-[calc(var(--header-height)+1.5rem)] hidden w-full items-stretch gap-0.5 lg:flex"
      >
        {GROUPS.map((group) => (
          <div key={group} className="flex flex-col gap-0.5 not-first:mt-4">
            <span className="px-2 pb-1 text-xs font-medium text-muted-foreground">
              {t(`settingsNav.groups.${group}`)}
            </span>
            {SECTIONS.filter((s) => s.group === group).map(({ id, icon: Icon }) => (
              <TabsTrigger
                key={id}
                value={id}
                className="h-8 justify-start px-2 font-normal after:hidden hover:bg-muted data-active:bg-muted! data-active:font-medium"
              >
                <Icon />
                {t(`settings.tabs.${id}`)}
              </TabsTrigger>
            ))}
          </div>
        ))}
      </TabsList>
    </>
  )
}
