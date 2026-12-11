import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { DiscIcon } from "lucide-react"

import { useClient } from "@/features/auth/session-context"
import { size } from "@/features/recordings/format"
import { StorageCard } from "@/features/recordings/storage-card"
import { RecordingCard } from "@/features/recordings/recording-card"
import { RoomsCard } from "@/features/recordings/rooms-card"
import type { Recording, Recordings } from "@/shared/api/recordings-schema"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { EmptyState } from "@/shared/ui/empty-state"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Recorded voice-room conversations: rooms to record, storage, and a player per recording. */
export function RecordingsPage() {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.recordings.list(), [client])
  const [resource, reload] = useResource(load)
  const ready = resource.state === "ready" ? resource.data : null

  return (
    <Page>
      <PageHeader
        icon={DiscIcon}
        title={t("recordings.title")}
        description={t("recordings.hint")}
        stats={
          ready
            ? [
                { label: t("dash.recordings.count"), value: ready.recordings.length },
                {
                  label: t("dash.recordings.now"),
                  value: ready.rooms.filter((room) => room.recording).length,
                  tone: ready.rooms.some((room) => room.recording) ? "danger" : "muted",
                },
                { label: t("dash.recordings.rooms"), value: ready.rooms.length },
                { label: t("dash.recordings.used"), value: size(ready.used_bytes, i18n.language) },
              ]
            : undefined
        }
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-32", "h-16", "h-16"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {ready && (
        <>
          <BentoGrid>
            <BentoTile size="wide">
              <RoomsCard rooms={ready.rooms} onChanged={reload} />
            </BentoTile>
            <BentoTile size="wide">
              <StorageCard recordings={ready} />
            </BentoTile>
          </BentoGrid>
          <RecordingList recordings={ready} onChanged={reload} />
        </>
      )}
    </Page>
  )
}

function RecordingList({ recordings, onChanged }: { recordings: Recordings; onChanged: () => void }) {
  const { t } = useTranslation()
  // The opened recording is kept as it was when opened, so a list refresh does not reload its tracks.
  const [open, setOpen] = useState<Recording | null>(null)

  if (recordings.recordings.length === 0) {
    return (
      <EmptyState framed icon={DiscIcon} title={t("recordings.emptyTitle")} description={t("recordings.emptyText")} />
    )
  }
  return (
    <BentoGrid columns={3}>
      {recordings.recordings.map((recording) => {
        const opened = open?.id === recording.id
        return (
          <BentoTile key={recording.id} size={opened ? "full" : "sm"}>
            <RecordingCard
              recording={opened ? open : recording}
              rooms={recordings.rooms}
              open={opened}
              onToggle={() => setOpen(opened ? null : recording)}
              onRemoved={() => {
                if (opened) setOpen(null)
                onChanged()
              }}
            />
          </BentoTile>
        )
      })}
    </BentoGrid>
  )
}
