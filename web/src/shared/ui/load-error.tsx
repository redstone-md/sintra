import { useTranslation } from "react-i18next"
import { CloudOffIcon, RotateCwIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { ApiError } from "@/shared/api/client"
import { EmptyState } from "@/shared/ui/empty-state"

/** Error state for a failed load: what went wrong and a retry button. */
export function LoadError({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useTranslation()
  const detail = error instanceof ApiError && error.status === 0 ? t("auth.unreachable") : String(error)
  return (
    <EmptyState
      framed
      tone="danger"
      icon={CloudOffIcon}
      title={t("common.error")}
      description={<span className="font-mono text-xs break-words">{detail}</span>}
      action={
        <Button variant="outline" onClick={onRetry}>
          <RotateCwIcon />
          {t("common.retry")}
        </Button>
      }
    />
  )
}
