import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { DownloadIcon, SearchIcon, Volume2Icon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group"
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
import { LoadError } from "@/shared/ui/load-error"
import { Reveal } from "@/shared/ui/motion"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** The soundpad: stored sounds with previews, internet search and uploads. */
export function SoundpadPage() {
  const { t, i18n } = useTranslation()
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
  const span = (ms: number) =>
    t("dash.soundpad.seconds", { value: (ms / 1000).toLocaleString(i18n.language, { maximumFractionDigits: 1 }) })
  return (
    <Page>
      <PageHeader
        icon={Volume2Icon}
        title={t("soundpad.title")}
        description={t("soundpad.hint", { seconds: ready?.max_seconds ?? 10 })}
        actions={
          <Button variant="outline" disabled={seeding} onClick={() => void seed()}>
            {seeding ? <Spinner /> : <DownloadIcon />}
            {t("soundpad.seed")}
          </Button>
        }
        stats={
          ready
            ? [
                { label: t("dash.soundpad.sounds"), value: ready.sounds.length },
                { label: t("dash.soundpad.length"), value: span(ready.sounds.reduce((sum, s) => sum + s.duration_ms, 0)) },
                { label: t("dash.soundpad.limit"), value: span(ready.max_seconds * 1000) },
                {
                  label: "Freesound",
                  value: ready.freesound ? t("layout.schedule.on") : t("layout.schedule.off"),
                  tone: ready.freesound ? "success" : "muted",
                },
              ]
            : undefined
        }
      />
      {/* The pads take the room; the ways to add a sound sit in a rail beside them. */}
      <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_24rem]">
        <div className="flex min-w-0 flex-col gap-4">
          {resource.state === "loading" && <PageSkeleton blocks={["h-10", "h-16", "h-16", "h-16"]} />}
          {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
          {ready && <SoundList sounds={ready} player={player} onChanged={reload} />}
        </div>
        <div className="flex flex-col gap-4">
          <InternetCard freesound={ready?.freesound ?? false} player={player} onAdded={reload} />
          <UploadCard onUploaded={reload} />
        </div>
      </div>
    </Page>
  )
}

function SoundList({ sounds, player, onChanged }: { sounds: Sounds; player: Player; onChanged: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [editing, setEditing] = useState<Sound | null>(null)
  const [query, setQuery] = useState("")

  if (sounds.sounds.length === 0) {
    return (
      <EmptyState framed icon={Volume2Icon} title={t("soundpad.emptyTitle")} description={t("soundpad.emptyText")} />
    )
  }
  const needle = query.trim().toLowerCase()
  const shown = needle
    ? sounds.sounds.filter((sound) => [sound.name, ...sound.aliases, ...sound.tags].some((word) => word.toLowerCase().includes(needle)))
    : sounds.sounds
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
    <div className="flex flex-col gap-3">
      <InputGroup className="max-w-sm">
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupInput
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t("dash.soundpad.filter")}
          aria-label={t("dash.soundpad.filter")}
        />
      </InputGroup>
      {shown.length === 0 && (
        <EmptyState framed icon={SearchIcon} title={t("dash.soundpad.noMatch")} description={query} />
      )}
      {/* Pads are one row high each, so a plain grid lines them up better than masonry. */}
      <div className="@container">
        <div className="grid gap-3 @xl:grid-cols-2">
          {shown.map((sound, index) => (
            <Reveal key={sound.id} index={index}>
              <SoundItem
                sound={sound}
                playing={player.playing === sound.id}
                onToggle={() => player.toggle(sound.id, () => client.soundAudio(sound.id))}
                onEdit={() => setEditing(sound)}
                onRemove={() => void remove(sound)}
              />
            </Reveal>
          ))}
        </div>
      </div>
      <p className="font-mono text-xs break-all text-muted-foreground">{t("soundpad.dir", { dir: sounds.dir })}</p>
      <EditDialog sound={editing} onClose={() => setEditing(null)} onSaved={onChanged} />
    </div>
  )
}
