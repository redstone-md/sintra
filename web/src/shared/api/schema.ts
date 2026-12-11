import { z } from "zod"

// Mirrors the gateway contract in crates/sintra-gateway. Responses are parsed at the
// edge so a version mismatch shows as a clear error instead of a broken screen.

export const channelStateSchema = z.enum(["disabled", "missing_token", "starting", "connected", "error"])

export const channelStatusSchema = z.object({
  id: z.string(),
  enabled: z.boolean(),
  state: channelStateSchema,
  detail: z.string().nullable(),
})

export const statusSchema = z.object({
  name: z.string(),
  version: z.string(),
  profile: z.string(),
  uptime_secs: z.number(),
  channels: z.array(channelStatusSchema),
  mcp: z
    .array(z.object({ name: z.string(), state: z.string(), tools: z.number(), last_error: z.string().nullable() }))
    .default([]),
})

export const keySourceSchema = z.enum(["env", "file"]).nullable()

export const providerSchema = z.object({
  name: z.string(),
  preset: z.string().nullable(),
  kind: z.string(),
  base_url: z.string(),
  model: z.string(),
  api_key_env: z.string().nullable(),
  context_window: z.number().nullable().default(null),
  key_source: keySourceSchema,
})

export const channelConfigSchema = z.object({
  enabled: z.boolean(),
  token_name: z.string(),
  token_source: keySourceSchema,
})

export const toolsSchema = z.object({
  groups: z.array(z.string()),
  web: z.object({
    search_providers: z.array(z.string()),
    searxng_url: z.string().nullish(),
    brave_keys: z.array(z.string()),
    tavily_keys: z.array(z.string()),
    max_results: z.number(),
    fetch_max_bytes: z.number(),
    fetch_max_chars: z.number(),
    timeout_secs: z.number(),
  }),
  weather: z.object({ default_location: z.string().nullish() }),
  key_sources: z.record(z.string(), keySourceSchema),
})

/** `[browser] engine`: the browser Sintra drives. */
export const browserEngineSchema = z.enum(["chrome", "firefox"])

export const configSchema = z.object({
  path: z.string(),
  profile: z.string(),
  llm: z.object({ providers: z.array(providerSchema) }),
  agent: z.object({
    max_tool_rounds: z.number(),
    history_messages: z.number(),
    context_budget: z.union([z.literal("auto"), z.number()]),
    context_percent: z.number(),
    default_context_window: z.number(),
    soft_compact_percent: z.number(),
    summary_keep_messages: z.number(),
    active_skills_chars: z.number(),
    persona: z.object({ name: z.string(), personality: z.string(), tone: z.string() }),
  }),
  voice: z.object({
    listen: z.array(z.string()),
    names: z.array(z.string()),
    volume_ceiling: z.number(),
    restore: z.boolean(),
    restore_max_age_minutes: z.number(),
    follow_up_seconds: z.number(),
    follow_up_scope: z.enum(["speaker", "room"]),
    chat_idle_minutes: z.number(),
    barge_in_scope: z.enum(["answered", "anyone"]),
    barge_in_ms: z.number(),
    expressive: z.boolean(),
    expressive_sounds: z.boolean(),
  }),
  music: z.object({ sources: z.array(z.string()) }),
  scheduler: z.object({
    enabled: z.boolean(),
    grace_seconds: z.number(),
    max_jobs_per_person: z.number(),
    timezone: z.string().optional(),
  }),
  memory: z.object({
    enabled: z.boolean(),
    max_facts_per_person: z.number(),
    prompt_budget_chars: z.number(),
    prompt_facts: z.number(),
    auto_remember: z.boolean(),
    shared_context: z.boolean(),
    shared_context_messages: z.number(),
    shared_context_hours: z.number(),
    shared_context_chars: z.number(),
    shared_context_in_groups: z.enum(["never", "owner", "everyone"]),
  }),
  channels: z.object({
    telegram: channelConfigSchema,
    discord: channelConfigSchema,
  }),
  tools: toolsSchema,
  browser: z.object({ engine: browserEngineSchema }),
  /** `[lichess]`, read-only: on or off in sintra.toml, and where its token was found. */
  lichess: channelConfigSchema,
})

const volumeSchema = z.union([
  z.literal("Mute"),
  z.literal("Unmute"),
  z.object({ Step: z.number() }),
  z.object({ Set: z.number() }),
])

const voiceChangeSchema = z.union([
  z.literal("Faster"),
  z.literal("Slower"),
  z.literal("NormalSpeed"),
  z.literal("Reset"),
  z.object({ Use: z.union([z.literal("Female"), z.literal("Male"), z.object({ Named: z.string() })]) }),
])

export const fastIntentSchema = z.union([
  z.literal("Pause"),
  z.literal("Resume"),
  z.literal("Stop"),
  z.literal("Skip"),
  z.literal("NowPlaying"),
  z.object({ Play: z.object({ text: z.string(), source: z.string().nullable() }) }),
  z.object({ Volume: volumeSchema }),
  z.object({ Voice: voiceChangeSchema }),
])

export const parseResultSchema = z.object({
  addressed: z.boolean(),
  text: z.string(),
  fast_intent: fastIntentSchema.nullable(),
})

export type Status = z.infer<typeof statusSchema>
export type ChannelState = z.infer<typeof channelStateSchema>
export type ChannelStatus = z.infer<typeof channelStatusSchema>
export type Provider = z.infer<typeof providerSchema>
export type KeySource = z.infer<typeof keySourceSchema>
export type ConfigView = z.infer<typeof configSchema>
export type FastIntent = z.infer<typeof fastIntentSchema>
export type VolumeChange = z.infer<typeof volumeSchema>
export type VoiceChange = z.infer<typeof voiceChangeSchema>
export type ParseResult = z.infer<typeof parseResultSchema>

export type ChannelId = keyof ConfigView["channels"]
export type ToolsView = ConfigView["tools"]

/** Body of `PUT /api/v1/config`: the view without `path` and the key and token sources. */
export type ProviderInput = Omit<Provider, "key_source">
export type ChannelInput = { enabled: boolean }
export type ToolsInput = Omit<ToolsView, "key_sources">
export type ConfigInput = Omit<ConfigView, "path" | "llm" | "channels" | "tools" | "lichess"> & {
  llm: { providers: ProviderInput[] }
  channels: Record<ChannelId, ChannelInput>
  tools: ToolsInput
}
