import type { TFunction } from "i18next"

import type { Schedule } from "@/shared/api/schedule-schema"
import type { ConfigView, Status } from "@/shared/api/schema"
import type { Voices } from "@/shared/api/voices-schema"
import type { Stat } from "@/shared/ui/stat-strip"

type Inputs = { status: Status; config: ConfigView; schedule: Schedule | null; voices: Voices | null }

/** The five numbers the owner checks first: who is connected, what can answer, what is due. */
export function overviewStats({ status, config, schedule, voices }: Inputs, t: TFunction): Stat[] {
  const enabled = status.channels.filter((c) => c.enabled)
  const connected = enabled.filter((c) => c.state === "connected").length
  const mcpUp = status.mcp.filter((s) => s.state === "connected").length
  const providers = config.llm.providers
  const ready = providers.filter((p) => p.key_source !== null || !p.api_key_env).length
  const active = schedule?.jobs.filter((job) => job.state === "active").length
  const voicesInstalled = voices?.voices.filter((v) => v.installed).length
  return [
    {
      label: t("overviewCards.channels"),
      value: `${connected}/${enabled.length}`,
      tone: enabled.length === 0 ? "muted" : connected === enabled.length ? "live" : "warning",
      hint: enabled.length ? t("overviewCards.channelsConnected", { connected, total: enabled.length }) : t("overviewCards.channelsNone"),
    },
    {
      label: t("overview.providers"),
      value: `${ready}/${providers.length}`,
      tone: ready === 0 ? "danger" : ready === providers.length ? "success" : "warning",
      hint: t("overview.providersReady", { ready, total: providers.length }),
    },
    {
      label: t("overviewCards.mcp"),
      value: `${mcpUp}/${status.mcp.length}`,
      tone: status.mcp.length === 0 ? "muted" : mcpUp === status.mcp.length ? "live" : "warning",
      hint: t("overviewCards.mcpTools", { count: status.mcp.reduce((sum, s) => sum + s.tools, 0) }),
    },
    { label: t("dash.overview.jobs"), value: active ?? "—", hint: t("dash.overview.jobsHint") },
    { label: t("overviewCards.speech"), value: voicesInstalled ?? "—", hint: t("overviewCards.voicesInstalled", { count: voicesInstalled ?? 0 }) },
  ]
}
