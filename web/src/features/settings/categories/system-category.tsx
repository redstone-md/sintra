import type { CategoryProps } from "@/features/settings/categories"
import { ConfigFileCard, InterfaceCard } from "@/features/settings/sections/system-cards"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** The configuration file and this dashboard's own preferences. */
export function SystemCategory({ settings }: CategoryProps) {
  return (
    <MasonryGrid>
      <ConfigFileCard path={settings.view.path} />
      <InterfaceCard />
    </MasonryGrid>
  )
}
