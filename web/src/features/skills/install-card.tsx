import { useState } from "react"
import { useTranslation } from "react-i18next"
import { DownloadIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Field, FieldError } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import type { Install } from "@/shared/api/extensions-schema"
import { notifySuccess } from "@/shared/lib/notify"

/** Install from GitHub in two steps: a preview, then a confirmed install of exactly those files. */
export function InstallCard({ onInstalled }: { onInstalled: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [source, setSource] = useState("")
  const [preview, setPreview] = useState<Install["preview"] | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [done, setDone] = useState<string | null>(null)

  const run = async (confirm: boolean) => {
    setBusy(true)
    setError(null)
    setDone(null)
    try {
      const result = await client.installSkill(source.trim(), confirm ? preview?.sha256 : undefined)
      if (result.installed) {
        setPreview(null)
        setSource("")
        setDone(result.preview.name)
        notifySuccess(t("toast.skillInstalled", { name: result.preview.name }))
        onInstalled()
      } else {
        setPreview(result.preview)
      }
    } catch (e) {
      setPreview(null)
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("skills.install.title")}</CardTitle>
        <CardDescription>{t("skills.install.hint")}</CardDescription>
      </CardHeader>
      <CardContent>
        <form
          className="flex flex-col gap-2 sm:flex-row"
          onSubmit={(e) => {
            e.preventDefault()
            if (source.trim()) void run(false)
          }}
        >
          <Field className="flex-1" data-invalid={error ? true : undefined}>
            <Input
              aria-label={t("skills.install.title")}
              className="font-mono text-xs"
              placeholder={t("skills.install.placeholder")}
              value={source}
              onChange={(e) => setSource(e.target.value)}
            />
            {error && <FieldError>{error}</FieldError>}
            {done && <p className="text-xs text-primary">{t("skills.install.installed", { name: done })}</p>}
          </Field>
          <Button type="submit" variant="outline" disabled={!source.trim() || busy}>
            {busy && !preview ? <Spinner /> : <DownloadIcon />}
            {t("skills.install.preview")}
          </Button>
        </form>
      </CardContent>
      <Dialog open={preview !== null} onOpenChange={(open) => !open && setPreview(null)}>
        <DialogContent>
          {preview && (
            <>
              <DialogHeader>
                <DialogTitle>{t("skills.install.confirmTitle", { name: preview.name })}</DialogTitle>
                <DialogDescription>{t("skills.install.confirmText")}</DialogDescription>
              </DialogHeader>
              <div className="flex flex-col gap-1 text-sm">
                <p>{preview.description}</p>
                <p className="font-mono text-xs break-all">{preview.source}</p>
                <p className="text-muted-foreground">
                  {t("skills.install.files", { count: preview.files, bytes: preview.bytes })}
                </p>
                <p className="font-mono text-xs break-all text-muted-foreground">SHA-256 {preview.sha256}</p>
                {preview.replaces && <p className="text-destructive">{t("skills.install.replaces")}</p>}
              </div>
              <DialogFooter>
                <Button variant="ghost" onClick={() => setPreview(null)}>
                  {t("skills.install.cancel")}
                </Button>
                <Button disabled={busy} onClick={() => void run(true)}>
                  {busy && <Spinner />}
                  {t("skills.install.confirm")}
                </Button>
              </DialogFooter>
            </>
          )}
        </DialogContent>
      </Dialog>
    </Card>
  )
}
