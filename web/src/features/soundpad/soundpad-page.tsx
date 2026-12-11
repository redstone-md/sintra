import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { DownloadIcon, Volume2Icon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { EditDialog } from "@/features/soundpad/edit-dialog"
import { InternetCard } from "@/features/soundpad/internet-card"
import { SoundItem } from "@/features/soundpad/sound-item"
import { UploadCard } from "@/features/soundpad/upload-card"
import { usePlayer, type Player } from "@/features/soundpad/use-player"
import type { Sound, Sounds } from "@/shared/api/sounds-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { EmptyState } from "@/shared/ui/empty-state"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"
import { MasonryGrid } from "@/shared/ui/masonry-grid"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** The soundpad: stored sounds with previews, internet search and uploads. */
export function SoundpadPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.sounds(), [client])
  const [resource, reload] = useResource(load)
  const player = usePlayer()
  const [seeding, setSeeding] = useState(false)

  const seed = async () => {
    setSeeding(true)
    try {
      const report = await client.seedSounds()
      notifySuccess(
        t("soundpad.seeded", {
          added: report.added.length,
          kept: report.kept.length,
          failed: report.failed.length,
        }),
      )
      reload()
    } catch (e) {
      notifyError(e)
    } finally {
      setSeeding(false)
    }
  }

  const ready = resource.state === "ready" ? resource.data : null
  return (
    <Page>
      <PageHeader
        title={t("soundpad.title")}
        description={t("soundpad.hint", { seconds: ready?.max_seconds ?? 10 })}
        actions={
          <Button variant="outline" disabled={seeding} onClick={() => void seed()}>
            {seeding ? <Spinner /> : <DownloadIcon />}
            {t("soundpad.seed")}
          </Button>
        }
      />
      {/* Ways to add a sound side by side above the collection, which packs as masonry. */}
      <BentoGrid>
        <BentoTile size="wide">
          <InternetCard freesound={ready?.freesound ?? false} player={player} onAdded={reload} />
        </BentoTile>
        <BentoTile size="wide">
          <UploadCard onUploaded={reload} />
        </BentoTile>
      </BentoGrid>
      {resource.state === "loading" && <PageSkeleton blocks={["h-16", "h-16", "h-16"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {ready && <SoundList sounds={ready} player={player} onChanged={reload} />}
    </Page>
  )
}

function SoundList({ sounds, player, onChanged }: { sounds: Sounds; player: Player; onChanged: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [editing, setEditing] = useState<Sound | null>(null)

  if (sounds.sounds.length === 0) {
    return (
      <EmptyState framed icon={Volume2Icon} title={t("soundpad.emptyTitle")} description={t("soundpad.emptyText")} />
    )
  }
  const remove = async (sound: Sound) => {
    try {
      await client.deleteSound(sound.id)
      notifySuccess(t("soundpad.removed", { name: sound.name }))
      onChanged()
    } catch (e) {
      notifyError(e)
    }
  }
  return (
    <div className="flex flex-col gap-2">
      <p className="font-mono text-xs break-all text-muted-foreground">{t("soundpad.dir", { dir: sounds.dir })}</p>
      <MasonryGrid>
        {sounds.sounds.map((sound) => (
          <SoundItem
            key={sound.id}
            sound={sound}
            playing={player.playing === sound.id}
            onToggle={() => player.toggle(sound.id, () => client.soundAudio(sound.id))}
            onEdit={() => setEditing(sound)}
            onRemove={() => void remove(sound)}
          />
        ))}
      </MasonryGrid>
      <EditDialog sound={editing} onClose={() => setEditing(null)} onSaved={onChanged} />
    </div>
  )
}
