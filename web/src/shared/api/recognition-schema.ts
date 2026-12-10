import { z } from "zod"

import { keySourceSchema } from "@/shared/api/schema"

// Mirrors `/api/v1/speech/recognition` in crates/sintra-gateway/src/domain/recognition.rs.

export const FINAL_RECOGNIZERS = ["local", "nvidia"] as const
export const CLOUD_LANGUAGES = ["locale", "multi"] as const

export const recognitionSchema = z.object({
  final_recognizer: z.enum(FINAL_RECOGNIZERS),
  language: z.enum(CLOUD_LANGUAGES),
  timeout_ms: z.number(),
  endpoint: z.string(),
  key_name: z.string(),
  key_source: keySourceSchema,
})

export type Recognition = z.infer<typeof recognitionSchema>
export type RecognitionSettings = Pick<Recognition, "final_recognizer" | "language" | "timeout_ms">

/** Time limits the gateway accepts, in ms. */
export const MIN_TIMEOUT_MS = 300
export const MAX_TIMEOUT_MS = 15000
