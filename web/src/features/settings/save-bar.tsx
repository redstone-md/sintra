import { useEffect } from "react"
import { useTranslation } from "react-i18next"
import { CircleAlertIcon } from "lucide-react"
import { AnimatePresence, motion } from "motion/react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { notifySuccess } from "@/shared/lib/notify"
import { StatusDot } from "@/shared/ui/status-dot"

type SaveBarProps = {
  dirty: boolean
  saving: boolean
  error: string | null
  saved: boolean
  onSave: () => void
  onReset: () => void
}

/** Sticks to the bottom of the viewport while the draft differs from the saved file. */
export function SaveBar({ dirty, saving, error, saved, onSave, onReset }: SaveBarProps) {
  const { t } = useTranslation()

  useEffect(() => {
    if (saved) notifySuccess(t("toast.saved"))
  }, [saved, t])

  return (
    <AnimatePresence>
      {(dirty || error) && (
        <motion.div
          className="sticky bottom-4 z-10 mt-2 flex flex-col gap-2"
          initial={{ opacity: 0, y: 16 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 16 }}
        >
          {error && (
            <Alert variant="destructive" className="bg-card">
              <CircleAlertIcon />
              <AlertTitle>{t("settings.saveFailed")}</AlertTitle>
              <AlertDescription className="font-mono text-xs break-all">{error}</AlertDescription>
            </Alert>
          )}
          {dirty && (
            <div
              role="status"
              className="flex flex-wrap items-center gap-3 rounded-xl border bg-popover/95 py-2 pr-2 pl-4 shadow-lg backdrop-blur supports-[backdrop-filter]:bg-popover/80"
            >
              <span className="flex items-center gap-2 text-sm font-medium">
                <StatusDot tone="warning" />
                {t("settings.unsaved")}
              </span>
              <div className="ml-auto flex gap-2">
                <Button variant="ghost" size="sm" onClick={onReset} disabled={saving}>
                  {t("settings.reset")}
                </Button>
                <Button size="sm" onClick={onSave} disabled={saving}>
                  {saving && <Spinner />}
                  {t("settings.save")}
                </Button>
              </div>
            </div>
          )}
        </motion.div>
      )}
    </AnimatePresence>
  )
}
