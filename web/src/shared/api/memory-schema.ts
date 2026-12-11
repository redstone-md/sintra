import { z } from "zod"

// Mirrors `/api/v1/memory` in docs/api.md.

export const ADDRESS_FORMS = ["informal", "formal"] as const
export const REPLY_LENGTHS = ["short", "normal", "detailed"] as const
export const LANGUAGES = ["ru", "en"] as const

export const profileSchema = z.object({
  home_city: z.string().nullable(),
  timezone: z.string().nullable(),
  call_me: z.string().nullable(),
  address: z.enum(ADDRESS_FORMS).nullable(),
  language: z.enum(LANGUAGES).nullable(),
  tone: z.string().nullable(),
  length: z.enum(REPLY_LENGTHS).nullable(),
})

export const factSchema = z.object({
  id: z.number(),
  key: z.string().nullable(),
  text: z.string(),
  source: z.enum(["explicit", "inferred"]),
  pinned: z.boolean(),
  created_at: z.number(),
  updated_at: z.number(),
})

export const peopleSchema = z.object({
  enabled: z.boolean(),
  people: z.array(
    z.object({ id: z.string(), name: z.string().nullish(), facts: z.number(), has_profile: z.boolean(), listed: z.boolean() }),
  ),
})

export const personMemorySchema = z.object({
  id: z.string(),
  profile: profileSchema,
  acl_timezone: z.string().nullable(),
  facts: z.array(factSchema),
})

export type MemoryProfile = z.infer<typeof profileSchema>
export type Fact = z.infer<typeof factSchema>
export type People = z.infer<typeof peopleSchema>
export type PersonMemory = z.infer<typeof personMemorySchema>
