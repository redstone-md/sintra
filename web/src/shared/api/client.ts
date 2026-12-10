import { z } from "zod"
import { ApiError } from "@/shared/api/api-error"
import { chatReplySchema, providerTestSchema, type ChatReply, type ProviderTest } from "@/shared/api/agent-schema"
import { modelListSchema, presetsSchema, type ModelList, type Preset } from "@/shared/api/catalog-schema"
import {
  chatgptStatusSchema,
  devicePollSchema,
  deviceStartSchema,
  type ChatgptStatus,
  type DevicePoll,
  type DeviceStart,
} from "@/shared/api/chatgpt-schema"
import { voicesSchema, type VoiceSettings, type Voices } from "@/shared/api/voices-schema"
import { jobSchema, scheduleSchema, type Job, type Schedule } from "@/shared/api/schedule-schema"
import { watchSchema, watchesSchema, type Watch, type Watches } from "@/shared/api/watch-schema"
import {
  factSchema,
  peopleSchema,
  personMemorySchema,
  profileSchema,
  type Fact,
  type MemoryProfile,
  type People,
  type PersonMemory,
} from "@/shared/api/memory-schema"
import {
  installSchema,
  mcpSchema,
  probeSchema,
  skillSchema,
  activeSkillsSchema,
  type Install,
  type McpServerConfig,
  type McpView,
  type Probe,
  type Skill,
  type ActiveSkills,
} from "@/shared/api/extensions-schema"
import {
  configSchema,
  parseResultSchema,
  statusSchema,
  type ConfigInput,
  type ConfigView,
  type ParseResult,
  type ProviderInput,
  type Status,
} from "@/shared/api/schema"

// 204 responses carry no body; `request` reads it as null.
const noContent = z.null().transform((): void => undefined)

export { ApiError }

/** Typed client for the Sintra gateway (`sintra serve`). */
export class GatewayClient {
  private readonly token: string
  private readonly baseUrl: string

  constructor(token: string, baseUrl = "") {
    this.token = token
    this.baseUrl = baseUrl
  }

  /** Gateway status; `signal` cancels the request. */
  status(signal?: AbortSignal): Promise<Status> {
    return this.request("/api/v1/status", statusSchema, { signal })
  }

  config(): Promise<ConfigView> {
    return this.request("/api/v1/config", configSchema)
  }

  saveConfig(config: ConfigInput): Promise<ConfigView> {
    return this.request("/api/v1/config", configSchema, { method: "PUT", body: JSON.stringify(config) })
  }

  setSecret(name: string, value: string): Promise<void> {
    return this.request(`/api/v1/secrets/${encodeURIComponent(name)}`, noContent, {
      method: "PUT",
      body: JSON.stringify({ value }),
    })
  }

  deleteSecret(name: string): Promise<void> {
    return this.request(`/api/v1/secrets/${encodeURIComponent(name)}`, noContent, { method: "DELETE" })
  }

  async presets(): Promise<Preset[]> {
    return (await this.request("/api/v1/catalog/presets", presetsSchema)).presets
  }

  models(preset: string): Promise<ModelList> {
    return this.request(`/api/v1/catalog/presets/${encodeURIComponent(preset)}/models`, modelListSchema)
  }

  chat(message: string, session: string | null): Promise<ChatReply> {
    return this.request("/api/v1/chat", chatReplySchema, {
      method: "POST",
      body: JSON.stringify(session ? { session, message } : { message }),
    })
  }

  resetChat(session: string): Promise<void> {
    return this.request(`/api/v1/chat/${encodeURIComponent(session)}`, noContent, { method: "DELETE" })
  }

  testProvider(provider: ProviderInput): Promise<ProviderTest> {
    return this.request("/api/v1/providers/test", providerTestSchema, {
      method: "POST",
      body: JSON.stringify(provider),
    })
  }

  chatgptStatus(): Promise<ChatgptStatus> {
    return this.request("/api/v1/auth/chatgpt", chatgptStatusSchema)
  }

  /** Starts a device-code sign-in; the gateway keeps polling state. */
  startChatgptLogin(): Promise<DeviceStart> {
    return this.request("/api/v1/auth/chatgpt/device", deviceStartSchema, { method: "POST" })
  }

  pollChatgptLogin(): Promise<DevicePoll> {
    return this.request("/api/v1/auth/chatgpt/device", devicePollSchema)
  }

  signOutChatgpt(): Promise<void> {
    return this.request("/api/v1/auth/chatgpt", noContent, { method: "DELETE" })
  }

  parse(phrase: string): Promise<ParseResult> {
    return this.request("/api/v1/parse", parseResultSchema, {
      method: "POST",
      body: JSON.stringify({ phrase }),
    })
  }

  voices(): Promise<Voices> {
    return this.request("/api/v1/speech/voices", voicesSchema)
  }

  saveVoiceSettings(settings: VoiceSettings): Promise<Voices> {
    return this.request("/api/v1/speech/voices/settings", voicesSchema, {
      method: "PUT",
      body: JSON.stringify(settings),
    })
  }

  /** Starts a background download; progress shows in `voices()`. */
  downloadVoice(name: string): Promise<void> {
    return this.request(`/api/v1/speech/voices/${encodeURIComponent(name)}/download`, noContent, {
      method: "POST",
    })
  }

