import type { CategoryProps } from "@/features/settings/categories"
import { RelatedPagesCard } from "@/features/settings/sections/info-cards"
import { MusicCard } from "@/features/settings/sections/music-card"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** Where music comes from; sounds are managed on the Soundpad page. */
export function MediaCategory({ settings: { draft, update } }: CategoryProps) {
  return (
    <MasonryGrid>
      <MusicCard music={draft.music} onChange={(music) => update({ music })} />
      <RelatedPagesCard routes={["soundpad"]} />
    </MasonryGrid>
  )
}
