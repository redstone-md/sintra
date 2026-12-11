import { useTranslation } from "react-i18next"
import { ArrowRightIcon, ExternalLinkIcon, KeySquareIcon, ShieldCheckIcon, WaypointsIcon } from "lucide-react"

import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import { entryOf, hrefOf } from "@/app/navigation"
import type { KeySources } from "@/features/settings/domain/draft"
import { KeyStatus } from "@/features/settings/keys/key-field"
import { docsPage } from "@/shared/lib/docs"
import type { Route } from "@/shared/lib/use-route"
import { EmptyState } from "@/shared/ui/empty-state"
import { SettingsCard } from "@/shared/ui/settings-card"

/** Every key and bot token this configuration names, with where its value comes from. */
export function KeysCard({ keySources }: { keySources: KeySources }) {
  const { t } = useTranslation()
  const names = Object.keys(keySources).sort()
  return (
    <SettingsCard icon={KeySquareIcon} title={t("layout.cards.keys.title")} description={t("layout.cards.keys.description")}>
      {names.length === 0 ? (
        <EmptyState icon={KeySquareIcon} title={t("layout.cards.keys.empty")} className="p-4 md:p-4" />
      ) : (
        <ul className="flex flex-col divide-y">
          {names.map((name) => (
            <li key={name} className="flex items-center justify-between gap-3 py-2 first:pt-0 last:pb-0">
              <span className="min-w-0 truncate font-mono text-xs" title={name}>
                {name}
              </span>
              <KeyStatus source={keySources[name] ?? null} />
            </li>
          ))}
        </ul>
      )}
    </SettingsCard>
  )
}

/** Pages that manage what these settings switch on, for the settings that live there. */
export function RelatedPagesCard({ routes }: { routes: Route[] }) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={WaypointsIcon} title={t("layout.cards.related.title")} description={t("layout.cards.related.description")}>
      <ItemGroup className="gap-2">
        {routes.map((route) => {
          const Icon = entryOf(route).icon
          return (
            <Item key={route} variant="outline" size="sm" asChild>
              <a href={hrefOf(route)}>
                <ItemMedia variant="icon">
                  <Icon />
                </ItemMedia>
                <ItemContent className="min-w-0">
                  <ItemTitle>{t(`nav.${route}`)}</ItemTitle>
                  <ItemDescription>{t(`layout.related.${route}`)}</ItemDescription>
                </ItemContent>
                <ItemActions>
                  <ArrowRightIcon className="size-4 text-muted-foreground" aria-hidden />
                </ItemActions>
              </a>
            </Item>
          )
        })}
      </ItemGroup>
    </SettingsCard>
  )
}

/** Who may talk to Sintra is set in acl.toml, not here; this says where. */
export function AccessCard() {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={ShieldCheckIcon} title={t("layout.cards.access.title")}>
      <div className="flex flex-col gap-3 text-sm text-muted-foreground">
        <p>{t("layout.cards.access.text")}</p>
        <a
          className="inline-flex w-fit items-center gap-1 font-medium text-foreground underline underline-offset-4"
          href={docsPage("configuration.md", "acltoml")}
          target="_blank"
          rel="noreferrer"
        >
          {t("layout.cards.access.link")}
          <ExternalLinkIcon className="size-3" aria-hidden />
        </a>
      </div>
    </SettingsCard>
  )
}