  /** The voice saying a sample sentence, as a WAV file. */
  async previewVoice(name: string, rate: number): Promise<Blob> {
    const path = `/api/v1/speech/voices/${encodeURIComponent(name)}/preview?rate=${rate}`
    const response = await this.send(path, {})
    if (!response.ok) throw await this.failure(response)
    return response.blob()
  }

  /** Scheduled timers, alarms, reminders and agent tasks of everyone. */
  schedule(): Promise<Schedule> {
    return this.request("/api/v1/schedule", scheduleSchema)
  }

  /** Cancels one scheduled job and returns it as it is now. */
  cancelJob(id: number): Promise<Job> {
    return this.request(`/api/v1/schedule/${id}`, jobSchema, { method: "DELETE" })
  }

  /** Watches the agent set on web pages, of everyone. */
  watches(): Promise<Watches> {
    return this.request("/api/v1/watches", watchesSchema)
  }

  /** Stops one watch and returns it as it is now. */
  cancelWatch(id: number): Promise<Watch> {
    return this.request(`/api/v1/watches/${id}`, watchSchema, { method: "DELETE" })
  }

  /** People from acl.toml and anyone with stored memory. */
  memoryPeople(): Promise<People> {
    return this.request("/api/v1/memory/people", peopleSchema)
  }

  /** One person's profile and facts. */
  personMemory(id: string): Promise<PersonMemory> {
    return this.request(`/api/v1/memory/people/${encodeURIComponent(id)}`, personMemorySchema)
  }

  saveProfile(id: string, profile: MemoryProfile): Promise<MemoryProfile> {
    return this.request(`/api/v1/memory/people/${encodeURIComponent(id)}/profile`, profileSchema, {
      method: "PUT",
      body: JSON.stringify(profile),
    })
  }

  /** Adds a fact as the owner entered it and returns the person's memory. */
  addFact(id: string, text: string, key: string | null): Promise<PersonMemory> {
    return this.request(`/api/v1/memory/people/${encodeURIComponent(id)}/facts`, personMemorySchema, {
      method: "POST",
      body: JSON.stringify({ text, key }),
    })
  }

  pinFact(id: string, fact: number, pinned: boolean): Promise<Fact> {
    return this.request(`/api/v1/memory/people/${encodeURIComponent(id)}/facts/${fact}`, factSchema, {
      method: "PUT",
      body: JSON.stringify({ pinned }),
    })
  }

  forgetFact(id: string, fact: number): Promise<void> {
    return this.request(`/api/v1/memory/people/${encodeURIComponent(id)}/facts/${fact}`, noContent, {
      method: "DELETE",
    })
  }

  mcp(): Promise<McpView> {
    return this.request("/api/v1/mcp", mcpSchema)
  }

  /** Adds or replaces server `name`; a different `config.name` renames it. */
  saveMcpServer(name: string, config: McpServerConfig): Promise<McpView> {
    return this.request(`/api/v1/mcp/servers/${encodeURIComponent(name)}`, mcpSchema, {
      method: "PUT",
      body: JSON.stringify(config),
    })
  }

  removeMcpServer(name: string): Promise<void> {
    return this.request(`/api/v1/mcp/servers/${encodeURIComponent(name)}`, noContent, { method: "DELETE" })
  }

  testMcpServer(config: McpServerConfig): Promise<Probe> {
    return this.request("/api/v1/mcp/test", probeSchema, { method: "POST", body: JSON.stringify(config) })
  }

  skills(): Promise<Skill[]> {
    return this.request("/api/v1/skills", z.array(skillSchema))
  }

  /** Without `sha256` only previews; with the previewed hash, installs. */
  installSkill(source: string, sha256?: string): Promise<Install> {
    return this.request("/api/v1/skills/install", installSchema, {
      method: "POST",
      body: JSON.stringify(sha256 ? { source, sha256 } : { source }),
    })
  }

  removeSkill(name: string): Promise<void> {
    return this.request(`/api/v1/skills/${encodeURIComponent(name)}`, noContent, { method: "DELETE" })
  }

  /** Skills switched on, by conversation. */
  activeSkills(): Promise<ActiveSkills> {
    return this.request("/api/v1/skills/active", activeSkillsSchema)
  }

  /** Switches `name` off in `conversation`; every skill there without a name. */
  deactivateSkill(conversation: string, name?: string): Promise<ActiveSkills> {
    const body = JSON.stringify(name ? { conversation, name } : { conversation })
    return this.request("/api/v1/skills/active/deactivate", activeSkillsSchema, { method: "POST", body })
  }

  private async send(path: string, init: RequestInit): Promise<Response> {
    try {
      return await fetch(this.baseUrl + path, {
        ...init,
        headers: {
          Authorization: `Bearer ${this.token}`,
          "Content-Type": "application/json",
        },
      })
    } catch {
      throw new ApiError(0, "network")
    }
  }

  private async failure(response: Response): Promise<ApiError> {
    const body: unknown = await response.json().catch(() => null)
    const message = body && typeof body === "object" && "error" in body ? String(body.error) : response.statusText
    return new ApiError(response.status, message)
  }

  private async request<T>(path: string, schema: z.ZodType<T>, init: RequestInit = {}): Promise<T> {
    const response = await this.send(path, init)
    if (!response.ok) throw await this.failure(response)
    const body: unknown = await response.json().catch(() => null)
    const parsed = schema.safeParse(body)
    if (!parsed.success) {
      throw new ApiError(response.status, "unexpected response shape")
    }
    return parsed.data
  }
}
