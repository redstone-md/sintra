import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { ExternalLinkIcon, PencilIcon, ServerIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import type { Preset } from "@/shared/api/catalog-schema"
import { hostOf } from "@/shared/lib/format"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

type PresetPickerProps = { open: boolean; onOpenChange: (open: boolean) => void; onPick: (preset: Preset | null) => void }

const GROUPS = [
  ["free", (p: Preset) => p.free_tier && !p.local],
  ["local", (p: Preset) => p.local],
  ["paid", (p: Preset) => !p.free_tier && !p.local],
] as const

export function PresetPicker({ open, onOpenChange, onPick }: PresetPickerProps) {
  const { t } = useTranslation()
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="gap-0 overflow-hidden p-0 sm:max-w-lg">
        <DialogHeader className="p-4 pb-3">
          <DialogTitle>{t("presets.title")}</DialogTitle>
          <DialogDescription>{t("presets.description")}</DialogDescription>
        </DialogHeader>
        {open && <PresetList onPick={onPick} />}
      </DialogContent>
    </Dialog>
  )
}

function PresetList({ onPick }: { onPick: (preset: Preset | null) => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.presets(), [client])
  const [resource, reload] = useResource(load)

  if (resource.state === "loading") return <Skeleton className="m-4 h-64" />
  if (resource.state === "error") {
    return (
      <div className="p-4">
        <LoadError error={resource.error} onRetry={reload} />
      </div>
    )
  }
  return (
    <Command className="border-t">
      <CommandInput placeholder={t("presets.search")} />
      <CommandList className="max-h-[min(28rem,60vh)]">
        <CommandEmpty>{t("presets.none")}</CommandEmpty>
        {GROUPS.map(([group, belongs]) => {
          const presets = resource.data.filter(belongs)
          if (presets.length === 0) return null
          return (
            <CommandGroup key={group} heading={t(`presets.groups.${group}`)}>
              {presets.map((preset) => (
                <PresetItem key={preset.id} preset={preset} onPick={onPick} />
              ))}
            </CommandGroup>
          )
        })}
        <CommandGroup heading={t("presets.groups.custom")}>
          <CommandItem value="custom" onSelect={() => onPick(null)}>
            <PencilIcon />
            {t("presets.custom")}
          </CommandItem>
        </CommandGroup>
      </CommandList>
    </Command>
  )
}

function PresetItem({ preset, onPick }: { preset: Preset; onPick: (preset: Preset) => void }) {
  const { t } = useTranslation()
  return (
    <CommandItem value={preset.id} keywords={[preset.name]} onSelect={() => onPick(preset)}>
      <ServerIcon />
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="font-medium">{preset.name}</span>
        <span className="truncate font-mono text-xs text-muted-foreground">{hostOf(preset.base_url)}</span>
      </div>
      {preset.free_tier && <Badge variant="secondary">{t("presets.free")}</Badge>}
      {preset.local && <Badge variant="outline">{t("presets.local")}</Badge>}
      {preset.signup_url && (
        <a
          href={preset.signup_url}
          target="_blank"
          rel="noreferrer"
          className="rounded-sm p-1 text-muted-foreground hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
          title={t("presets.signup")}
          aria-label={t("presets.signupFor", { name: preset.name })}
          onClick={(e) => e.stopPropagation()}
        >
          <ExternalLinkIcon className="size-4" />
        </a>
      )}
    </CommandItem>
  )
}
