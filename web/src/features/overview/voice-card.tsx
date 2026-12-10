import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Separator } from "@/components/ui/separator"
import type { ConfigView } from "@/shared/api/schema"

export function VoiceCard({ config }: { config: ConfigView }) {
  const { t } = useTranslation()
  const { voice, music } = config
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("overview.listening")}</CardTitle>
        <CardDescription>{t("overview.listeningHint")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-3 text-sm">
        <Row label={t("overview.listening")}>
          {voice.listen.map((mode) => (
            <Badge key={mode} variant="secondary">
              {t(`overview.modes.${mode}`, { defaultValue: mode })}
            </Badge>
          ))}
        </Row>
        <Row label={t("overview.names")}>
          {voice.names.length ? (
            voice.names.map((name) => (
              <Badge key={name} variant="outline">
                {name}
              </Badge>
            ))
          ) : (
            <span className="text-muted-foreground">{t("overview.namesBuiltIn")}</span>
          )}
        </Row>
        <Row label={t("overview.ceiling")}>
          <span className="font-medium tabular-nums">{voice.volume_ceiling} %</span>
        </Row>
        <Separator />
        <Row label={t("overview.music")}>
          {music.sources.map((source) => (
            <Badge key={source} variant="secondary">
              {source}
            </Badge>
          ))}
        </Row>
        <p className="text-xs text-muted-foreground">{t("overview.musicHint")}</p>
      </CardContent>
    </Card>
  )
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-start justify-between gap-4">
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <div className="flex flex-wrap justify-end gap-1.5">{children}</div>
    </div>
  )
}
