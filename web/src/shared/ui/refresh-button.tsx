import { useTranslation } from "react-i18next"
import { RefreshCwIcon } from "lucide-react"

import { Button } from "@/components/ui/button"

/** Reloads a page's data; spins while the reload runs. */
export function RefreshButton({ onClick, busy = false }: { onClick: () => void; busy?: boolean }) {
  const { t } = useTranslation()
  return (
    <Button variant="outline" size="sm" onClick={onClick} disabled={busy}>
      <RefreshCwIcon className={busy ? "motion-safe:animate-spin" : undefined} />
      {t("shell.refresh")}
    </Button>
  )
}
