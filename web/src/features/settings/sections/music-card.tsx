import { useTranslation } from "react-i18next"
import { MusicIcon, TriangleAlertIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { SOURCES, toggle, type Draft } from "@/features/settings/domain/draft"
import { SettingsCard } from "@/shared/ui/settings-card"

type Music = Draft["music"]

export function MusicCard({ music, onChange }: { music: Music; onChange: (music: Music) => void }) {
  const { t } = useTranslation()
  const spotify = music.sources.includes("spotify")
  return (
    <SettingsCard icon={MusicIcon} title={t("settings.music.title")} description={t("settings.music.description")}>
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
    </SettingsCard>
  )
}
