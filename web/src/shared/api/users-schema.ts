import { z } from "zod"

// Mirrors `/api/v1/users` in crates/sintra-gateway/src/domain/users.rs.

export const LOCALES = ["ru", "en"] as const
export const ASSURANCES = ["room", "voiceprint", "account"] as const
export const CONFIRMS = ["none", "inline", "owner"] as const
export const OWNER_ROLE = "owner"

export const personSchema = z.object({
  id: z.string(),
  name: z.string().nullish(),
  roles: z.array(z.string()),
  locale: z.enum(LOCALES).nullish(),
  timezone: z.string().nullish(),
  accounts: z.array(z.string()),
})

export const guestsSchema = z.object({ roles: z.array(z.string()) })

export const unknownSchema = z.object({
  account: z.string(),
  channel: z.string(),
  name: z.string(),
  first_seen: z.string(),
  last_seen: z.string(),
  messages: z.number(),
})

export const usersSchema = z.object({
  path: z.string(),
  exists: z.boolean(),
  people: z.array(personSchema),
  guests: guestsSchema.nullable(),
  roles: z.array(z.string()),
  unknown: z.array(unknownSchema),
})

export const ruleSchema = z.object({
  roles: z.array(z.string()),
  allow: z.array(z.string()),
  min_assurance: z.enum(ASSURANCES),
  confirm: z.enum(CONFIRMS),
  max_audience: z.number().nullish(),
})

export const rolesSchema = z.object({
  rules: z.array(ruleSchema),
  roles: z.array(
    z.object({
      name: z.string(),
      people: z.array(z.string()),
      guests: z.boolean(),
      access: z.array(z.object({ capability: z.string(), decision: z.enum(["allow", "confirm", "deny"]) })),
    }),
  ),
  capabilities: z.array(z.object({ name: z.string(), capability: z.string() })),
})

export type Person = z.infer<typeof personSchema>
export type Guests = z.infer<typeof guestsSchema>
export type UnknownAccount = z.infer<typeof unknownSchema>
export type Users = z.infer<typeof usersSchema>
export type Rule = z.infer<typeof ruleSchema>
export type Roles = z.infer<typeof rolesSchema>
export type RoleView = Roles["roles"][number]
