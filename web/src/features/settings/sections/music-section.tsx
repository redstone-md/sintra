import { useTranslation } from "react-i18next"
import { TriangleAlertIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { SOURCES, toggle, type Draft } from "@/features/settings/domain/draft"

type Music = Draft["music"]

export function MusicSection({ music, onChange }: { music: Music; onChange: (music: Music) => void }) {
  const { t } = useTranslation()
  const spotify = music.sources.includes("spotify")
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.music.title")}</CardTitle>
        <CardDescription>{t("settings.music.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup className="gap-4">
          {SOURCES.map((source) => {
            const checked = music.sources.includes(source)
            const last = checked && music.sources.length === 1
            return (
              <Field key={source} orientation="horizontal">
                <FieldContent>
                  <FieldLabel htmlFor={`source-${source}`}>{t(`settings.music.sources.${source}`)}</FieldLabel>
                  <FieldDescription>{t(`settings.music.hints.${source}`)}</FieldDescription>
                </FieldContent>
                <Switch
                  id={`source-${source}`}
                  checked={checked}
                  disabled={last}
                  onCheckedChange={(on) => onChange({ sources: toggle(music.sources, source, on) })}
                />
              </Field>
            )
          })}
          {spotify && (
            <Alert>
              <TriangleAlertIcon />
              <AlertTitle>{t("settings.music.spotifyTitle")}</AlertTitle>
              <AlertDescription>{t("settings.music.spotifyText")}</AlertDescription>
            </Alert>
          )}
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
