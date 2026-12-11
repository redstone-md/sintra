import { useState, type FormEvent } from "react"
import { useTranslation } from "react-i18next"
import { CornerDownLeftIcon, MessageSquareTextIcon, TextCursorInputIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { ParseResultCard } from "@/features/playground/parse-result-card"
import { RunHistory } from "@/features/playground/run-history"
import type { ParseResult } from "@/shared/api/schema"
import { EmptyState } from "@/shared/ui/empty-state"
import { Page, PageHeader } from "@/shared/ui/page"

const EXAMPLES = [
  "Синтра, включи джаз",
  "Синтра, поставь рок на радио",
  "чуть тише",
  "громкость сорок",
  "Hey Sintra, play some lofi",
  "what's playing",
  "Синтра, какая завтра погода?",
]

const HISTORY = 8

/** A console for the phrase parser: type or pick a phrase, see what it triggers, compare recent ones. */
export function PlaygroundPage() {
  const { t } = useTranslation()
  const client = useClient()
  const [phrase, setPhrase] = useState("")
  const [result, setResult] = useState<ParseResult | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)
  const [runs, setRuns] = useState<ParseResult[]>([])

  const run = async (text: string) => {
    setPhrase(text)
    setPending(true)
    setError(null)
    try {
      const parsed = await client.parse(text)
      setResult(parsed)
      // Newest first, one entry per phrase, a short list.
      setRuns((previous) => [parsed, ...previous.filter((run) => run.text !== parsed.text)].slice(0, HISTORY))
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setPending(false)
    }
  }

  const submit = (event: FormEvent) => {
    event.preventDefault()
    if (phrase.trim()) void run(phrase.trim())
  }

  return (
    <Page>
      <PageHeader
        icon={TextCursorInputIcon}
        title={t("playground.title")}
        description={t("playground.description")}
        stats={[
          { label: t("dash.playground.runs"), value: runs.length },
          { label: t("dash.playground.fastRuns"), value: runs.filter((run) => run.fast_intent).length },
          { label: t("dash.playground.addressedRuns"), value: runs.filter((run) => run.addressed).length },
        ]}
      />
      <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]">
        <div className="flex flex-col gap-4">
          <Card>
            <CardContent className="flex flex-col gap-4">
              <form onSubmit={submit} className="flex items-end gap-2">
                <Field className="flex-1">
                  <FieldLabel htmlFor="phrase">{t("playground.label")}</FieldLabel>
                  <Input
                    id="phrase"
                    value={phrase}
                    maxLength={500}
                    placeholder={t("playground.placeholder")}
                    onChange={(event) => setPhrase(event.target.value)}
                  />
                </Field>
                <Button type="submit" disabled={pending || !phrase.trim()}>
                  {pending ? <Spinner /> : <CornerDownLeftIcon />}
                  {t("playground.submit")}
                </Button>
              </form>
              <div className="flex flex-col gap-2">
                <span className="text-sm text-muted-foreground">{t("playground.examples")}</span>
                <div className="flex flex-wrap gap-1.5">
                  {EXAMPLES.map((example) => (
                    <Button
                      key={example}
                      variant="outline"
                      size="xs"
                      className="rounded-full"
                      onClick={() => void run(example)}
                    >
                      {example}
                    </Button>
                  ))}
                </div>
              </div>
              {error && (
                <Alert variant="destructive">
                  <AlertDescription>{error}</AlertDescription>
                </Alert>
              )}
            </CardContent>
          </Card>
          <RunHistory
            runs={runs}
            current={result}
            onPick={(run) => {
              setPhrase(run.text)
              setResult(run)
            }}
          />
        </div>
        {result ? (
          <ParseResultCard result={result} />
        ) : (
          <EmptyState
            framed
            icon={MessageSquareTextIcon}
            title={t("playground.emptyTitle")}
            description={t("playground.emptyText")}
          />
        )}
      </div>
    </Page>
  )
}
