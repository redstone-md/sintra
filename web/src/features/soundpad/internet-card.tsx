import { useState } from "react"
import { useTranslation } from "react-i18next"
import { LinkIcon, PlusIcon, SearchIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldError } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { seconds } from "@/features/soundpad/format"
import { PlayButton } from "@/features/soundpad/sound-item"
import type { Player } from "@/features/soundpad/use-player"
import type { Candidate, SoundFetch, SoundSearch } from "@/shared/api/sounds-schema"
import { errorText, notifyError, notifySuccess } from "@/shared/lib/notify"

type InternetCardProps = {
  freesound: boolean
  player: Player
  onAdded: () => void
}

/** Search MyInstants and Freesound, or add a link straight away. */
export function InternetCard({ freesound, player, onAdded }: InternetCardProps) {
  const { t } = useTranslation()
  const client = useClient()
  const [text, setText] = useState("")
  const [result, setResult] = useState<SoundSearch | null>(null)
  const [busy, setBusy] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const isLink = /^https?:\/\//i.test(text.trim())

  const search = async () => {
    setBusy("search")
    setError(null)
    try {
      setResult(await client.searchSounds(text.trim()))
    } catch (e) {
      setResult(null)
      setError(errorText(e))
    } finally {
      setBusy(null)
    }
  }

  const add = async (key: string, body: SoundFetch) => {
    setBusy(key)
    try {
      const sound = await client.fetchSound(body)
      notifySuccess(t("soundpad.internet.added", { name: sound.name }))
      onAdded()
    } catch (e) {
      notifyError(e)
    } finally {
      setBusy(null)
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("soundpad.internet.title")}</CardTitle>
        <CardDescription>{t("soundpad.internet.hint")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <form
          className="flex gap-2"
          onSubmit={(e) => {
            e.preventDefault()
            if (!text.trim()) return
            if (isLink) void add("link", { url: text.trim() })
            else void search()
          }}
        >
          <Field className="flex-1" data-invalid={error ? true : undefined}>
            <Input
              aria-label={t("soundpad.internet.title")}
              placeholder={t("soundpad.internet.placeholder")}
              value={text}
              onChange={(e) => setText(e.target.value)}
            />
            {error && <FieldError>{error}</FieldError>}
          </Field>
          <Button type="submit" variant="outline" disabled={!text.trim() || busy !== null}>
            {busy === "search" || busy === "link" ? <Spinner /> : isLink ? <LinkIcon /> : <SearchIcon />}
            {isLink ? t("soundpad.internet.addLink") : t("soundpad.internet.search")}
          </Button>
        </form>
        {!freesound && <p className="text-xs text-muted-foreground">{t("soundpad.internet.noFreesound")}</p>}
        {result && (
          <Results result={result} player={player} busy={busy} onAdd={(c) => void add(c.audio_url, { candidate: c })} />
        )}
      </CardContent>
    </Card>
  )
}

type ResultsProps = {
  result: SoundSearch
  player: Player
  busy: string | null
  onAdd: (candidate: Candidate) => void
}

function Results({ result, player, busy, onAdd }: ResultsProps) {
  const { t } = useTranslation()
  if (result.soundpad.length === 0 && result.internet.length === 0) {
    return <p className="text-sm text-muted-foreground">{t("soundpad.internet.nothing")}</p>
  }
  return (
    <div className="flex flex-col gap-2">
      {result.soundpad.length > 0 && (
        <p className="text-xs text-muted-foreground">
          {t("soundpad.internet.local")}: {result.soundpad.map((sound) => sound.name).join(", ")}
        </p>
      )}
      <ItemGroup className="gap-2">
        {result.internet.map((candidate) => (
          <Item key={candidate.audio_url} variant="outline" size="xs">
            <ItemMedia>
              <PlayButton
                label={t("soundpad.play", { name: candidate.title })}
                playing={player.playing === candidate.audio_url}
                onToggle={() => player.toggle(candidate.audio_url, () => Promise.resolve(candidate.audio_url))}
              />
            </ItemMedia>
            <ItemContent className="min-w-0">
              <ItemTitle className="flex flex-wrap items-center gap-2">
                <span className="truncate">{candidate.title}</span>
                <Badge variant="secondary">{t(`soundpad.source.${candidate.source}`)}</Badge>
                {candidate.duration_ms !== undefined && (
                  <span className="text-xs text-muted-foreground">{seconds(candidate.duration_ms)}</span>
                )}
              </ItemTitle>
              {candidate.licence && (
                <ItemDescription className="line-clamp-1">
                  {t("soundpad.internet.licence", {
                    licence: candidate.licence,
                  })}
                </ItemDescription>
              )}
            </ItemContent>
            <ItemActions>
              <Button size="sm" variant="outline" disabled={busy !== null} onClick={() => onAdd(candidate)}>
                {busy === candidate.audio_url ? <Spinner /> : <PlusIcon />}
                {t("soundpad.internet.add")}
              </Button>
            </ItemActions>
          </Item>
        ))}
      </ItemGroup>
    </div>
  )
}
