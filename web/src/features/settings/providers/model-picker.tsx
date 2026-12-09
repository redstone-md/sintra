import { useMemo, useState } from "react"
import { useTranslation } from "react-i18next"
import { ChevronsUpDownIcon, PencilIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { Label } from "@/components/ui/label"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { Switch } from "@/components/ui/switch"
import { ModelBadges } from "@/features/settings/providers/model-badges"
import type { Model } from "@/shared/api/catalog-schema"
import { cn } from "@/lib/utils"

type ModelPickerProps = { id: string; models: Model[]; value: string; onChange: (model: string) => void }
type Filters = { tools: boolean; free: boolean; current: boolean }

const FILTERS = ["tools", "free", "current"] as const

export function ModelPicker({ id, models, value, onChange }: ModelPickerProps) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const [search, setSearch] = useState("")
  // Sintra calls tools on every turn, so models without tool calling are hidden first.
  const [filters, setFilters] = useState<Filters>({ tools: true, free: false, current: true })
  const selected = models.find((m) => m.id === value)

  const visible = useMemo(
    () =>
      models.filter(
        (m) =>
          (!filters.tools || m.tool_call) &&
          (!filters.free || m.free) &&
          (!filters.current || m.status !== "deprecated"),
      ),
    [models, filters],
  )
  const custom = search.trim()
  const pick = (model: string) => {
    onChange(model)
    setOpen(false)
    setSearch("")
  }

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button id={id} variant="outline" role="combobox" aria-expanded={open} className="w-full justify-between font-normal">
          <span className={cn("truncate", !value && "text-muted-foreground")}>
            {selected ? selected.name : value || t("models.choose")}
          </span>
          <ChevronsUpDownIcon className="opacity-50" />
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-(--radix-popover-trigger-width) min-w-[min(28rem,calc(100vw-2rem))] p-0" align="start">
        <Command>
          <CommandInput value={search} onValueChange={setSearch} placeholder={t("models.search")} />
          <div className="flex flex-wrap gap-x-4 gap-y-2 border-b px-3 py-2">
            {FILTERS.map((key) => (
              <div key={key} className="flex items-center gap-2">
                <Switch
                  id={`${id}-${key}`}
                  size="sm"
                  checked={filters[key]}
                  onCheckedChange={(on) => setFilters((f) => ({ ...f, [key]: on }))}
                />
                <Label htmlFor={`${id}-${key}`} className="text-xs font-normal">
                  {t(`models.filters.${key}`)}
                </Label>
              </div>
            ))}
          </div>
          <CommandList className="max-h-80">
            <CommandEmpty>{t("models.none")}</CommandEmpty>
            <CommandGroup heading={t("models.count", { shown: visible.length, total: models.length })}>
              {visible.map((model) => (
                <CommandItem
                  key={model.id}
                  value={model.id}
                  keywords={[model.name, model.family ?? ""]}
                  onSelect={() => pick(model.id)}
                  data-checked={model.id === value}
                  className={cn(model.status === "deprecated" && "opacity-60")}
                >
                  <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span className="truncate font-medium">{model.name}</span>
                    <span className="truncate font-mono text-xs text-muted-foreground">{model.id}</span>
                    <ModelBadges model={model} compact className="pt-1" />
                  </div>
                </CommandItem>
              ))}
            </CommandGroup>
            {custom && !models.some((m) => m.id === custom) && (
              <CommandGroup forceMount>
                <CommandItem forceMount value={`custom:${custom}`} onSelect={() => pick(custom)}>
                  <PencilIcon />
                  <span className="truncate">{t("models.useCustom", { id: custom })}</span>
                </CommandItem>
              </CommandGroup>
            )}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  )
}
