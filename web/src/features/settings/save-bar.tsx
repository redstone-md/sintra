import { useTranslation } from "react-i18next"
import { CircleAlertIcon, CircleCheckIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"

type SaveBarProps = {
  dirty: boolean
  saving: boolean
  error: string | null
  saved: boolean
  onSave: () => void
  onReset: () => void
}

/** Sticks to the bottom while there is something to save or report. */
export function SaveBar({ dirty, saving, error, saved, onSave, onReset }: SaveBarProps) {
  const { t } = useTranslation()
  if (!dirty && !error && !saved) return null
  return (
    <div className="sticky bottom-4 z-10 mt-auto flex flex-col gap-2">
      {error && (
        <Alert variant="destructive" className="bg-card">
          <CircleAlertIcon />
          <AlertTitle>{t("settings.saveFailed")}</AlertTitle>
          <AlertDescription className="font-mono text-xs break-all">{error}</AlertDescription>
        </Alert>
      )}
      <div
        role="status"
        className="flex flex-wrap items-center gap-3 rounded-xl border bg-card/95 p-3 shadow-lg backdrop-blur"
      >
        {dirty ? (
          <span className="text-sm text-muted-foreground">{t("settings.unsaved")}</span>
        ) : (
          <span className="flex items-center gap-2 text-sm">
            <CircleCheckIcon className="size-4 text-primary" />
            {t("settings.saved")}
          </span>
        )}
        {dirty && (
          <div className="ml-auto flex gap-2">
            <Button variant="ghost" onClick={onReset} disabled={saving}>
              {t("settings.reset")}
            </Button>
            <Button onClick={onSave} disabled={saving}>
              {saving && <Spinner />}
              {t("settings.save")}
            </Button>
          </div>
        )}
      </div>
    </div>
  )
}
