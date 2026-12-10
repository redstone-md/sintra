import type { McpServerConfig, ToolRisk } from "@/shared/api/extensions-schema"

/** The server form: lists and maps edited as text, one entry per line. */
export type ServerDraft = {
  name: string
  enabled: boolean
  transport: "stdio" | "http"
  command: string
  args: string
  env: string
  envFile: string
  url: string
  headers: string
  hidden: boolean
  deferred: boolean
  timeout: number
  capability: string
  risk: ToolRisk
  /** Kept as loaded: tool switches are edited on the server card. */
  rest: Pick<McpServerConfig, "tools" | "max_output_chars">
}

export const SERVER_NAME = /^[a-z0-9]+(-[a-z0-9]+)*$/
export const RISKS: ToolRisk[] = ["read", "act", "sensitive", "exfil"]

export function newDraft(): ServerDraft {
  return {
    name: "",
    enabled: true,
    transport: "stdio",
    command: "",
    args: "",
    env: "",
    envFile: "",
    url: "",
    headers: "",
    hidden: false,
    deferred: false,
    timeout: 30,
    capability: "",
    risk: "act",
    rest: { max_output_chars: 6000 },
  }
}

export function toDraft(config: McpServerConfig): ServerDraft {
  return {
    name: config.name,
    enabled: config.enabled,
    transport: config.url ? "http" : "stdio",
    command: config.command ?? "",
    args: (config.args ?? []).join("\n"),
    env: formatPairs(config.env),
    envFile: config.env_file ?? "",
    url: config.url ?? "",
    headers: formatPairs(config.headers),
    hidden: config.hidden ?? false,
    deferred: config.deferred ?? false,
    timeout: config.timeout_secs,
    capability: config.capability ?? "",
    risk: config.risk,
    rest: { tools: config.tools, max_output_chars: config.max_output_chars },
  }
}

export function toConfig(draft: ServerDraft): McpServerConfig {
  const stdio = draft.transport === "stdio"
  const optional = (value: string) => value.trim() || undefined
  return {
    name: draft.name.trim(),
    enabled: draft.enabled,
    command: stdio ? optional(draft.command) : undefined,
    args: stdio ? lines(draft.args) : undefined,
    env: stdio ? parsePairs(draft.env) : undefined,
    env_file: stdio ? optional(draft.envFile) : undefined,
    url: stdio ? undefined : optional(draft.url),
    headers: stdio ? undefined : parsePairs(draft.headers),
    hidden: draft.hidden,
    deferred: draft.deferred,
    timeout_secs: draft.timeout,
    capability: optional(draft.capability),
    risk: draft.risk,
    ...draft.rest,
  }
}

/** Secret names referenced as ${NAME} in the environment and headers. */
export function secretRefs(draft: ServerDraft): string[] {
  const text = draft.transport === "stdio" ? draft.env : draft.headers
  return [...new Set([...text.matchAll(/\$\{([A-Z][A-Z0-9_]{1,63})\}/g)].map((m) => m[1]))]
}

function lines(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean)
}

function parsePairs(text: string): Record<string, string> {
  const pairs: Record<string, string> = {}
  for (const line of lines(text)) {
    const at = line.indexOf("=")
    if (at > 0) pairs[line.slice(0, at).trim()] = line.slice(at + 1).trim()
  }
  return pairs
}

function formatPairs(pairs: Record<string, string> | undefined): string {
  return Object.entries(pairs ?? {})
    .map(([key, value]) => `${key}=${value}`)
    .join("\n")
}
