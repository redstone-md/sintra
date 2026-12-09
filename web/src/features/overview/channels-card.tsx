import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ChannelList } from "@/features/channels/channel-list"
import { useChannelStatus } from "@/features/channels/use-channel-status"
import type { ChannelStatus } from "@/shared/api/schema"

/** Chat channel states, refreshed while the overview is open. */
export function ChannelsCard({ initial }: { initial: ChannelStatus[] }) {
  const { t } = useTranslation()
  const { channels, stale } = useChannelStatus()
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("channels.title")}</CardTitle>
        <CardDescription>{t("channels.overviewHint")}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-2">
        <ChannelList channels={channels ?? initial} />
        {stale && <p className="text-muted-foreground text-xs">{t("channels.stale")}</p>}
      </CardContent>
    </Card>
  )
}
