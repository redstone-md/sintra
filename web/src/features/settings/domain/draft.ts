import type { ChannelId, ConfigInput, ConfigView, KeySource, ProviderInput } from "@/shared/api/schema"
import type { Preset } from "@/shared/api/catalog-schema"

/** A provider being edited; `uid` keys list rows while names are still changing. */
export type DraftProvider = ProviderInput & { uid: number }

export type Draft = Omit<ConfigInput, "llm"> & { llm: { providers: DraftProvider[] } }

export const LISTEN_MODES = ["wake", "addressed", "open"] as const
export const SOURCES = ["radio", "soundcloud", "youtube", "local", "url", "spotify"] as const
export const PROFILES = ["pi4", "pi5", "desktop", "server", "auto"] as const
export const KINDS = ["openai-compatible", "anthropic", "chatgpt"] as const
/** The only endpoint a `chatgpt` provider may use; the gateway refuses others. */
export const CHATGPT_BASE_URL = "https://chatgpt.com/backend-api/codex"
export const MAX_VOLUME = 150
export const MAX_RESTORE_AGE_MINUTES = 7 * 24 * 60
export const FOLLOW_UP_SCOPES = ["speaker", "room"] as const
export const BARGE_IN_SCOPES = ["anyone", "answered"] as const
/** Allowed ranges of the conversation keys, as the gateway checks them. */
export const FOLLOW_UP_SECONDS = { min: 0, max: 60 } as const
export const CHAT_IDLE_MINUTES = { min: 1, max: 60 } as const
export const BARGE_IN_MS = { min: 100, max: 2000 } as const
export const MAX_GRACE_SECONDS = 86_400
export const MAX_JOBS_PER_PERSON = 1000
/** Allowed ranges of `[memory]` and `[agent.persona]`, as the gateway checks them. */
export const MEMORY_LIMITS = {
  max_facts_per_person: { min: 10, max: 1000 },
  prompt_budget_chars: { min: 200, max: 8000 },
  prompt_facts: { min: 0, max: 50 },
  shared_context_messages: { min: 1, max: 40 },
  shared_context_hours: { min: 1, max: 168 },
  shared_context_chars: { min: 200, max: 4000 },
} as const
/** Values of `[memory] shared_context_in_groups`. */
export const GROUP_SHARING = ["never", "owner", "everyone"] as const
/** Allowed ranges of the `[agent]` context keys, as the gateway checks them. */
export const CONTEXT_LIMITS = {
  history_messages: { min: 4, max: 500 },
  context_budget: { min: 500, max: 1_000_000 },
  context_percent: { min: 10, max: 90 },
  default_context_window: { min: 2048, max: 10_000_000 },
  soft_compact_percent: { min: 0, max: 95 },
  summary_keep_messages: { min: 2, max: 100 },
  active_skills_chars: { min: 500, max: 50_000 },
} as const
/** Allowed `context_window` of a provider. */
export const CONTEXT_WINDOW = { min: 1024, max: 10_000_000 } as const
export const PERSONA_LIMITS = { name: 40, personality: 1000, tone: 200 } as const
export const CHANNELS = ["telegram", "discord"] as const satisfies readonly ChannelId[]
/** Values of `[browser] engine`. */
export const BROWSER_ENGINES = ["chrome", "firefox"] as const
export const TOOL_GROUPS = ["web", "weather", "calc", "notes", "clock"] as const
export const SEARCH_PROVIDERS = ["searxng", "brave", "tavily", "duckduckgo"] as const
/** Search providers that need keys, with the field holding their key names. */
export const KEYED_PROVIDERS = { brave: "brave_keys", tavily: "tavily_keys" } as const

let nextUid = 1

export function newProvider(fields: Partial<ProviderInput> = {}): DraftProvider {
  return {
    uid: nextUid++,
    name: "",
    preset: null,
    kind: "openai-compatible",
    base_url: "",
    model: "",
    api_key_env: null,
    context_window: null,
    ...fields,
  }
}

