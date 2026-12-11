import { useTranslation } from "react-i18next"
import { CpuIcon, MessagesSquareIcon, TimerIcon, WrenchIcon } from "lucide-react"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import type { ChatEntry } from "@/features/chat/use-chat"

/** What this conversation has cost so far: turns, tool calls, tokens and who answered last. */
export function SessionRail({ entries }: { entries: ChatEntry[] }) {
  const { t, i18n } = useTranslation()
  const replies = entries.flatMap((entry) => (entry.role === "assistant" ? [entry.reply] : []))
  const last = replies.at(-1)
  const tokens = replies.reduce((sum, r) => sum + (r.usage ? r.usage.input_tokens + r.usage.output_tokens : 0), 0)
  const tools = replies.reduce((sum, r) => sum + r.steps.length, 0)
  const average = replies.length ? replies.reduce((sum, r) => sum + r.elapsed_ms, 0) / replies.length / 1000 : null
  const number = (value: number) => value.toLocaleString(i18n.language)
  const rows = [
    { icon: MessagesSquareIcon, label: t("dash.chat.turns"), value: number(replies.length) },
    { icon: WrenchIcon, label: t("dash.chat.tools"), value: number(tools) },
    { icon: CpuIcon, label: t("dash.chat.tokens"), value: number(tokens) },
    {
      icon: TimerIcon,
      label: t("dash.chat.average"),
      value: average === null ? "—" : t("dash.soundpad.seconds", { value: average.toLocaleString(i18n.language, { maximumFractionDigits: 1 }) }),
    },
  ]
  return (
    <Card className="gap-4">
      <CardHeader>
        <CardTitle>{t("dash.chat.session")}</CardTitle>
        <CardDescription className="font-mono text-xs break-all">
          {last ? `${last.provider} · ${last.model}` : t("dash.chat.noReply")}
        </CardDescription>
      </CardHeader>
      <CardContent>
        <dl className="flex flex-col divide-y">
          {rows.map(({ icon: Icon, label, value }) => (
            <div key={label} className="flex items-center gap-3 py-2 text-sm first:pt-0 last:pb-0">
              <Icon className="size-4 text-muted-foreground" aria-hidden />
              <dt className="flex-1 text-muted-foreground">{label}</dt>
              <dd className="font-mono tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      </CardContent>
    </Card>
  )
}
