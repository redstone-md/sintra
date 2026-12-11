import { useTranslation } from "react-i18next"
import { PencilIcon, PlayIcon, SquareIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@/components/ui/item"
import { seconds } from "@/features/soundpad/format"
import type { Sound } from "@/shared/api/sounds-schema"
import { ConfirmAction } from "@/shared/ui/confirm-action"

type PlayButtonProps = {
  label: string
  playing: boolean
  onToggle: () => void
}

/** Play or stop one preview. */
export function PlayButton({ label, playing, onToggle }: PlayButtonProps) {
  const { t } = useTranslation()
  const text = playing ? t("soundpad.stop") : label
  return (
    <Button
      variant={playing ? "secondary" : "outline"}
      size="icon-sm"
      aria-label={text}
      title={text}
      onClick={onToggle}
    >
      {playing ? <SquareIcon /> : <PlayIcon />}
    </Button>
  )
}

type SoundItemProps = {
  sound: Sound
  playing: boolean
  onToggle: () => void
  onEdit: () => void
  onRemove: () => void
}

/** One stored sound: preview, names, where it came from, edit and remove. */
export function SoundItem({ sound, playing, onToggle, onEdit, onRemove }: SoundItemProps) {
  const { t } = useTranslation()
  return (
    <Item variant="outline" size="sm" className="bg-card">
      <ItemMedia>
        <PlayButton label={t("soundpad.play", { name: sound.name })} playing={playing} onToggle={onToggle} />
      </ItemMedia>
      <ItemContent className="min-w-0">
        <ItemTitle className="flex flex-wrap items-center gap-2">
          <span>{sound.name}</span>
          <Badge variant="secondary">{t(`soundpad.source.${sound.source}`)}</Badge>
          {sound.duration_ms > 0 && <span className="text-xs text-muted-foreground">{seconds(sound.duration_ms)}</span>}
          {sound.trimmed && <Badge variant="outline">{t("soundpad.trimmed")}</Badge>}
        </ItemTitle>
        {(sound.aliases.length > 0 || sound.tags.length > 0) && (
          <ItemDescription className="line-clamp-1">
            {[...sound.aliases, ...sound.tags.map((tag) => `#${tag}`)].join(" · ")}
          </ItemDescription>
        )}
        {sound.licence && (
          <p className="truncate text-xs text-muted-foreground" title={sound.url}>
            {[sound.licence, sound.attribution].filter(Boolean).join(" · ")}
          </p>
        )}
      </ItemContent>
      <ItemActions>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("soundpad.edit")}
          title={t("soundpad.edit")}
          onClick={onEdit}
        >
          <PencilIcon />
        </Button>
        <ConfirmAction
          destructive
          title={t("soundpad.removeTitle", { name: sound.name })}
          description={t("soundpad.removeText")}
          confirmLabel={t("soundpad.remove")}
          onConfirm={onRemove}
        >
          <Button variant="ghost" size="icon-sm" aria-label={t("soundpad.remove")} title={t("soundpad.remove")}>
            <Trash2Icon />
          </Button>
        </ConfirmAction>
      </ItemActions>
    </Item>
  )
}
