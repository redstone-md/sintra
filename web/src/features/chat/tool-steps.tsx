import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Tool, type ToolPart } from "@/components/ui/tool"
import type { ChatStep, StepStatus } from "@/shared/api/agent-schema"

const BADGE_VARIANT: Record<StepStatus, "default" | "secondary" | "destructive" | "outline"> = {
  ok: "secondary",
  error: "destructive",
  denied: "destructive",
  needs_confirmation: "outline",
}

function toPart(step: ChatStep): ToolPart {
  const args = step.arguments
  return {
    type: step.tool,
    state: step.status === "ok" ? "output-available" : "output-error",
    input: args && typeof args === "object" && !Array.isArray(args) ? (args as Record<string, unknown>) : { value: args },
    output: step.status === "ok" ? step.output : undefined,
    errorText: step.status === "ok" ? undefined : step.output,
  }
}

/** Tool calls the agent made before replying, collapsed by default. */
export function ToolSteps({ steps }: { steps: ChatStep[] }) {
  const { t } = useTranslation()
  if (steps.length === 0) return null
  const labels = { input: t("chat.arguments"), output: t("chat.output"), error: t("chat.problem") }
  return (
    <div className="flex flex-col">
      {steps.map((step, index) => (
        <Tool
          key={index}
          toolPart={toPart(step)}
          labels={labels}
          badge={<Badge variant={BADGE_VARIANT[step.status]}>{t(`chat.status.${step.status}`)}</Badge>}
          className="mt-2"
        />
      ))}
    </div>
  )
}
