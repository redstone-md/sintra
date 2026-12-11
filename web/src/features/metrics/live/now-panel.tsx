import { useEffect, useState } from "react"
import { useTranslation } from "react-i18next"
import { MicIcon, MusicIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Swatch } from "@/features/metrics/live/swatch"
import { stageTheme } from "@/features/metrics/lib/swatch"
import type { FeedState } from "@/features/metrics/lib/feed"
import { ms } from "@/features/metrics/lib/format"
import { latest } from "@/features/metrics/lib/rows"
import { select } from "@/features/metrics/lib/series-store"
import { StatusDot } from "@/shared/ui/status-dot"

const GAUGES = [
  { name: "host.turns_waiting", label: "metrics.now.waiting" },
  { name: "host.turns_running", label: "metrics.now.running" },
  { name: "llm.in_flight", label: "metrics.now.inFlight" },
] as const

/** Re-renders every second so "for 2.3 s" keeps counting between events. */
function useNow(active: boolean): number {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    if (!active) return
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [active])
  return now
}

/** What runs this second: queue gauges, turns with their current stage, and voice rooms. */
export function NowPanel({ feed }: { feed: FeedState }) {
  const { t, i18n } = useTranslation()
  const { turns, rooms } = feed.live
  const now = useNow(turns.length > 0)
  return (
    <Card className="min-w-0 gap-4">
      <CardHeader>
        <CardTitle>{t("metrics.now.title")}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        <dl className="grid grid-cols-3 gap-2">
          {GAUGES.map(({ name, label }) => {
            const value = select(feed.series, name).reduce((sum, s) => sum + (latest(s) ?? 0), 0)
            return (
              <div key={name} className="flex flex-col gap-1 rounded-lg border px-3 py-2">
                <dt className="text-xs text-muted-foreground">{t(label)}</dt>
                <dd className="font-mono text-xl font-semibold tabular-nums">{Math.round(value)}</dd>
              </div>
            )
          })}
        </dl>
        <section className="flex flex-col gap-2">
          <h3 className="text-sm font-medium">{t("metrics.now.turns")}</h3>
          {turns.length === 0 ? (
            <p className="text-sm text-muted-foreground">{t("metrics.now.noTurns")}</p>
          ) : (
            <ul className="flex flex-col gap-1.5">
              {turns.map((turn) => (
                <li key={turn.turn} className="flex min-w-0 items-center gap-2 text-sm">
                  <StatusDot tone="live" />
                  <span className="font-mono text-xs text-muted-foreground">#{turn.turn}</span>
                  <Badge variant="outline">{turn.channel}</Badge>
                  <span className="flex min-w-0 items-center gap-1.5">
                    <Swatch theme={stageTheme(turn.stage)} />
                    <span className="truncate">
                      {t(`metrics.stage.${turn.stage}`)}
                      {turn.label ? ` · ${turn.label}` : ""}
                    </span>
                  </span>
                  <span className="ml-auto font-mono text-xs tabular-nums text-muted-foreground">
                    {ms(Math.max(0, now - turn.since_ms), i18n.language)}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>
        <section className="flex flex-col gap-2">
          <h3 className="text-sm font-medium">{t("metrics.now.rooms")}</h3>
          {rooms.length === 0 ? (
            <p className="text-sm text-muted-foreground">{t("metrics.now.noRooms")}</p>
          ) : (
            <ul className="flex flex-col gap-1.5">
              {rooms.map((room) => (
                <li key={room.room} className="flex min-w-0 items-center gap-2 text-sm">
                  <MicIcon
                    aria-hidden
                    className={room.speaking.length > 0 ? "size-4 text-success" : "size-4 text-muted-foreground"}
                  />
                  <span className="truncate">
                    {room.speaking.length > 0
                      ? t("metrics.now.speaking", { names: room.speaking.join(", ") })
                      : t("metrics.now.quiet")}
                  </span>
                  {room.music && (
                    <Badge variant="secondary" className="ml-auto">
                      <MusicIcon aria-hidden />
                      {t("metrics.now.music")}
                    </Badge>
                  )}
                </li>
              ))}
            </ul>
          )}
        </section>
      </CardContent>
    </Card>
  )
}
