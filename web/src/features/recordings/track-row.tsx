import { useTranslation } from "react-i18next"
import { DownloadIcon, HeadphonesIcon, VolumeXIcon } from "lucide-react"
import { cn } from "cn"

import { Button } from "@/components/ui/button"
import { Slider } from "@/components/ui/slider"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { TrackMix } from "@/features/recordings/use-multitrack"
import { Waveform } from "@/features/recordings/waveform"
import type { Layer } from "@/shared/api/recordings-schema"

type TrackRowProps = {
  layer: Layer
  mix: TrackMix
  /** Another layer is soloed, so this one is silent. */
  silenced: boolean
  peaks: Uint8Array | undefined
  progress: number
  onChange: (change: Partial<TrackMix>) => void
  onSeek: (share: number) => void
  onDownload: () => void
}

/** One layer in the player: its name, mute, solo, volume, waveform and download. */
export function TrackRow({ layer, mix, silenced, peaks, progress, onChange, onSeek, onDownload }: TrackRowProps) {
  const { t } = useTranslation()
  // People keep their display names; Sintra, music and effects are named in the reader's language.
  const name = layer.kind === "speaker" ? layer.label : t(`recordings.kind.${layer.kind}`)
  return (
    <div className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 @3xl:grid-cols-[11rem_auto_minmax(0,1fr)]">
      <div className="flex min-w-0 items-center gap-2">
        <span className="truncate text-sm font-medium" title={layer.person}>
          {name}
        </span>
      </div>
      <div className="flex items-center gap-1">
        <Toggle
          pressed={mix.muted}
          label={t("recordings.mute", { name })}
          onClick={() => onChange({ muted: !mix.muted })}
        >
          <VolumeXIcon />
        </Toggle>
        <Toggle pressed={mix.solo} label={t("recordings.solo", { name })} onClick={() => onChange({ solo: !mix.solo })}>
          <HeadphonesIcon />
        </Toggle>
        <Slider
          className="w-20"
          min={0}
          max={100}
          step={1}
          value={[Math.round(mix.volume * 100)]}
          onValueChange={([value]) => onChange({ volume: value / 100 })}
          aria-label={t("recordings.volume", { name })}
        />
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("recordings.download", { name })}
          title={t("recordings.download", { name })}
          onClick={onDownload}
        >
          <DownloadIcon />
        </Button>
      </div>
      <Waveform
        className="col-span-full @3xl:col-span-1"
        peaks={peaks}
        progress={progress}
        onSeek={onSeek}
        label={t("recordings.seek")}
        quiet={mix.muted || silenced}
      />
    </div>
  )
}

type ToggleProps = { pressed: boolean; label: string; onClick: () => void; children: React.ReactNode }

/** An icon button that stays highlighted while its setting is on. */
function Toggle({ pressed, label, onClick, children }: ToggleProps) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          variant={pressed ? "secondary" : "ghost"}
          size="icon-sm"
          aria-pressed={pressed}
          aria-label={label}
          onClick={onClick}
          className={cn(pressed && "text-primary")}
        >
          {children}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  )
}
