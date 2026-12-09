import { useState } from "react"
import { useTranslation } from "react-i18next"
import { PlusIcon, XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Checkbox } from "@/components/ui/checkbox"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"
import { Slider } from "@/components/ui/slider"
import { LISTEN_MODES, MAX_VOLUME, toggle, type Draft } from "@/features/settings/domain/draft"

type Voice = Draft["voice"]

export function VoiceSection({ voice, onChange }: { voice: Voice; onChange: (voice: Voice) => void }) {
  const { t } = useTranslation()
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.voice.title")}</CardTitle>
        <CardDescription>{t("settings.voice.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <FieldSet>
            <FieldLegend variant="label">{t("settings.voice.listen")}</FieldLegend>
            <FieldDescription>{t("settings.voice.listenHint")}</FieldDescription>
            <FieldGroup className="gap-3">
              {LISTEN_MODES.map((mode) => {
                const checked = voice.listen.includes(mode)
                const last = checked && voice.listen.length === 1
                return (
                  <Field key={mode} orientation="horizontal">
                    <Checkbox
                      id={`listen-${mode}`}
                      checked={checked}
                      disabled={last}
                      onCheckedChange={(on) => onChange({ ...voice, listen: toggle(voice.listen, mode, on === true) })}
                    />
                    <FieldContent>
                      <FieldLabel htmlFor={`listen-${mode}`}>{t(`overview.modes.${mode}`)}</FieldLabel>
                      <FieldDescription>{t(`settings.voice.modeHints.${mode}`)}</FieldDescription>
                    </FieldContent>
                  </Field>
                )
              })}
            </FieldGroup>
          </FieldSet>
          <NamesField names={voice.names} onChange={(names) => onChange({ ...voice, names })} />
          <Field>
            <div className="flex items-center justify-between">
              <FieldLabel htmlFor="volume-ceiling">{t("overview.ceiling")}</FieldLabel>
              <span className="font-mono text-sm tabular-nums">{voice.volume_ceiling} %</span>
            </div>
            <Slider
              id="volume-ceiling"
              min={0}
              max={MAX_VOLUME}
              step={5}
              value={[voice.volume_ceiling]}
              onValueChange={([value]) => onChange({ ...voice, volume_ceiling: value })}
            />
            <FieldDescription>{t("settings.voice.ceilingHint", { max: MAX_VOLUME })}</FieldDescription>
          </Field>
        </FieldGroup>
      </CardContent>
    </Card>
  )
}

function NamesField({ names, onChange }: { names: string[]; onChange: (names: string[]) => void }) {
  const { t } = useTranslation()
  const [value, setValue] = useState("")
  const add = () => {
    const name = value.trim()
    if (name && !names.includes(name)) onChange([...names, name])
    setValue("")
  }
  return (
    <Field>
      <FieldLabel htmlFor="names">{t("settings.voice.names")}</FieldLabel>
      {names.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {names.map((name) => (
            <Badge key={name} variant="secondary" className="gap-1 pr-1">
              {name}
              <button
                type="button"
                className="rounded-sm opacity-70 hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                aria-label={t("settings.remove", { name })}
                onClick={() => onChange(names.filter((n) => n !== name))}
              >
                <XIcon className="size-3" />
              </button>
            </Badge>
          ))}
        </div>
      )}
      <InputGroup>
        <InputGroupInput
          id="names"
          value={value}
          placeholder={t("settings.voice.namesPlaceholder")}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault()
              add()
            }
          }}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton onClick={add} disabled={!value.trim()} aria-label={t("settings.add")}>
            <PlusIcon />
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>{t("settings.voice.namesHint")}</FieldDescription>
    </Field>
  )
}
