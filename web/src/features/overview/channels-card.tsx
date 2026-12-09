import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ChannelList } from "@/features/channels/channel-list"
import { useChannelStatus } from "@/features/channels/use-channel-status"
import type { ChannelStatus } from "@/shared/api/schema"

/** Chat channel states, refreshed while the overview is open. */
export function ChannelsCard({ initial }: { initial: ChannelStatus[] }) {
  const { t } = useTranslation()
  const { channels } = useChannelStatus()
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("channels.title")}</CardTitle>
        <CardDescription>{t("channels.overviewHint")}</CardDescription>
      </CardHeader>
      <CardContent>
        <ChannelList channels={channels ?? initial} />
      </CardContent>
    </Card>
  )
}
