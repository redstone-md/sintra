import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Spinner } from "@/components/ui/spinner"
import type { ChannelState } from "@/shared/api/schema"

const VARIANTS = {
  disabled: "outline",
  missing_token: "secondary",
  starting: "secondary",
  connected: "default",
  error: "destructive",
} as const satisfies Record<ChannelState, string>

/** The supervisor's state of one channel. */
export function ChannelStateBadge({ state }: { state: ChannelState | null }) {
  const { t } = useTranslation()
  if (!state) return <Badge variant="outline">{t("channels.state.unknown")}</Badge>
  return (
    <Badge variant={VARIANTS[state]} data-state={state}>
      {/* The badge text already names the state, in the UI language. */}
      {state === "starting" && <Spinner aria-hidden role={undefined} aria-label={undefined} />}
      {t(`channels.state.${state}`)}
    </Badge>
  )
}
