import { useState } from "react"
import { useTranslation } from "react-i18next"
import { DownloadIcon, PauseIcon, PlayIcon, RadioIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Separator } from "@/components/ui/separator"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { download } from "@/features/recordings/download"
import { clock } from "@/features/recordings/format"
import { TrackRow } from "@/features/recordings/track-row"
import { useMultitrack, type Multitrack } from "@/features/recordings/use-multitrack"
import { MIX } from "@/shared/api/recordings-client"
import type { Recording, RecordingRoom } from "@/shared/api/recordings-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { LoadError } from "@/shared/ui/load-error"

type PlayerProps = { recording: Recording; rooms: RecordingRoom[] }

/** Every layer of one recording, played in step with per-layer mute, solo and volume. */
export function MultitrackPlayer(props: PlayerProps) {
  // A retry remounts the tracks, which fetches every layer again.
  const [attempt, setAttempt] = useState(0)
  return <Tracks key={attempt} {...props} onRetry={() => setAttempt((n) => n + 1)} />
}

function Tracks({ recording, rooms, onRetry }: PlayerProps & { onRetry: () => void }) {
  const { t } = useTranslation()
  const client = useClient().recordings
  const player = useMultitrack(client, recording, recording.layers)
  const progress = recording.duration_ms > 0 ? Math.min(1, player.position / recording.duration_ms) : 0
  const seek = (share: number) => player.seek(share * recording.duration_ms)
  const anySolo = Object.values(player.mix).some((track) => track.solo)
  const save = (layer: string) => void download(client, recording, layer).catch(notifyError)

  if (player.error) return <LoadError error={player.error} onRetry={onRetry} />
  if (!player.ready) {
    return (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <Spinner /> {t("recordings.loading")}
      </p>
    )
  }
  return (
    <div className="@container flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-2">
        <Button
          size="sm"
          onClick={player.toggle}
          aria-label={player.playing ? t("recordings.pause") : t("recordings.play")}
        >
          {player.playing ? <PauseIcon /> : <PlayIcon />}
          {player.playing ? t("recordings.pause") : t("recordings.play")}
        </Button>
        <span className="font-mono text-xs text-muted-foreground tabular-nums">
          {clock(player.position)} / {clock(recording.duration_ms)}
        </span>
        <div className="ml-auto flex flex-wrap items-center gap-2">
          <Button variant="outline" size="sm" onClick={() => save(MIX)}>
            <DownloadIcon />
            {t("recordings.downloadMix")}
          </Button>
          {rooms.length > 0 && <PlayInRoom recording={recording} rooms={rooms} layer={soloed(player)} />}
        </div>
      </div>
      <Separator />
      <div className="flex flex-col gap-3">
        {recording.layers.map((layer) => (
          <TrackRow
            key={layer.id}
            layer={layer}
            mix={player.mix[layer.id]}
            silenced={anySolo && !player.mix[layer.id].solo}
            peaks={player.peaks[layer.id]}
            progress={progress}
            onChange={(change) => player.change(layer.id, change)}
            onSeek={seek}
            onDownload={() => save(layer.id)}
          />
        ))}
      </div>
    </div>
  )
}

/** The one soloed layer, which "play in room" sends instead of the mix. */
function soloed(player: Multitrack): string | undefined {
  const solo = Object.entries(player.mix).filter(([, track]) => track.solo)
  return solo.length === 1 ? solo[0][0] : undefined
}

type PlayInRoomProps = { recording: Recording; rooms: RecordingRoom[]; layer: string | undefined }

/** Queues the mix, or the soloed layer, in a voice room through the music player. */
function PlayInRoom({ recording, rooms, layer }: PlayInRoomProps) {
  const { t } = useTranslation()
  const client = useClient().recordings
  const [room, setRoom] = useState(rooms[0].key)
  const [busy, setBusy] = useState(false)
  const chosen = rooms.find((candidate) => candidate.key === room) ?? rooms[0]

  const play = async () => {
    setBusy(true)
    try {
      const title = await client.play(recording.id, chosen.key, layer)
      notifySuccess(t("recordings.playing", { title }))
    } catch (e) {
      notifyError(e)
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="flex items-center gap-1">
      {rooms.length > 1 && (
        <Select value={chosen.key} onValueChange={setRoom}>
          <SelectTrigger size="sm" aria-label={t("recordings.rooms.title")} className="max-w-48">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {rooms.map((candidate) => (
              <SelectItem key={candidate.key} value={candidate.key}>
                {candidate.channel}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
      <Button variant="outline" size="sm" disabled={busy} onClick={() => void play()}>
        {busy ? <Spinner /> : <RadioIcon />}
        {t("recordings.playIn", { room: chosen.channel })}
      </Button>
    </div>
  )
}
