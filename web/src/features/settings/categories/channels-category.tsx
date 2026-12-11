import { useTranslation } from "react-i18next"

import type { CategoryProps } from "@/features/settings/categories"
import { CHANNELS } from "@/features/settings/domain/draft"
import { ChannelCard } from "@/features/settings/sections/channel-card"
import { AccessCard } from "@/features/settings/sections/info-cards"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** Telegram and Discord bots, and where access is decided. */
export function ChannelsCategory({ settings, feed }: CategoryProps) {
  const { t } = useTranslation()
  const { draft, update } = settings
  return (
    <div className="flex flex-col gap-4">
      {feed.stale && <p className="text-xs text-muted-foreground">{t("channels.stale")}</p>}
      <MasonryGrid>
        {CHANNELS.map((id) => (
          <ChannelCard
            key={id}
            id={id}
            enabled={draft.channels[id].enabled}
            savedEnabled={settings.view.channels[id].enabled}
            tokenName={settings.view.channels[id].token_name}
            keySources={settings.keySources}
            feed={feed}
            onToggle={(enabled) => update({ channels: { ...draft.channels, [id]: { enabled } } })}
            onKeyChange={(env, stored) => {
              settings.setKeySource(env, stored)
              feed.refresh()
            }}
          />
        ))}
        <AccessCard />
      </MasonryGrid>
    </div>
  )
}
