import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"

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
import { hashSegments } from "@/shared/lib/use-route"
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

/** The category in `#/settings/<category>`, so a category can be linked to and survives a reload. */
function initialCategory(): CategoryId {
  const [, category = ""] = hashSegments()
  return isCategory(category) ? category : "assistant"
}

export function SettingsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.config(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader title={t("nav.settings")} description={t("pages.settings")} />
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
  const [category, setCategory] = useState<CategoryId>(initialCategory)
  const choose = (id: CategoryId) => {
    setCategory(id)
    // Replace, not push: switching categories should not fill the back button's history.
    window.history.replaceState(null, "", `#/settings/${id}`)
  }

  return (
    <Tabs value={category} onValueChange={(id) => choose(id as CategoryId)} className="gap-4">
      <SettingsNav value={category} onChange={choose} />
      {CATEGORIES.map(({ id }) => {
        const Category = PAGES[id]
        return (
          <TabsContent key={id} value={id} className="flex flex-col gap-4">
            <p className="max-w-3xl text-sm text-muted-foreground">{t(`layout.categories.${id}.description`)}</p>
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
    </Tabs>
  )
}
