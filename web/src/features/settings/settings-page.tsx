import { useCallback } from "react"
import { useTranslation } from "react-i18next"

import { Skeleton } from "@/components/ui/skeleton"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { useClient } from "@/features/auth/session-context"
import { ProviderList } from "@/features/settings/providers/provider-list"
import { useChannelStatus } from "@/features/channels/use-channel-status"
import { SaveBar } from "@/features/settings/save-bar"
import { ChannelsSection } from "@/features/settings/sections/channels-section"
import { GeneralSection } from "@/features/settings/sections/general-section"
import { ToolsSection } from "@/features/settings/sections/tools-section"
import { MemorySection } from "@/features/settings/sections/memory-section"
import { MusicSection } from "@/features/settings/sections/music-section"
import { PersonaSection } from "@/features/settings/sections/persona-section"
import { SchedulerSection } from "@/features/settings/sections/scheduler-section"
import { VoiceSection } from "@/features/settings/sections/voice-section"
import { useSettings } from "@/features/settings/use-settings"
import { VoicesSection } from "@/features/settings/voices/voices-section"
import type { ConfigView } from "@/shared/api/schema"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

const TABS = ["providers", "voice", "voices", "music", "channels", "tools", "schedule", "persona", "general"] as const

export function SettingsPage() {
  const client = useClient()
  const load = useCallback(() => client.config(), [client])
  const [resource, reload] = useResource(load)

  if (resource.state === "loading") {
    return (
      <div className="flex flex-col gap-4 px-4 lg:px-6" aria-busy="true">
        <Skeleton className="h-9 w-80" />
        <Skeleton className="h-96" />
      </div>
    )
  }
  if (resource.state === "error") {
    return (
      <div className="px-4 lg:px-6">
        <LoadError error={resource.error} onRetry={reload} />
      </div>
    )
  }
  return <SettingsEditor saved={resource.data} />
}

function SettingsEditor({ saved }: { saved: ConfigView }) {
  const { t } = useTranslation()
  const settings = useSettings(saved)
  const { draft, update } = settings
  const feed = useChannelStatus()

  return (
    <div className="flex flex-1 flex-col gap-4 px-4 lg:px-6">
      <Tabs defaultValue="providers" className="gap-4">
        {/* Six labels do not fit a phone; the row scrolls instead of spilling out. */}
        <div className="-mx-4 overflow-x-auto px-4 sm:mx-0 sm:px-0">
          <TabsList className="w-max min-w-full sm:min-w-0">
            {TABS.map((tab) => (
              <TabsTrigger key={tab} value={tab}>
                {t(`settings.tabs.${tab}`)}
              </TabsTrigger>
            ))}
          </TabsList>
        </div>
        <TabsContent value="providers">
          <ProviderList
            providers={draft.llm.providers}
            keySources={settings.keySources}
            onChange={(providers) => update({ llm: { providers } })}
            onKeyChange={settings.setKeySource}
          />
        </TabsContent>
        <TabsContent value="voice">
          <VoiceSection voice={draft.voice} onChange={(voice) => update({ voice })} />
        </TabsContent>
        <TabsContent value="voices">
          <VoicesSection />
        </TabsContent>
        <TabsContent value="music">
          <MusicSection music={draft.music} onChange={(music) => update({ music })} />
        </TabsContent>
        <TabsContent value="channels">
          <ChannelsSection
            channels={draft.channels}
            saved={settings.view.channels}
            keySources={settings.keySources}
            feed={feed}
            onChange={(channels) => update({ channels })}
            onKeyChange={settings.setKeySource}
          />
        </TabsContent>
        <TabsContent value="tools">
          <ToolsSection
            tools={draft.tools}
            keySources={settings.keySources}
            onChange={(tools) => update({ tools })}
            onKeyChange={settings.setKeySource}
          />
        </TabsContent>
        <TabsContent value="schedule">
          <SchedulerSection scheduler={draft.scheduler} onChange={(scheduler) => update({ scheduler })} />
        </TabsContent>
        <TabsContent value="persona" className="flex flex-col gap-4">
          <PersonaSection
            persona={draft.agent.persona}
            onChange={(persona) => update({ agent: { ...draft.agent, persona } })}
          />
          <MemorySection memory={draft.memory} onChange={(memory) => update({ memory })} />
        </TabsContent>
        <TabsContent value="general">
          <GeneralSection
            profile={draft.profile}
            path={settings.view.path}
            onChange={(profile) => update({ profile })}
          />
        </TabsContent>
      </Tabs>
      <SaveBar
        dirty={settings.dirty}
        saving={settings.saving}
        error={settings.error}
        saved={settings.justSaved}
        onSave={() => void settings.save().then(feed.refresh)}
        onReset={settings.reset}
      />
    </div>
  )
}