export function providerFromPreset(preset: Preset, taken: string[]): DraftProvider {
  return newProvider({
    name: uniqueName(preset.id, taken),
    preset: preset.id,
    kind: preset.kind,
    base_url: preset.base_url,
    model: preset.default_model ?? "",
    api_key_env: preset.api_key_env,
  })
}

function uniqueName(base: string, taken: string[]): string {
  if (!taken.includes(base)) return base
  let n = 2
  while (taken.includes(`${base}-${n}`)) n++
  return `${base}-${n}`
}

export function toDraft(view: ConfigView): Draft {
  return {
    profile: view.profile,
    llm: {
      providers: view.llm.providers.map((p) =>
        newProvider({
          name: p.name,
          preset: p.preset,
          kind: p.kind,
          base_url: p.base_url,
          model: p.model,
          api_key_env: p.api_key_env,
          context_window: p.context_window,
        }),
      ),
    },
    agent: { ...view.agent, persona: { ...view.agent.persona } },
    memory: { ...view.memory },
    voice: { ...view.voice, names: [...view.voice.names], listen: [...view.voice.listen] },
    music: { sources: [...view.music.sources] },
    scheduler: { ...view.scheduler },
    browser: { ...view.browser },
    channels: {
      telegram: { enabled: view.channels.telegram.enabled },
      discord: { enabled: view.channels.discord.enabled },
    },
    tools: {
      groups: [...view.tools.groups],
      web: {
        ...view.tools.web,
        search_providers: [...view.tools.web.search_providers],
        brave_keys: [...view.tools.web.brave_keys],
        tavily_keys: [...view.tools.web.tavily_keys],
      },
      weather: { ...view.tools.weather },
    },
  }
}

/** One provider as the gateway takes it; an empty key name becomes `null`. */
export function toProviderInput(p: DraftProvider): ProviderInput {
  return {
    name: p.name.trim(),
    preset: p.preset,
    kind: p.kind,
    base_url: p.base_url.trim(),
    model: p.model.trim(),
    api_key_env: p.api_key_env?.trim() ? p.api_key_env.trim() : null,
    context_window: p.context_window,
  }
}

/** The request body for `PUT /config`; blank optional texts become `null`. */
export function toInput(draft: Draft): ConfigInput {
  const { web, weather } = draft.tools
  return {
    ...draft,
    llm: { providers: draft.llm.providers.map(toProviderInput) },
    tools: {
      ...draft.tools,
      web: {
        ...web,
        searxng_url: web.searxng_url?.trim() || null,
        brave_keys: web.brave_keys.filter(Boolean),
        tavily_keys: web.tavily_keys.filter(Boolean),
      },
      weather: { default_location: weather.default_location?.trim() || null },
    },
  }
}

export function sameConfig(a: Draft, b: Draft): boolean {
  return JSON.stringify(toInput(a)) === JSON.stringify(toInput(b))
}

/** Key and bot token status by variable name, from the saved view. */
export type KeySources = Record<string, KeySource>

export function keySourcesOf(view: ConfigView): KeySources {
  const sources: KeySources = {}
  for (const p of view.llm.providers) if (p.api_key_env) sources[p.api_key_env] = p.key_source
  for (const id of CHANNELS) sources[view.channels[id].token_name] = view.channels[id].token_source
  sources[view.lichess.token_name] = view.lichess.token_source
  Object.assign(sources, view.tools.key_sources)
  return sources
}

export function move<T>(items: T[], from: number, to: number): T[] {
  if (to < 0 || to >= items.length) return items
  const next = [...items]
  const [item] = next.splice(from, 1)
  next.splice(to, 0, item)
  return next
}

export function toggle<T>(items: readonly T[], item: T, on: boolean): T[] {
  return on ? (items.includes(item) ? [...items] : [...items, item]) : items.filter((i) => i !== item)
}
