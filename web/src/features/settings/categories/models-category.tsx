import type { CategoryProps } from "@/features/settings/categories"
import { ProviderList } from "@/features/settings/providers/provider-list"
import { KeysCard } from "@/features/settings/sections/info-cards"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"

/** The LLM fallback chain as the main tile, the keys it and the rest of the file use beside it. */
export function ModelsCategory({ settings }: CategoryProps) {
  return (
    <BentoGrid columns={3}>
      <BentoTile size="wide">
        <ProviderList
          providers={settings.draft.llm.providers}
          keySources={settings.keySources}
          onChange={(providers) => settings.update({ llm: { providers } })}
          onKeyChange={settings.setKeySource}
        />
      </BentoTile>
      <BentoTile>
        <KeysCard keySources={settings.keySources} />
      </BentoTile>
    </BentoGrid>
  )
}
