import { z } from "zod"

import { browserEngineSchema } from "@/shared/api/schema"

// Mirrors `/api/v1/browser` in docs/api.md.

export const browserTabSchema = z.object({
  id: z.string(),
  owner: z.string(),
  title: z.string(),
  url: z.string(),
  idle_seconds: z.number(),
})

export const browserSchema = z.object({
  enabled: z.boolean(),
  engine: browserEngineSchema,
  running: z.boolean(),
  headless: z.boolean(),
  max_tabs: z.number(),
  tabs: z.array(browserTabSchema),
})

/** What the owner does in the live view; click coordinates are fractions of the frame. */
export type LiveInput =
  | { kind: "click"; x: number; y: number }
  | { kind: "type"; text: string }
  | { kind: "key"; key: string }
  | { kind: "scroll"; dy: number }

export type BrowserTab = z.infer<typeof browserTabSchema>
export type BrowserState = z.infer<typeof browserSchema>
