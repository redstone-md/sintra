import { useTranslation } from "react-i18next"
import { CircleCheckIcon, CircleXIcon } from "lucide-react"

import type { Probe } from "@/shared/api/extensions-schema"
import { cn } from "@/lib/utils"

/** One line: how long the test connection took and how many tools it found. */
export function ProbeResult({ probe }: { probe: Probe | string | null }) {
  const { t } = useTranslation()
  if (probe === null) return null
  const ok = typeof probe !== "string" && probe.ok
  const text =
    typeof probe === "string"
      ? t("mcp.probeFailed", { error: probe })
      : probe.ok
        ? t("mcp.probeOk", { ms: probe.elapsed_ms, count: probe.tools.length })
        : t("mcp.probeFailed", { error: probe.error ?? "" })
  const Icon = ok ? CircleCheckIcon : CircleXIcon
  return (
    <p role="status" className={cn("flex items-start gap-1.5 text-xs break-words", ok ? "text-primary" : "text-destructive")}>
      <Icon className="mt-px size-3.5 shrink-0" />
      <span className="min-w-0">{text}</span>
    </p>
  )
}
