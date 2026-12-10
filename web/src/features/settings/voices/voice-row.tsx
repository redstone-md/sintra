import { useTranslation } from "react-i18next"
import { DownloadIcon, PlayIcon, TriangleAlertIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { TableCell, TableRow } from "@/components/ui/table"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { Voice } from "@/shared/api/voices-schema"

type VoiceRowProps = {
  voice: Voice
  previewing: boolean
  onDownload: () => void
  onPreview: () => void
}

/** One voice: who speaks, its licence, and download or preview. */
export function VoiceRow({ voice, previewing, onDownload, onPreview }: VoiceRowProps) {
  const { t, i18n } = useTranslation()
  const size = new Intl.NumberFormat(i18n.language, { maximumFractionDigits: 0 }).format(voice.size / 1e6)
  return (
    <TableRow>
      <TableCell>
        <div className="flex flex-wrap items-center gap-1.5 font-medium">
          {voice.speaker}
          {voice.default && <Badge variant="secondary">{t("settings.voices.default")}</Badge>}
        </div>
        <div className="font-mono text-xs text-muted-foreground">{voice.name}</div>
      </TableCell>
      <TableCell className="whitespace-nowrap">
        {voice.locale}-{voice.region} · {t(`settings.voices.gender.${voice.gender}`)}
      </TableCell>
      <TableCell className="hidden max-w-64 text-xs text-muted-foreground md:table-cell">
        <div className="flex items-start gap-1">
          {!voice.commercial && (
            <Tooltip>
              <TooltipTrigger asChild>
                <TriangleAlertIcon
                  className="mt-px size-3.5 shrink-0 text-amber-600 dark:text-amber-400"
                  aria-label={t("settings.voices.nonCommercial")}
                />
              </TooltipTrigger>
              <TooltipContent>{t("settings.voices.nonCommercial")}</TooltipContent>
            </Tooltip>
          )}
          <span>{voice.licence}</span>
        </div>
      </TableCell>
      <TableCell className="text-right whitespace-nowrap">
        <VoiceAction voice={voice} size={size} previewing={previewing} onDownload={onDownload} onPreview={onPreview} />
      </TableCell>
    </TableRow>
  )
}

function VoiceAction({ voice, size, previewing, onDownload, onPreview }: VoiceRowProps & { size: string }) {
  const { t } = useTranslation()
  if (voice.installed) {
    return (
      <Button variant="outline" size="sm" disabled={previewing} onClick={onPreview}>
        {previewing ? <Spinner /> : <PlayIcon />}
        {t("settings.voices.preview")}
      </Button>
    )
  }
  if (voice.download.state === "running") {
    const percent = Math.round(voice.download.progress * 100)
    return (
      <span role="status" className="inline-flex items-center gap-1.5 text-sm text-muted-foreground">
        <Spinner />
        {percent < 100 ? t("settings.voices.downloading", { percent }) : t("settings.voices.unpacking")}
      </span>
    )
  }
  return (
    <div className="flex flex-col items-end gap-1">
      <Button variant="outline" size="sm" onClick={onDownload}>
        <DownloadIcon />
        {t("settings.voices.download", { size })}
      </Button>
      {voice.download.state === "failed" && (
        <span className="max-w-64 text-xs whitespace-normal text-destructive">{voice.download.error}</span>
      )}
    </div>
  )
}
