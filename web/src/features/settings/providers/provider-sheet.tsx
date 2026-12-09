import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet"
import { KINDS, type DraftProvider, type KeySources } from "@/features/settings/domain/draft"
import { KeyField } from "@/features/settings/providers/key-field"
import { ProviderTestButton, ProviderTestResult } from "@/features/settings/providers/provider-test"
import { useProviderTest } from "@/features/settings/providers/use-provider-test"
import { ModelField } from "@/features/settings/providers/model-field"

type ProviderSheetProps = {
  provider: DraftProvider | null
  isNew: boolean
  takenNames: string[]
  keySources: KeySources
  onApply: (provider: DraftProvider) => void
  onClose: () => void
  onKeyChange: (env: string, stored: boolean) => void
}

export function ProviderSheet({ provider, onClose, ...rest }: ProviderSheetProps) {
  return (
    <Sheet open={provider !== null} onOpenChange={(open) => !open && onClose()}>
      <SheetContent className="w-full gap-0 sm:max-w-lg">
        {provider && <ProviderForm key={provider.uid} initial={provider} onClose={onClose} {...rest} />}
      </SheetContent>
    </Sheet>
  )
}

type FormProps = Omit<ProviderSheetProps, "provider"> & { initial: DraftProvider }

function ProviderForm({ initial, isNew, takenNames, keySources, onApply, onClose, onKeyChange }: FormProps) {
  const { t } = useTranslation()
  const [p, setP] = useState(initial)
  const set = (patch: Partial<DraftProvider>) => setP((current) => ({ ...current, ...patch }))
  const nameTaken = takenNames.includes(p.name.trim())
  const urlValid = /^https?:\/\/\S+$/.test(p.base_url.trim())
  const complete = p.name.trim() && p.model.trim() && urlValid && !nameTaken
  const env = p.api_key_env?.trim() ?? ""
  const { test, run } = useProviderTest()

  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (complete) onApply({ ...p, name: p.name.trim(), base_url: p.base_url.trim(), model: p.model.trim() })
      }}
    >
      <SheetHeader>
        <SheetTitle className="flex items-center gap-2">
          {isNew ? t("providers.addTitle") : t("providers.editTitle", { name: initial.name })}
          {p.preset && <Badge variant="secondary">{p.preset}</Badge>}
        </SheetTitle>
        <SheetDescription>{t("providers.sheetHint")}</SheetDescription>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <FieldGroup>
          <Field data-invalid={nameTaken || undefined}>
            <FieldLabel htmlFor="provider-name">{t("providers.name")}</FieldLabel>
            <Input id="provider-name" value={p.name} onChange={(e) => set({ name: e.target.value })} />
            {nameTaken && <FieldError>{t("providers.nameTaken")}</FieldError>}
          </Field>
          <Field>
            <FieldLabel htmlFor="provider-kind">{t("providers.kind")}</FieldLabel>
            <Select value={p.kind} onValueChange={(kind) => set({ kind })}>
              <SelectTrigger id="provider-kind" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {KINDS.map((kind) => (
                  <SelectItem key={kind} value={kind}>
                    {t(`providers.kinds.${kind}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field data-invalid={(p.base_url && !urlValid) || undefined}>
            <FieldLabel htmlFor="provider-url">{t("providers.baseUrl")}</FieldLabel>
            <Input
              id="provider-url"
              value={p.base_url}
              className="font-mono text-xs"
              placeholder="https://api.example.com/v1"
              onChange={(e) => set({ base_url: e.target.value })}
            />
          </Field>
          <Field>
            <FieldLabel htmlFor="provider-model">{t("providers.model")}</FieldLabel>
            <ModelField id="provider-model" preset={p.preset} value={p.model} onChange={(model) => set({ model })} />
            {p.preset && <FieldDescription>{t("providers.modelHint")}</FieldDescription>}
          </Field>
          <FieldSeparator />
          <Field>
            <FieldLabel htmlFor="provider-env">{t("providers.keyEnv")}</FieldLabel>
            <Input
              id="provider-env"
              value={p.api_key_env ?? ""}
              className="font-mono text-xs"
              placeholder="GROQ_API_KEY"
              onChange={(e) => set({ api_key_env: e.target.value.toUpperCase() })}
            />
            <FieldDescription>{t("providers.keyEnvHint")}</FieldDescription>
          </Field>
          {env && <KeyField env={env} source={keySources[env] ?? null} onStored={onKeyChange} />}
        </FieldGroup>
      </div>
      <SheetFooter className="flex-row flex-wrap items-center justify-end border-t">
        <div className="mr-auto flex min-w-0 flex-1 flex-col items-start gap-1">
          <ProviderTestButton
            running={test.state === "running"}
            disabled={!p.model.trim() || !urlValid}
            onClick={() => void run(p)}
          />
          <ProviderTestResult test={test} />
        </div>
        <Button type="button" variant="ghost" onClick={onClose}>
          {t("providers.cancel")}
        </Button>
        <Button type="submit" disabled={!complete}>
          {isNew ? t("providers.add") : t("providers.apply")}
        </Button>
      </SheetFooter>
    </form>
  )
}
