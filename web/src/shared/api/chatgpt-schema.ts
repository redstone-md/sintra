import { z } from "zod"

// Mirrors `/api/v1/auth/chatgpt` in docs/api.md. Tokens never reach the browser.

export const chatgptAccountSchema = z.object({
  email: z.string().nullable(),
  plan: z.string().nullable(),
  expires_at: z.number(),
})

export const chatgptStatusSchema = z.object({
  account: chatgptAccountSchema.nullable(),
  pending: z.boolean(),
})

export const deviceStartSchema = z.object({
  verification_url: z.string(),
  user_code: z.string(),
  interval_secs: z.number(),
  expires_in_secs: z.number(),
})

export const devicePollSchema = z.object({
  state: z.enum(["idle", "pending", "signed_in", "expired"]),
  account: chatgptAccountSchema.nullable(),
})

export type ChatgptAccount = z.infer<typeof chatgptAccountSchema>
export type ChatgptStatus = z.infer<typeof chatgptStatusSchema>
export type DeviceStart = z.infer<typeof deviceStartSchema>
export type DevicePoll = z.infer<typeof devicePollSchema>
