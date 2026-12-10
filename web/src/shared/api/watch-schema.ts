import { z } from "zod"

// Mirrors `/api/v1/watches` in docs/api.md.

export const WATCH_STATES = ["active", "expired", "failed", "cancelled"] as const

export const watchSchema = z.object({
  id: z.number(),
  label: z.string(),
  url: z.string(),
  tab: z.string().nullable(),
  extract: z.enum(["text", "json", "css", "regex"]),
  path: z.string().nullable(),
  headers: z.array(z.string()),
  instruction: z.string(),
  owner: z.string(),
  channel: z.string().nullable(),
  voice: z.boolean(),
  state: z.enum(WATCH_STATES),
  every_seconds: z.number(),
  created_at: z.string(),
  expires_at: z.string(),
  last_check: z.string().nullable(),
  last_change: z.string().nullable(),
  changes: z.number(),
  failures: z.number(),
  last_error: z.string().nullable(),
})

export const watchesSchema = z.object({
  enabled: z.boolean(),
  watches: z.array(watchSchema),
})

export type Watch = z.infer<typeof watchSchema>
export type Watches = z.infer<typeof watchesSchema>
