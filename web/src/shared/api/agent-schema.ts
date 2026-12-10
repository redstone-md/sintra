import { z } from "zod"

/** Contract of `POST /api/v1/chat` and `POST /api/v1/providers/test` (docs/api.md). */

export const stepStatusSchema = z.enum(["ok", "error", "denied", "needs_confirmation"])

export const chatStepSchema = z.object({
  tool: z.string(),
  arguments: z.unknown(),
  output: z.string(),
  status: stepStatusSchema,
})

export const chatReplySchema = z.object({
  session: z.string(),
  reply: z.string(),
  provider: z.string(),
  model: z.string(),
  usage: z.object({ input_tokens: z.number(), output_tokens: z.number() }).nullable(),
  steps: z.array(chatStepSchema),
  elapsed_ms: z.number(),
})

export const providerErrorKindSchema = z.enum([
  "rate_limited",
  "unavailable",
  "misconfigured",
  "billing",
  "context_overflow",
  "rejected",
])

export const providerTestSchema = z.object({
  ok: z.boolean(),
  latency_ms: z.number(),
  reply: z.string().nullable(),
  error: z.object({ kind: providerErrorKindSchema, message: z.string() }).nullable(),
})

export type StepStatus = z.infer<typeof stepStatusSchema>
export type ChatStep = z.infer<typeof chatStepSchema>
export type ChatReply = z.infer<typeof chatReplySchema>
export type ProviderTest = z.infer<typeof providerTestSchema>
