import { useState, type FormEvent } from "react"
import { useTranslation } from "react-i18next"
import { CornerDownLeftIcon, MessageSquareTextIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { ParseResultCard } from "@/features/playground/parse-result-card"
import type { ParseResult } from "@/shared/api/schema"

const EXAMPLES = [
  "Синтра, включи джаз",
  "Синтра, поставь рок на радио",
  "чуть тише",
  "громкость сорок",
  "Hey Sintra, play some lofi",
  "what's playing",
  "Синтра, какая завтра погода?",
]

export function PlaygroundPage() {
  const { t } = useTranslation()
  const client = useClient()
  const [phrase, setPhrase] = useState("")
  const [result, setResult] = useState<ParseResult | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)

  const run = async (text: string) => {
    setPhrase(text)
    setPending(true)
    setError(null)
    try {
      setResult(await client.parse(text))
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
    <div className="grid gap-4 px-4 lg:px-6 @5xl/main:grid-cols-2">
      <Card>
        <CardHeader>
          <CardTitle>{t("playground.title")}</CardTitle>
          <CardDescription>{t("playground.description")}</CardDescription>
        </CardHeader>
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
                <Badge key={example} variant="outline" asChild>
                  <button type="button" className="cursor-pointer" onClick={() => void run(example)}>
                    {example}
                  </button>
                </Badge>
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
      {result ? (
        <ParseResultCard result={result} />
      ) : (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <MessageSquareTextIcon />
            </EmptyMedia>
            <EmptyTitle>{t("playground.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("playground.emptyText")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}
    </div>
  )
}
