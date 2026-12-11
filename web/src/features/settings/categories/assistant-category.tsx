import { ContextBudgetCard, HistoryCard } from "@/features/settings/sections/context-cards"
import { MemoryCard, SharedContextCard } from "@/features/settings/sections/memory-cards"
import { PersonaCard } from "@/features/settings/sections/persona-card"
import type { CategoryProps } from "@/features/settings/categories"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** Who the assistant is, what it remembers and how much of a conversation it carries. */
export function AssistantCategory({ settings: { draft, update } }: CategoryProps) {
  const memory = { memory: draft.memory, onChange: (memory: typeof draft.memory) => update({ memory }) }
  const agent = { agent: draft.agent, onChange: (agent: typeof draft.agent) => update({ agent }) }
  return (
    <MasonryGrid>
      <PersonaCard
        persona={draft.agent.persona}
        onChange={(persona) => update({ agent: { ...draft.agent, persona } })}
      />
      <MemoryCard {...memory} />
      <ContextBudgetCard {...agent} />
      <SharedContextCard {...memory} />
      <HistoryCard {...agent} />
    </MasonryGrid>
  )
}
