import type { CategoryProps } from "@/features/settings/categories"
import { ConversationCard } from "@/features/settings/sections/conversation-card"
import { ExpressiveCard } from "@/features/settings/sections/expressive-card"
import { ListeningCard, RestoreCard, VolumeCard } from "@/features/settings/sections/voice-cards"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** How Sintra behaves in a voice room: when it listens, talks back, and recovers. */
export function VoiceCategory({ settings: { draft, update } }: CategoryProps) {
  const voice = { voice: draft.voice, onChange: (voice: typeof draft.voice) => update({ voice }) }
  return (
    <MasonryGrid>
      <ListeningCard {...voice} />
      <ConversationCard {...voice} />
      <VolumeCard {...voice} />
      <ExpressiveCard {...voice} />
      <RestoreCard {...voice} />
    </MasonryGrid>
  )
}
