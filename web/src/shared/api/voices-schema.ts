import { z } from "zod"

// Mirrors `/api/v1/speech/voices` in crates/sintra-gateway/src/domain/voices.rs.

export const downloadSchema = z.discriminatedUnion("state", [
  z.object({ state: z.literal("idle") }),
  z.object({ state: z.literal("running"), progress: z.number() }),
  z.object({ state: z.literal("failed"), error: z.string() }),
])

export const voiceSchema = z.object({
  name: z.string(),
  locale: z.enum(["ru", "en"]),
  speaker: z.string(),
  region: z.string(),
  gender: z.enum(["female", "male"]),
  quality: z.enum(["low", "medium", "high"]),
  size: z.number(),
  licence: z.string(),
  commercial: z.boolean(),
  installed: z.boolean(),
  default: z.boolean(),
  download: downloadSchema,
})

const localeModelsSchema = z.object({ ru: z.string().optional(), en: z.string().optional() })

export const voicesSchema = z.object({
  models_dir: z.string(),
  defaults: localeModelsSchema,
  rate: z.number(),
  voices: z.array(voiceSchema),
})

export type Voice = z.infer<typeof voiceSchema>
export type Voices = z.infer<typeof voicesSchema>
export type VoiceSettings = { defaults: z.infer<typeof localeModelsSchema>; rate: number }

/** Speaking rates the gateway accepts, in percent. */
export const MIN_RATE = 50
export const MAX_RATE = 200
