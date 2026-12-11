import { useTranslation } from "react-i18next"
import { ArrowDownIcon, ArrowUpIcon, KeyRoundIcon, SearchIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@/components/ui/item"
import { Switch } from "@/components/ui/switch"
import {
  KEYED_PROVIDERS,
  SEARCH_PROVIDERS,
  move,
  type Draft,
  type KeySources,
} from "@/features/settings/domain/draft"
import { KeyField } from "@/features/settings/keys/key-field"
import { SettingsCard } from "@/shared/ui/settings-card"

type Web = Draft["tools"]["web"]
type Provider = (typeof SEARCH_PROVIDERS)[number]

type WebProps = { web: Web; onChange: (web: Web) => void }
type SearchKeysCardProps = WebProps & {
  keySources: KeySources
  onKeyChange: (env: string, stored: boolean) => void
}

/** Enabled providers in their order, then the switched-off ones. */
function rows(web: Web): Provider[] {
  const on = web.search_providers.filter((p): p is Provider => (SEARCH_PROVIDERS as readonly string[]).includes(p))
  return [...on, ...SEARCH_PROVIDERS.filter((p) => !on.includes(p))]
}

/** Search providers in the order they are tried, and the SearXNG instance. */
export function SearchProvidersCard({ web, onChange }: WebProps) {
  const { t } = useTranslation()
  const order = web.search_providers
  const setOrder = (search_providers: string[]) => onChange({ ...web, search_providers })
  return (
    <SettingsCard icon={SearchIcon} title={t("settings.tools.web.title")} description={t("settings.tools.web.description")}>
      <FieldGroup>
        <FieldSet>
          <FieldLegend variant="label">{t("settings.tools.web.order")}</FieldLegend>
          <FieldDescription>{t("settings.tools.web.orderHint")}</FieldDescription>
          <div className="flex flex-col gap-2">
            {rows(web).map((provider) => {
              const index = order.indexOf(provider)
              const enabled = index >= 0
              return (
                <Item key={provider} variant="outline" size="sm">
                  <ItemMedia variant="icon" className="font-mono text-sm tabular-nums">
                    {enabled ? index + 1 : "–"}
                  </ItemMedia>
                  <ItemContent className="min-w-0">
                    <ItemTitle>{t(`settings.tools.web.providers.${provider}`)}</ItemTitle>
                    <ItemDescription>{t(`settings.tools.web.providerHints.${provider}`)}</ItemDescription>
                  </ItemContent>
                  <ItemActions>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      aria-label={t("providers.up")}
                      disabled={!enabled || index === 0}
                      onClick={() => setOrder(move(order, index, index - 1))}
                    >
                      <ArrowUpIcon />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      aria-label={t("providers.down")}
                      disabled={!enabled || index === order.length - 1}
                      onClick={() => setOrder(move(order, index, index + 1))}
                    >
                      <ArrowDownIcon />
                    </Button>
                    <Switch
                      aria-label={t(`settings.tools.web.providers.${provider}`)}
                      checked={enabled}
                      onCheckedChange={(on) =>
                        setOrder(on ? [...order, provider] : order.filter((p) => p !== provider))
                      }
                    />
                  </ItemActions>
                </Item>
              )
            })}
          </div>
        </FieldSet>
        <Field>
          <FieldLabel htmlFor="searxng-url">{t("settings.tools.web.searxng")}</FieldLabel>
          <Input
            id="searxng-url"
            type="url"
            value={web.searxng_url ?? ""}
            placeholder="https://searx.example.org"
            onChange={(e) => onChange({ ...web, searxng_url: e.target.value })}
          />
          <FieldDescription>{t("settings.tools.web.searxngHint")}</FieldDescription>
        </Field>
      </FieldGroup>
    </SettingsCard>
  )
}

/** Key names of the providers that need one, each with its stored key. */
export function SearchKeysCard({ web, keySources, onChange, onKeyChange }: SearchKeysCardProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard
      icon={KeyRoundIcon}
      title={t("layout.cards.searchKeys.title")}
      description={t("layout.cards.searchKeys.description")}
    >
      <FieldGroup>
        {(Object.keys(KEYED_PROVIDERS) as (keyof typeof KEYED_PROVIDERS)[]).map((provider) => (
          <KeyNames
            key={provider}
            provider={provider}
            names={web[KEYED_PROVIDERS[provider]]}
            keySources={keySources}
            onChange={(names) => onChange({ ...web, [KEYED_PROVIDERS[provider]]: names })}
            onKeyChange={onKeyChange}
          />
        ))}
      </FieldGroup>
    </SettingsCard>
  )
}

type KeyNamesProps = {
  provider: keyof typeof KEYED_PROVIDERS
  names: string[]
  keySources: KeySources
  onChange: (names: string[]) => void
  onKeyChange: (env: string, stored: boolean) => void
}

/** Key names of one provider, with their status; a value is stored per name. */
function KeyNames({ provider, names, keySources, onChange, onKeyChange }: KeyNamesProps) {
  const { t } = useTranslation()
  const id = `${provider}-key-names`
  return (
    <FieldSet>
      <FieldLegend variant="label">{t(`settings.tools.web.providers.${provider}`)}</FieldLegend>
      <Field>
        <FieldLabel htmlFor={id}>{t("settings.tools.web.keyNames")}</FieldLabel>
        <Input
          id={id}
          className="font-mono text-xs"
          value={names.join(", ")}
          onChange={(e) =>
            onChange(
              e.target.value
                .split(",")
                .map((name) => name.trim())
                .filter((name, i, all) => name !== "" || i === all.length - 1),
            )
          }
        />
        <FieldDescription>{t("settings.tools.web.keyNamesHint", { prefix: `${provider.toUpperCase()}_API_KEY` })}</FieldDescription>
      </Field>
      {names.filter(Boolean).map((name) => (
        <KeyField
          key={name}
          id={`${provider}-key-${name}`}
          label={name}
          env={name}
          source={keySources[name] ?? null}
          onStored={onKeyChange}
        />
      ))}
    </FieldSet>
  )
}
