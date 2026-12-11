import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import type { TurnTrace } from "@/features/metrics/api/metrics-schema"
import { SWATCH_BG, stageTheme, swatchStyle } from "@/features/metrics/lib/swatch"
import type { FeedState } from "@/features/metrics/lib/feed"
import { ms } from "@/features/metrics/lib/format"

/** Turns shown; the gateway keeps more, but the page should stay short. */
const SHOWN = 6

function TurnRow({ trace }: { trace: TurnTrace }) {
  const { t, i18n } = useTranslation()
  const total = Math.max(trace.total_ms, 1)
  const firstAudio = trace.spans.find((s) => s.stage === "playback")?.start_ms
  const spans = trace.spans.filter((s) => s.stage !== "turn")
  return (
    <li className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2 text-sm">
        <span className="font-mono text-xs text-muted-foreground">#{trace.turn}</span>
        <Badge variant="outline">{trace.channel}</Badge>
        <Badge variant="secondary">{t(trace.voice ? "metrics.turns.voice" : "metrics.turns.text")}</Badge>
        {firstAudio != null && (
          <span className="text-xs text-muted-foreground">{t("metrics.turns.firstAudio", { ms: ms(firstAudio, i18n.language) })}</span>
        )}
        <span className="ml-auto font-mono text-xs font-medium tabular-nums">{ms(trace.total_ms, i18n.language)}</span>
      </div>
      <ul className="flex flex-col gap-1">
        {spans.map((span, index) => {
          const name = `${t(`metrics.stage.${span.stage}`)}${span.label ? ` · ${span.label}` : ""}`
          return (
            <li
              key={`${span.stage}-${span.start_ms}-${index}`}
              className="grid grid-cols-[minmax(0,8rem)_1fr_3.5rem] items-center gap-2 text-xs sm:grid-cols-[minmax(0,12rem)_1fr_4rem]"
            >
              <span className="truncate text-muted-foreground" title={name}>
                {name}
              </span>
              <span className="relative h-2.5 rounded-sm bg-muted">
                <span
                  style={{
                    ...swatchStyle(stageTheme(span.stage)),
                    left: `${(span.start_ms / total) * 100}%`,
                    width: `max(2px, ${(span.ms / total) * 100}%)`,
                  }}
                  className={`absolute inset-y-0 rounded-sm ${SWATCH_BG}`}
                />
                {span.mark_ms != null && (
                  // The first token of an LLM call.
                  <span
                    aria-hidden
                    style={{ left: `${((span.start_ms + span.mark_ms) / total) * 100}%` }}
                    className="absolute -inset-y-0.5 w-0.5 rounded-full bg-foreground"
                  />
                )}
              </span>
              <span className="text-right font-mono tabular-nums">{ms(span.ms, i18n.language)}</span>
            </li>
          )
        })}
      </ul>
    </li>
  )
}

/** The last turns as waterfalls: every stage on the turn's own time axis. */
export function Waterfall({ feed }: { feed: FeedState }) {
  const { t } = useTranslation()
  const turns = feed.live.recent.slice(-SHOWN).reverse()
  return (
    <Card className="min-w-0 gap-4">
      <CardHeader>
        <CardTitle>{t("metrics.sections.turns")}</CardTitle>
        <CardDescription>{t("metrics.turns.hint")}</CardDescription>
      </CardHeader>
      <CardContent>
        {turns.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("metrics.turns.none")}</p>
        ) : (
          <ol className="flex flex-col gap-5">
            {turns.map((trace) => (
              <TurnRow key={trace.turn} trace={trace} />
            ))}
          </ol>
        )}
      </CardContent>
    </Card>
  )
}
