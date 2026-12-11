import { useTranslation } from "react-i18next"
import { ArrowRightIcon, EyeIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Item, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item"
import type { Watches } from "@/shared/api/watch-schema"
import { hostOf } from "@/shared/lib/format"
import { EmptyState } from "@/shared/ui/empty-state"
import { SettingsCard } from "@/shared/ui/settings-card"

const SHOWN = 4

/** Active page watches; the schedule page has the rest. */
export function WatchesCard({ watches }: { watches: Watches | null }) {
  const { t } = useTranslation()
  if (!watches) return null
  const active = watches.watches.filter((w) => w.state === "active").slice(0, SHOWN)
  return (
    <SettingsCard
      icon={EyeIcon}
      title={t("schedule.watches.title")}
      description={watches.enabled ? t("layout.overview.watchesHint") : t("schedule.watches.disabled")}
      action={
        <Button variant="ghost" size="sm" asChild>
          <a href="#/schedule">
            {t("overviewCards.viewAll")}
            <ArrowRightIcon />
          </a>
        </Button>
      }
    >
      {active.length === 0 ? (
        <EmptyState icon={EyeIcon} title={t("schedule.watches.empty")} className="p-4 md:p-6" />
      ) : (
        <ItemGroup className="gap-0 divide-y">
          {active.map((watch) => (
            <Item key={watch.id} size="sm" className="rounded-none px-0">
              <ItemContent className="min-w-0">
                <ItemTitle className="truncate">{watch.label}</ItemTitle>
                <ItemDescription className="truncate font-mono text-xs">{hostOf(watch.url)}</ItemDescription>
              </ItemContent>
              <span className="shrink-0 text-right text-sm text-muted-foreground tabular-nums">
                {t("schedule.watches.every", { seconds: watch.every_seconds })}
                <br />
                {t("schedule.watches.changes", { count: watch.changes })}
              </span>
            </Item>
          ))}
        </ItemGroup>
      )}
    </SettingsCard>
  )
}
