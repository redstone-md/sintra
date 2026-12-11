import { useTranslation } from "react-i18next"
import { BotIcon, HistoryIcon, ZapIcon } from "lucide-react"
import { AnimatePresence, motion } from "motion/react"
import { cn } from "cn"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import type { ParseResult } from "@/shared/api/schema"
import { EmptyState } from "@/shared/ui/empty-state"

type RunHistoryProps = { runs: ParseResult[]; current: ParseResult | null; onPick: (run: ParseResult) => void }

/** The phrases tried in this visit, newest first; a click shows that result again. */
export function RunHistory({ runs, current, onPick }: RunHistoryProps) {
  const { t } = useTranslation()
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <HistoryIcon className="size-4 text-muted-foreground" aria-hidden />
          {t("dash.playground.history")}
        </CardTitle>
        <CardDescription>{t("dash.playground.historyHint")}</CardDescription>
      </CardHeader>
      <CardContent>
        {runs.length === 0 ? (
          <EmptyState icon={HistoryIcon} title={t("dash.playground.historyEmpty")} className="p-2 md:p-2" />
        ) : (
          <ul className="flex flex-col gap-1">
            <AnimatePresence initial={false}>
              {runs.map((run) => {
                const Icon = run.fast_intent ? ZapIcon : BotIcon
                return (
                  <motion.li key={run.text} layout initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }}>
                    <button
                      type="button"
                      onClick={() => onPick(run)}
                      className={cn(
                        "flex w-full items-center gap-3 rounded-md px-2 py-1.5 text-left text-sm outline-none hover:bg-accent/60 focus-visible:ring-2 focus-visible:ring-ring",
                        run === current && "bg-accent",
                      )}
                    >
                      <Icon className={cn("size-4 shrink-0", run.fast_intent ? "text-primary" : "text-muted-foreground")} aria-hidden />
                      <span className="min-w-0 flex-1 truncate font-mono text-xs">{run.text}</span>
                      <span className="shrink-0 text-xs text-muted-foreground">
                        {run.fast_intent ? t("dash.playground.fast") : t("dash.playground.agent")}
                      </span>
                    </button>
                  </motion.li>
                )
              })}
            </AnimatePresence>
          </ul>
        )}
      </CardContent>
    </Card>
  )
}
