import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"

import { Tabs, TabsContent } from "@/components/ui/tabs"
import { useClient } from "@/features/auth/session-context"
import { ProviderList } from "@/features/settings/providers/provider-list"
import { useChannelStatus } from "@/features/channels/use-channel-status"
import { SaveBar } from "@/features/settings/save-bar"
import { ChannelsSection } from "@/features/settings/sections/channels-section"
import { ContextSection } from "@/features/settings/sections/context-section"
import { GeneralSection } from "@/features/settings/sections/general-section"
import { ToolsSection } from "@/features/settings/sections/tools-section"
import { MemorySection } from "@/features/settings/sections/memory-section"
import { MusicSection } from "@/features/settings/sections/music-section"
import { PersonaSection } from "@/features/settings/sections/persona-section"
import { SchedulerSection } from "@/features/settings/sections/scheduler-section"
import { VoiceSection } from "@/features/settings/sections/voice-section"
import { SettingsNav, type SectionId } from "@/features/settings/settings-nav"
import { useSettings } from "@/features/settings/use-settings"
import { VoicesSection } from "@/features/settings/voices/voices-section"
import { RecognitionSection } from "@/features/settings/recognition/recognition-section"
import type { ConfigView } from "@/shared/api/schema"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

export function SettingsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.config(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader title={t("nav.settings")} description={t("pages.settings")} />
      {resource.state === "loading" && <PageSkeleton blocks={["h-96"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <SettingsEditor saved={resource.data} />}
    </Page>
  )
}

function SettingsEditor({ saved }: { saved: ConfigView }) {
  const settings = useSettings(saved)
  const { draft, update } = settings
  const feed = useChannelStatus()
  const [section, setSection] = useState<SectionId>("providers")

  return (
    <Tabs
      value={section}
      onValueChange={(id) => setSection(id as SectionId)}
      orientation="vertical"
      className="flex-col gap-6 lg:flex-row lg:items-start"
    >
      <nav className="lg:w-52 lg:shrink-0">
        <SettingsNav value={section} onChange={setSection} />
      </nav>
      <div className="flex min-w-0 flex-1 flex-col gap-4 lg:max-w-3xl">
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
        <TabsContent value="recognition">
          <RecognitionSection />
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
          <ContextSection agent={draft.agent} onChange={(agent) => update({ agent })} />
        </TabsContent>
        <TabsContent value="general">
          <GeneralSection
            profile={draft.profile}
            path={settings.view.path}
            onChange={(profile) => update({ profile })}
          />
        </TabsContent>
        <SaveBar
          dirty={settings.dirty}
          saving={settings.saving}
          error={settings.error}
          saved={settings.justSaved}
          onSave={() => void settings.save().then(feed.refresh)}
          onReset={settings.reset}
        />
      </div>
    </Tabs>
  )
}
