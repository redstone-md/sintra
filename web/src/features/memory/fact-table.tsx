import { useState } from "react"
import { useTranslation } from "react-i18next"
import { NotebookPenIcon, PinIcon, PinOffIcon, PlusIcon, XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { useClient } from "@/features/auth/session-context"
import { ApiError } from "@/shared/api/client"
import { notifySuccess } from "@/shared/lib/notify"
import { ConfirmAction } from "@/shared/ui/confirm-action"
import { EmptyState } from "@/shared/ui/empty-state"
import type { Fact } from "@/shared/api/memory-schema"

/** A person's facts with pin and forget buttons and a row to add one. */
export function FactTable({ id, facts, onChanged }: { id: string; facts: Fact[]; onChanged: () => void }) {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const [busy, setBusy] = useState<number | "add" | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [text, setText] = useState("")
  const [key, setKey] = useState("")

  const run = (target: number | "add", action: () => Promise<unknown>, done?: string) => {
    setBusy(target)
    setError(null)
    action().then(
      () => {
        setBusy(null)
        if (target === "add") {
          setText("")
          setKey("")
        }
        if (done) notifySuccess(done)
        onChanged()
      },
      (e: unknown) => {
        setBusy(null)
        setError(e instanceof ApiError ? e.message : String(e))
      },
    )
  }
  const date = (millis: number) => new Date(millis).toLocaleDateString(i18n.language)

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("memory.factsTitle", { count: facts.length })}</CardTitle>
        <CardDescription>{t("memory.factsDescription")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <form
          className="flex flex-col gap-2 sm:flex-row"
          onSubmit={(e) => {
            e.preventDefault()
            if (text.trim()) run("add", () => client.addFact(id, text.trim(), key.trim() || null), t("toast.factAdded"))
          }}
        >
          <Input
            aria-label={t("memory.newFact")}
            placeholder={t("memory.newFact")}
            value={text}
            maxLength={300}
            onChange={(e) => setText(e.target.value)}
          />
          <Input
            aria-label={t("memory.newKey")}
            placeholder={t("memory.newKey")}
            className="font-mono sm:w-40"
            value={key}
            maxLength={40}
            onChange={(e) => setKey(e.target.value)}
          />
          <Button type="submit" disabled={busy !== null || !text.trim()}>
            {busy === "add" ? <Spinner /> : <PlusIcon />}
            {t("memory.add")}
          </Button>
        </form>
        {error && <p className="text-sm text-destructive">{error}</p>}
        {facts.length === 0 ? (
          <EmptyState icon={NotebookPenIcon} title={t("memory.noFacts")} className="p-4 md:p-6" />
        ) : (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead className="w-8">#</TableHead>
                <TableHead>{t("memory.colFact")}</TableHead>
                <TableHead className="hidden md:table-cell">{t("memory.colUpdated")}</TableHead>
                <TableHead className="w-20" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {facts.map((fact, index) => (
                <TableRow key={fact.id}>
                  <TableCell className="text-muted-foreground tabular-nums">{index + 1}</TableCell>
                  <TableCell className="max-w-64 whitespace-normal sm:max-w-96">
                    <div className="flex flex-wrap items-center gap-1">
                      {fact.key && (
                        <Badge variant="outline" className="font-mono">
                          {fact.key}
                        </Badge>
                      )}
                      {fact.source === "inferred" && <Badge variant="secondary">{t("memory.inferred")}</Badge>}
                      <span>{fact.text}</span>
                    </div>
                  </TableCell>
                  <TableCell className="hidden text-sm text-muted-foreground md:table-cell">
                    {date(fact.updated_at)}
                  </TableCell>
                  <TableCell className="text-right whitespace-nowrap">
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      disabled={busy !== null}
                      aria-pressed={fact.pinned}
                      title={fact.pinned ? t("memory.unpin") : t("memory.pin")}
                      aria-label={fact.pinned ? t("memory.unpin") : t("memory.pin")}
                      onClick={() => run(fact.id, () => client.pinFact(id, fact.id, !fact.pinned))}
                    >
                      {fact.pinned ? <PinOffIcon /> : <PinIcon />}
                    </Button>
                    <ConfirmAction
                      destructive
                      title={t("memory.forgetTitle")}
                      description={fact.text}
                      confirmLabel={t("memory.forget")}
                      onConfirm={() => run(fact.id, () => client.forgetFact(id, fact.id), t("toast.factForgotten"))}
                    >
                      <Button
                        variant="ghost"
                        size="icon-sm"
                        disabled={busy !== null}
                        title={t("memory.forget")}
                        aria-label={t("memory.forgetLabel", { number: index + 1 })}
                      >
                        {busy === fact.id ? <Spinner /> : <XIcon />}
                      </Button>
                    </ConfirmAction>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </CardContent>
    </Card>
  )
}
