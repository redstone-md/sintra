import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { CircleAlertIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { ModelBadges, ModelFacts } from "@/features/settings/providers/model-badges"
import { ModelPicker } from "@/features/settings/providers/model-picker"
import type { GatewayClient } from "@/shared/api/client"
import type { ModelList } from "@/shared/api/catalog-schema"
import { useResource } from "@/shared/lib/use-resource"

type ModelFieldProps = { id: string; preset: string | null; value: string; onChange: (model: string) => void }

// models.dev is cached by the gateway; this keeps one request per preset per page load.
const cache = new Map<string, Promise<ModelList>>()

function loadModels(client: GatewayClient, preset: string): Promise<ModelList> {
  let request = cache.get(preset)
  if (!request) {
    request = client.models(preset)
    request.catch(() => cache.delete(preset))
    cache.set(preset, request)
  }
  return request
}

/** The catalogue picker when the provider has a preset, a plain input otherwise. */
export function ModelField(props: ModelFieldProps) {
  if (!props.preset) return <PlainModelInput {...props} />
  return <CatalogModelField key={props.preset} {...props} preset={props.preset} />
}

function PlainModelInput({ id, value, onChange }: ModelFieldProps) {
  const { t } = useTranslation()
  return (
    <Input
      id={id}
      value={value}
      className="font-mono"
      placeholder={t("models.customPlaceholder")}
      onChange={(e) => onChange(e.target.value)}
    />
  )
}

function CatalogModelField(props: ModelFieldProps & { preset: string }) {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => loadModels(client, props.preset), [client, props.preset])
  const [resource] = useResource(load)

  if (resource.state === "loading") return <Skeleton className="h-9" />
  if (resource.state === "error") {
    return (
      <div className="flex flex-col gap-2">
        <Alert>
          <CircleAlertIcon />
          <AlertTitle>{t("models.unavailable")}</AlertTitle>
          <AlertDescription>{t("models.unavailableHint")}</AlertDescription>
        </Alert>
        <PlainModelInput {...props} />
      </div>
    )
  }
  const { models } = resource.data
  if (models.length === 0) return <PlainModelInput {...props} />
  const selected = models.find((m) => m.id === props.value)
  return (
    <div className="flex flex-col gap-2">
      <ModelPicker id={props.id} models={models} value={props.value} onChange={props.onChange} />
      {selected ? (
        <>
          <ModelBadges model={selected} />
          <ModelFacts model={selected} />
          {!selected.tool_call && <p className="text-xs text-destructive">{t("models.noTools")}</p>}
        </>
      ) : (
        props.value && <p className="text-xs text-muted-foreground">{t("models.notInCatalog")}</p>
      )}
    </div>
  )
}
