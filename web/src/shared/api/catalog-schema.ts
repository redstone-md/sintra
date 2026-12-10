import { z } from "zod"

// Mirrors `/api/v1/catalog` in docs/api.md.

export const presetSchema = z.object({
  id: z.string(),
  name: z.string(),
  kind: z.string(),
  base_url: z.string(),
  api_key_env: z.string().nullable(),
  models_dev: z.string().nullable(),
  free_tier: z.boolean(),
  local: z.boolean(),
  signup_url: z.string().nullable(),
  default_model: z.string().nullable(),
})

export const presetsSchema = z.object({ presets: z.array(presetSchema) })

export const modelSchema = z.object({
  id: z.string(),
  name: z.string(),
  family: z.string().nullable(),
  tool_call: z.boolean(),
  reasoning: z.boolean(),
  attachment: z.boolean(),
  input: z.array(z.string()),
  output: z.array(z.string()),
  context: z.number().nullable(),
  output_limit: z.number().nullable(),
  cost_input: z.number().nullable(),
  cost_output: z.number().nullable(),
  free: z.boolean(),
  open_weights: z.boolean(),
  status: z.string().nullable(),
  knowledge: z.string().nullable(),
  release_date: z.string().nullable(),
})

export const modelListSchema = z.object({
  source: z.enum(["models.dev", "curated", "none"]),
  fetched_at: z.number().nullable(),
  models: z.array(modelSchema),
})

export type Preset = z.infer<typeof presetSchema>
export type Model = z.infer<typeof modelSchema>
export type ModelList = z.infer<typeof modelListSchema>
