import { useTranslation } from "react-i18next"
import { CircleCheckIcon, CircleXIcon, PlugZapIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import type { TestState } from "@/features/settings/providers/use-provider-test"
import { formatDuration } from "@/shared/lib/format"
import { cn } from "@/lib/utils"

type ButtonProps = { running: boolean; disabled?: boolean; onClick: () => void; compact?: boolean }

export function ProviderTestButton({ running, disabled, onClick, compact = false }: ButtonProps) {
  const { t } = useTranslation()
  const label = t("providerTest.run")
  return (
    <Button
      variant={compact ? "ghost" : "outline"}
      size={compact ? "icon-sm" : "sm"}
      aria-label={label}
      title={label}
      disabled={disabled || running}
      onClick={onClick}
    >
      {running ? <Spinner /> : <PlugZapIcon />}
      {!compact && label}
    </Button>
  )
}

/** One line under the provider: latency and reply, or the localized failure. */
export function ProviderTestResult({ test, className }: { test: TestState; className?: string }) {
  const { t, i18n } = useTranslation()
  if (test.state === "idle" || test.state === "running") return null
  const ok = test.state === "done" && test.result.ok
  let text: string
  if (test.state === "failed") {
    text = t("providerTest.requestFailed", { message: test.message })
  } else if (test.result.ok) {
    text = t("providerTest.ok", {
      latency: formatDuration(test.result.latency_ms, i18n.language),
      reply: (test.result.reply ?? "").trim().slice(0, 80),
    })
  } else {
    const error = test.result.error
    text = error ? `${t(`providerTest.kind.${error.kind}`)}: ${error.message}` : t("providerTest.unknown")
  }
  const Icon = ok ? CircleCheckIcon : CircleXIcon
  return (
    <p
      role="status"
      className={cn("flex items-start gap-1.5 text-xs break-words", ok ? "text-primary" : "text-destructive", className)}
    >
      <Icon className="mt-px size-3.5 shrink-0" />
      <span className="min-w-0">{text}</span>
    </p>
  )
}
