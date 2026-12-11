import { useState } from "react"
import { useTranslation } from "react-i18next"
import { CircleIcon, MicIcon, SquareIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import type { RecordingRoom } from "@/shared/api/recordings-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { SettingsCard } from "@/shared/ui/settings-card"
import { StatusDot } from "@/shared/ui/status-dot"

/** The voice rooms Sintra is in, each with a record or stop button. */
export function RoomsCard({ rooms, onChanged }: { rooms: RecordingRoom[]; onChanged: () => void }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={MicIcon} title={t("recordings.rooms.title")} description={t("recordings.rooms.description")}>
      {rooms.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t("recordings.rooms.none")}</p>
      ) : (
        <ItemGroup className="gap-2">
          {rooms.map((room) => (
            <RoomItem key={room.key} room={room} onChanged={onChanged} />
          ))}
        </ItemGroup>
      )}
    </SettingsCard>
  )
}

function RoomItem({ room, onChanged }: { room: RecordingRoom; onChanged: () => void }) {
  const { t } = useTranslation()
  const client = useClient().recordings
  const [busy, setBusy] = useState(false)
  const live = room.recording !== undefined

  const toggle = async () => {
    setBusy(true)
    try {
      if (live) {
        await client.stop(room.key)
        notifySuccess(t("recordings.rooms.stopped"))
      } else {
        await client.start(room.key)
        notifySuccess(t("recordings.rooms.started"))
      }
      onChanged()
    } catch (e) {
      notifyError(e)
    } finally {
      setBusy(false)
    }
  }
  return (
    <Item variant="outline" size="sm">
      <ItemContent>
        <ItemTitle>
          {live && <StatusDot tone="live" />}
          {room.channel}
        </ItemTitle>
        <ItemDescription>
          {room.guild} · {live ? t("recordings.rooms.live") : t("recordings.rooms.people", { count: room.people })}
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        <Button variant={live ? "destructive" : "outline"} size="sm" disabled={busy} onClick={() => void toggle()}>
          {busy ? <Spinner /> : live ? <SquareIcon /> : <CircleIcon className="fill-destructive text-destructive" />}
          {live ? t("recordings.rooms.stop") : t("recordings.rooms.start")}
        </Button>
      </ItemActions>
    </Item>
  )
}
