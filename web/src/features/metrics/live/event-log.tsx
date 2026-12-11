import { useTranslation } from "react-i18next"
import type { TFunction } from "i18next"
import { cn } from "cn"

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import type { Activity } from "@/features/metrics/api/metrics-schema"
import type { FeedState } from "@/features/metrics/lib/feed"
import { ms } from "@/features/metrics/lib/format"


/** One line per event; stage starts are left out because the "now" panel shows them. */
function describe(event: Activity, t: TFunction, locale: string): string | null {
  switch (event.type) {
    case "stage":
      return event.phase === "end" && event.ms != null
        ? t("metrics.event.stageEnd", { turn: event.turn, stage: t(`metrics.stage.${event.stage}`), ms: ms(event.ms, locale) })
        : null
    case "turn":
      return t("metrics.event.turn", { turn: event.trace.turn, ms: ms(event.trace.total_ms, locale) })
    case "room":
      return t(event.open ? "metrics.event.roomOpen" : "metrics.event.roomClose")
    case "speaking":
      return t(event.speaking ? "metrics.event.speaking" : "metrics.event.silent", { speaker: event.speaker })
    case "music":
      return t(event.playing ? "metrics.event.musicOn" : "metrics.event.musicOff")
    case "fallback":
      return t("metrics.event.fallback", { provider: event.provider, model: event.model, kind: event.kind })
    case "job":
      return t("metrics.event.job", { kind: event.kind })
    case "error":
      return t("metrics.event.error", { component: event.component, kind: event.kind })
  }
}

const isProblem = (event: Activity) => event.type === "fallback" || event.type === "error"

/** Typed live events, newest first. They carry names and durations only, never what was said. */
export function EventLog({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const lines = feed.events
    .map(({ at, event }, index) => ({ key: `${at}-${index}`, at, event, text: describe(event, t, i18n.language) }))
    .filter((line) => line.text !== null)
  const time = new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit", second: "2-digit" })
  return (
    <Card className="min-w-0 gap-4">
      <CardHeader>
        <CardTitle>{t("metrics.now.events")}</CardTitle>
      </CardHeader>
      <CardContent>
        {lines.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("metrics.now.noEvents")}</p>
        ) : (
          // A fixed height keeps the page still while events stream in.
          <ol aria-live="polite" className="flex h-72 flex-col gap-1 overflow-y-auto pr-1 text-sm">
            {lines.map((line) => (
              <li key={line.key} className="flex min-w-0 gap-3">
                <time className="shrink-0 font-mono text-xs leading-5 tabular-nums text-muted-foreground">
                  {time.format(line.at)}
                </time>
                <span className={cn("min-w-0 break-words", isProblem(line.event) && "font-medium text-destructive")}>
                  {line.text}
                </span>
              </li>
            ))}
          </ol>
        )}
      </CardContent>
    </Card>
  )
}
