import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { SettingsIcon } from "lucide-react"

import { Tabs, TabsContent } from "@/components/ui/tabs"
import { useClient } from "@/features/auth/session-context"
import { useChannelStatus } from "@/features/channels/use-channel-status"
import { CATEGORIES, isCategory, type CategoryId, type CategoryProps } from "@/features/settings/categories"
import { AssistantCategory } from "@/features/settings/categories/assistant-category"
import { AutomationCategory } from "@/features/settings/categories/automation-category"
import { ChannelsCategory } from "@/features/settings/categories/channels-category"
import { MediaCategory } from "@/features/settings/categories/media-category"
import { ModelsCategory } from "@/features/settings/categories/models-category"
import { SpeechCategory } from "@/features/settings/categories/speech-category"
import { SystemCategory } from "@/features/settings/categories/system-category"
import { VoiceCategory } from "@/features/settings/categories/voice-category"
import { SaveBar } from "@/features/settings/save-bar"
import { SettingsNav } from "@/features/settings/settings-nav"
import { useSettings } from "@/features/settings/use-settings"
import type { ConfigView } from "@/shared/api/schema"
import { useSubRoute } from "@/shared/lib/use-route"
import { Reveal } from "@/shared/ui/motion"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

const PAGES: Record<CategoryId, (props: CategoryProps) => React.ReactNode> = {
  assistant: AssistantCategory,
  models: ModelsCategory,
  voice: VoiceCategory,
  speech: SpeechCategory,
  media: MediaCategory,
  automation: AutomationCategory,
  channels: ChannelsCategory,
  system: SystemCategory,
}


export function SettingsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.config(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader icon={SettingsIcon} title={t("nav.settings")} description={t("pages.settings")} />
      {resource.state === "loading" && <PageSkeleton blocks={["h-10", "h-96"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <SettingsEditor saved={resource.data} />}
    </Page>
  )
}

function SettingsEditor({ saved }: { saved: ConfigView }) {
  const { t } = useTranslation()
  const settings = useSettings(saved)
  const feed = useChannelStatus()
  // The category lives in `#/settings/<category>`: the sidebar links there, and a reload keeps it.
  const sub = useSubRoute()
  const category: CategoryId = isCategory(sub) ? sub : "assistant"
  const choose = (id: CategoryId) => {
    window.location.hash = `#/settings/${id}`
  }

  return (
    <Tabs
      value={category}
      onValueChange={(id) => choose(id as CategoryId)}
      orientation="vertical"
      className="flex-col gap-4 lg:flex-row lg:gap-6"
    >
      <SettingsNav value={category} onChange={choose} />
      <div className="flex min-w-0 flex-1 flex-col gap-4">
        {CATEGORIES.map(({ id, icon: Icon }) => {
          const Category = PAGES[id]
          return (
            <TabsContent key={id} value={id} className="flex flex-col gap-4">
              <Reveal index={0} className="flex items-start gap-3">
                <Icon className="mt-0.5 size-5 shrink-0 text-primary" aria-hidden />
                <div className="flex flex-col gap-0.5">
                  <h2 className="text-lg font-semibold tracking-tight">{t(`layout.categories.${id}.title`)}</h2>
                  <p className="max-w-3xl text-sm text-muted-foreground">{t(`layout.categories.${id}.description`)}</p>
                </div>
              </Reveal>
              <Category settings={settings} feed={feed} />
            </TabsContent>
          )
        })}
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
