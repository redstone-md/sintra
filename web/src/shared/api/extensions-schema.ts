import { z } from "zod"
import { keySourceSchema } from "@/shared/api/schema"

// Mirrors /api/v1/mcp and /api/v1/skills in crates/sintra-gateway/src/domain/extensions.rs.

export const toolRiskSchema = z.enum(["read", "act", "sensitive", "exfil"])

export const mcpToolConfigSchema = z.object({
  enabled: z.boolean().optional(),
  capability: z.string().optional(),
  risk: toolRiskSchema.optional(),
})

export const mcpServerConfigSchema = z.object({
  name: z.string(),
  enabled: z.boolean(),
  command: z.string().optional(),
  args: z.array(z.string()).optional(),
  env: z.record(z.string(), z.string()).optional(),
  env_file: z.string().optional(),
  url: z.string().optional(),
  headers: z.record(z.string(), z.string()).optional(),
  hidden: z.boolean().optional(),
  deferred: z.boolean().optional(),
  timeout_secs: z.number(),
  max_output_chars: z.number(),
  capability: z.string().optional(),
  risk: toolRiskSchema,
  tools: z.record(z.string(), mcpToolConfigSchema).optional(),
})

export const mcpStateSchema = z.enum(["disabled", "idle", "connecting", "connected", "error"])

export const mcpStatusSchema = z.object({
  name: z.string(),
  transport: z.enum(["stdio", "http"]),
  state: mcpStateSchema,
  hidden: z.boolean(),
  deferred: z.boolean(),
  tools: z.number(),
  last_error: z.string().nullable(),
  retry_in_secs: z.number().nullable(),
})

export const mcpToolSchema = z.object({
  name: z.string(),
  original: z.string(),
  description: z.string(),
  enabled: z.boolean(),
  capability: z.string(),
  risk: toolRiskSchema,
})

export const mcpServerSchema = z.object({
  config: mcpServerConfigSchema,
  status: mcpStatusSchema,
  tools: z.array(mcpToolSchema),
  secrets: z.array(z.object({ name: z.string(), source: keySourceSchema })),
})

export const mcpSchema = z.object({
  promote_turns: z.number(),
  search_results: z.number(),
  servers: z.array(mcpServerSchema),
})

export const probeSchema = z.object({
  ok: z.boolean(),
  elapsed_ms: z.number(),
  tools: z.array(mcpToolSchema),
  error: z.string().nullable(),
})

export const skillSchema = z.object({
  name: z.string(),
  description: z.string(),
  tier: z.enum(["workspace", "user", "builtin"]),
  source: z.string().nullable(),
  lock: z.enum(["unlocked", "verified", "modified"]),
  enabled: z.boolean(),
  editable: z.boolean(),
})

export const skillDetailSchema = skillSchema.extend({ body: z.string() })

/** What the editor sends to create or save a workspace skill. */
export type SkillDraft = { name: string; description: string; body: string; enabled: boolean }

export const activeSkillsSchema = z.array(z.object({ conversation: z.string(), skills: z.array(z.string()) }))

export const installSchema = z.object({
  preview: z.object({
    name: z.string(),
    description: z.string(),
    source: z.string(),
    files: z.number(),
    bytes: z.number(),
    sha256: z.string(),
    replaces: z.boolean(),
  }),
  installed: z.boolean(),
})

export type ToolRisk = z.infer<typeof toolRiskSchema>
export type McpServerConfig = z.infer<typeof mcpServerConfigSchema>
export type McpState = z.infer<typeof mcpStateSchema>
export type McpStatus = z.infer<typeof mcpStatusSchema>
export type McpTool = z.infer<typeof mcpToolSchema>
export type McpServer = z.infer<typeof mcpServerSchema>
export type McpView = z.infer<typeof mcpSchema>
export type Probe = z.infer<typeof probeSchema>
export type Skill = z.infer<typeof skillSchema>
export type SkillDetail = z.infer<typeof skillDetailSchema>
export type Install = z.infer<typeof installSchema>
export type ActiveSkills = z.infer<typeof activeSkillsSchema>
