import { useState } from "react"
import { useTranslation } from "react-i18next"
import { AudioLinesIcon, ChevronUpIcon, PlayIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTrigger } from "@/components/ui/popover"
import { useClient } from "@/features/auth/session-context"
import { clock, size, speakers, started, totalBytes } from "@/features/recordings/format"
import { MultitrackPlayer } from "@/features/recordings/multitrack-player"
import type { Recording, RecordingRoom } from "@/shared/api/recordings-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { SettingsCard } from "@/shared/ui/settings-card"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const TONES = { recording: "live", complete: "success", interrupted: "warning" } as const satisfies Record<
  Recording["status"],
  Tone
>

type RecordingCardProps = {
  recording: Recording
  rooms: RecordingRoom[]
  open: boolean
  onToggle: () => void
  onRemoved: () => void
}

/** One recording: when, how long, who spoke; opens into the multitrack player. */
export function RecordingCard({ recording, rooms, open, onToggle, onRemoved }: RecordingCardProps) {
  const { t, i18n } = useTranslation()
  const live = recording.status === "recording"
  const turns = recording.markers.filter((marker) => marker.kind === "turn").length
  const people = speakers(recording)
  return (
    <SettingsCard
      icon={AudioLinesIcon}
      title={recording.room.name || recording.room.channel}
      description={`${started(recording, i18n.language)} · ${clock(recording.duration_ms)} · ${size(totalBytes(recording), i18n.language)}`}
      action={
        <Badge variant="outline" className="gap-1.5">
          <StatusDot tone={TONES[recording.status]} />
          {t(`recordings.status.${recording.status}`)}
        </Badge>
      }
    >
      <div className="flex flex-col gap-3">
        {people.length > 0 && (
          <div className="flex flex-wrap items-center gap-1.5" aria-label={t("recordings.participants")}>
            {people.map((layer) => (
              <Badge key={layer.id} variant="secondary">
                {layer.label}
              </Badge>
            ))}
          </div>
        )}
        <p className="text-xs text-muted-foreground">
          {t("recordings.layers", { count: recording.layers.length })} ·{" "}
          {t("recordings.markers", { turns, interruptions: recording.markers.length - turns })}
        </p>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant={open ? "secondary" : "outline"}
            size="sm"
            disabled={live}
            title={live ? t("recordings.live") : undefined}
            aria-expanded={open}
            onClick={onToggle}
          >
            {open ? <ChevronUpIcon /> : <PlayIcon />}
            {open ? t("recordings.close") : t("recordings.open")}
          </Button>
          <RemoveButton recording={recording} disabled={live} onRemoved={onRemoved} />
        </div>
        {open && <MultitrackPlayer recording={recording} rooms={rooms} />}
      </div>
    </SettingsCard>
  )
}

type RemoveProps = { recording: Recording; disabled: boolean; onRemoved: () => void }

/** Deletes the recording after a second click in a small confirmation. */
function RemoveButton({ recording, disabled, onRemoved }: RemoveProps) {
  const { t } = useTranslation()
  const client = useClient().recordings
  const [open, setOpen] = useState(false)

  const remove = async () => {
    try {
      await client.remove(recording.id)
      notifySuccess(t("recordings.removed"))
      setOpen(false)
      onRemoved()
    } catch (e) {
      notifyError(e)
    }
  }
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button variant="ghost" size="sm" disabled={disabled}>
          <Trash2Icon />
          {t("recordings.remove")}
        </Button>
      </PopoverTrigger>
      <PopoverContent className="flex w-64 flex-col gap-3">
        <PopoverHeader>
          <PopoverDescription>{t("recordings.removeConfirm")}</PopoverDescription>
        </PopoverHeader>
        <Button variant="destructive" size="sm" onClick={() => void remove()}>
          {t("recordings.remove")}
        </Button>
      </PopoverContent>
    </Popover>
  )
}
