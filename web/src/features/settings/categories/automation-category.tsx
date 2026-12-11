import type { CategoryProps } from "@/features/settings/categories"
import { BrowserEngineCard } from "@/features/settings/sections/browser-card"
import { RelatedPagesCard } from "@/features/settings/sections/info-cards"
import { LichessCard } from "@/features/settings/sections/lichess-card"
import { SchedulerCard } from "@/features/settings/sections/scheduler-card"
import { ToolGroupsCard, WeatherCard } from "@/features/settings/sections/tools-cards"
import { SearchKeysCard, SearchProvidersCard } from "@/features/settings/sections/web-search-cards"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/** What the agent can do on its own: tools, web search, the scheduler, the browser engine and Lichess. */
export function AutomationCategory({ settings }: CategoryProps) {
  const { draft, update } = settings
  const tools = draft.tools
  const web = { web: tools.web, onChange: (web: typeof tools.web) => update({ tools: { ...tools, web } }) }
  return (
    <MasonryGrid>
      <ToolGroupsCard tools={tools} onChange={(next) => update({ tools: next })} />
      <SearchProvidersCard {...web} />
      <SchedulerCard scheduler={draft.scheduler} onChange={(scheduler) => update({ scheduler })} />
      <WeatherCard tools={tools} onChange={(next) => update({ tools: next })} />
      <SearchKeysCard {...web} keySources={settings.keySources} onKeyChange={settings.setKeySource} />
      <BrowserEngineCard browser={draft.browser} onChange={(browser) => update({ browser })} />
      <LichessCard lichess={settings.view.lichess} keySources={settings.keySources} onKeyChange={settings.setKeySource} />
      <RelatedPagesCard routes={["schedule", "browser", "mcp", "skills"]} />
    </MasonryGrid>
  )
}
