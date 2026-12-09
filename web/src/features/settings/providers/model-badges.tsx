import { useTranslation } from "react-i18next"
import { AudioLinesIcon, BrainIcon, EyeIcon, FileTextIcon, PackageOpenIcon, WrenchIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import type { Model } from "@/shared/api/catalog-schema"
import { formatCost, formatTokens } from "@/shared/lib/format"
import { cn } from "@/lib/utils"

const MODALITY_ICONS = { image: EyeIcon, audio: AudioLinesIcon, pdf: FileTextIcon } as const

/** Capability icons and limits of a models.dev model. */
/** `compact` shows capabilities as icons only, for dense lists. */
export function ModelBadges({ model, compact = false, className }: { model: Model; compact?: boolean; className?: string }) {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const capabilities = [
    model.tool_call && { key: "tools", Icon: WrenchIcon },
    model.reasoning && { key: "reasoning", Icon: BrainIcon },
    ...model.input
      .filter((m): m is keyof typeof MODALITY_ICONS => m in MODALITY_ICONS)
      .map((m) => ({ key: m, Icon: MODALITY_ICONS[m] })),
    model.open_weights && { key: "openWeights", Icon: PackageOpenIcon },
  ].filter((c) => c !== false)

  return (
    <div className={cn("flex flex-wrap items-center gap-1", className)}>
      {capabilities.map(({ key, Icon }) => (
        <Badge key={key} variant="outline" className="gap-1 px-1.5" title={t(`models.caps.${key}`)}>
          <Icon className="size-3" />
          <span className={compact ? "sr-only" : "sr-only sm:not-sr-only"}>{t(`models.caps.${key}`)}</span>
        </Badge>
      ))}
      {model.context !== null && (
        <Badge variant="secondary" className="font-mono" title={t("models.context")}>
          {formatTokens(model.context, lang)}
        </Badge>
      )}
      {model.free ? (
        <Badge>{t("models.free")}</Badge>
      ) : (
        model.cost_input !== null &&
        model.cost_output !== null && (
          <Badge variant="secondary" className="font-mono" title={t("models.costHint")}>
            {formatCost(model.cost_input, lang)} / {formatCost(model.cost_output, lang)}
          </Badge>
        )
      )}
      {model.status && (
        <Badge variant={model.status === "deprecated" ? "destructive" : "outline"}>
          {t(`models.status.${model.status}`, { defaultValue: model.status })}
        </Badge>
      )}
    </div>
  )
}

/** One-line summary under the model field: limits and knowledge cut-off. */
export function ModelFacts({ model }: { model: Model }) {
  const { t, i18n } = useTranslation()
  const facts = [
    model.context !== null && t("models.contextFact", { value: formatTokens(model.context, i18n.language) }),
    model.output_limit !== null && t("models.outputFact", { value: formatTokens(model.output_limit, i18n.language) }),
    model.knowledge && t("models.knowledgeFact", { value: model.knowledge }),
    model.release_date && t("models.releaseFact", { value: model.release_date }),
  ].filter(Boolean)
  return <p className="text-xs text-muted-foreground">{facts.join(" · ")}</p>
}
