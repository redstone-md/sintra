import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ArrowDownIcon, ArrowUpIcon, PencilIcon, PlusIcon, ServerIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import {
  move,
  newProvider,
  providerFromPreset,
  type DraftProvider,
  type KeySources,
} from "@/features/settings/domain/draft"
import { KeyStatus } from "@/features/settings/keys/key-field"
import { PresetPicker } from "@/features/settings/providers/preset-picker"
import { ProviderTestButton, ProviderTestResult } from "@/features/settings/providers/provider-test"
import { useProviderTest } from "@/features/settings/providers/use-provider-test"
import { ProviderSheet } from "@/features/settings/providers/provider-sheet"
import { hostOf } from "@/shared/lib/format"

type ProviderListProps = {
  providers: DraftProvider[]
  keySources: KeySources
  onChange: (providers: DraftProvider[]) => void
  onKeyChange: (env: string, stored: boolean) => void
}

export function ProviderList({ providers, keySources, onChange, onKeyChange }: ProviderListProps) {
  const { t } = useTranslation()
  const [picking, setPicking] = useState(false)
  const [editing, setEditing] = useState<{ provider: DraftProvider; isNew: boolean } | null>(null)
  const names = providers.map((p) => p.name)

  const apply = (provider: DraftProvider) => {
    const exists = providers.some((p) => p.uid === provider.uid)
    onChange(exists ? providers.map((p) => (p.uid === provider.uid ? provider : p)) : [...providers, provider])
    setEditing(null)
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("overview.chain")}</CardTitle>
        <CardDescription>{t("overview.chainHint")}</CardDescription>
        <CardAction>
          <Button size="sm" onClick={() => setPicking(true)}>
            <PlusIcon />
            <span className="hidden sm:inline">{t("providers.add")}</span>
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent>
        {providers.length === 0 ? (
          <Empty className="border">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <ServerIcon />
              </EmptyMedia>
              <EmptyTitle>{t("providers.emptyTitle")}</EmptyTitle>
              <EmptyDescription>{t("providers.emptyText")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          <ItemGroup className="gap-2">
            {providers.map((provider, index) => (
              <ProviderRow
                key={provider.uid}
                provider={provider}
                index={index}
                last={index === providers.length - 1}
                keySources={keySources}
                onMove={(to) => onChange(move(providers, index, to))}
                onEdit={() => setEditing({ provider, isNew: false })}
                onRemove={() => onChange(providers.filter((p) => p.uid !== provider.uid))}
              />
            ))}
          </ItemGroup>
        )}
      </CardContent>
      <PresetPicker
        open={picking}
        onOpenChange={setPicking}
        onPick={(preset) => {
          setPicking(false)
          setEditing({ provider: preset ? providerFromPreset(preset, names) : newProvider(), isNew: true })
        }}
      />
      <ProviderSheet
        provider={editing?.provider ?? null}
        isNew={editing?.isNew ?? false}
        takenNames={names.filter((n) => n !== editing?.provider.name || editing.isNew)}
        keySources={keySources}
        onApply={apply}
        onClose={() => setEditing(null)}
        onKeyChange={onKeyChange}
      />
    </Card>
  )
}

function IconButton({ label, children, ...props }: React.ComponentProps<typeof Button> & { label: string }) {
  return (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} {...props}>
      {children}
    </Button>
  )
}

type ProviderRowProps = {
  provider: DraftProvider
  index: number
  last: boolean
  keySources: KeySources
  onMove: (to: number) => void
  onEdit: () => void
  onRemove: () => void
}

function ProviderRow({ provider, index, last, keySources, onMove, onEdit, onRemove }: ProviderRowProps) {
  const { t } = useTranslation()
  const { test, run } = useProviderTest()
  return (
    <Item variant="outline" className="items-start sm:flex-nowrap sm:items-center">
      <ItemMedia variant="icon" className="font-mono text-sm tabular-nums">
        {index + 1}
      </ItemMedia>
      <ItemContent className="min-w-0">
        <ItemTitle className="flex-wrap">
          {provider.name}
          {provider.preset && <Badge variant="secondary">{provider.preset}</Badge>}
          {provider.kind === "chatgpt" ? (
            <Badge variant="outline">{t("chatgpt.badge")}</Badge>
          ) : (
            <KeyStatus
              keyless={!provider.api_key_env}
              source={provider.api_key_env ? (keySources[provider.api_key_env] ?? null) : null}
            />
          )}
        </ItemTitle>
        <ItemDescription className="truncate font-mono text-xs">
          {provider.model} · {hostOf(provider.base_url)}
        </ItemDescription>
        <ProviderTestResult test={test} className="mt-1" />
      </ItemContent>
      <ItemActions className="w-full justify-end gap-1 border-t pt-2 sm:w-auto sm:border-0 sm:pt-0">
        <div className="flex gap-1">
          <IconButton label={t("providers.up")} disabled={index === 0} onClick={() => onMove(index - 1)}>
            <ArrowUpIcon />
          </IconButton>
          <IconButton label={t("providers.down")} disabled={last} onClick={() => onMove(index + 1)}>
            <ArrowDownIcon />
          </IconButton>
          <ProviderTestButton compact running={test.state === "running"} onClick={() => void run(provider)} />
        </div>
        <div className="flex gap-1">
          <IconButton label={t("providers.edit")} onClick={onEdit}>
            <PencilIcon />
          </IconButton>
          <IconButton label={t("settings.remove", { name: provider.name })} onClick={onRemove}>
            <Trash2Icon />
          </IconButton>
        </div>
      </ItemActions>
    </Item>
  )
}
