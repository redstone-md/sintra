import { useTranslation } from "react-i18next"

import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { ChannelStateBadge } from "@/features/channels/channel-state-badge"
import type { ChannelStatus } from "@/shared/api/schema"

/** One row per channel with its state and, on error, the reason. */
export function ChannelList({ channels }: { channels: ChannelStatus[] }) {
  const { t } = useTranslation()
  return (
    <ItemGroup className="gap-2">
      {channels.map((channel) => (
        <Item key={channel.id} variant="outline" size="sm">
          <ItemContent>
            <ItemTitle>{t(`channels.names.${channel.id}`, { defaultValue: channel.id })}</ItemTitle>
            <ItemDescription className="line-clamp-3">
              {channel.detail ?? t(`channels.hints.${channel.state}`)}
            </ItemDescription>
          </ItemContent>
          <ItemActions>
            <ChannelStateBadge state={channel.state} />
          </ItemActions>
        </Item>
      ))}
    </ItemGroup>
  )
}
