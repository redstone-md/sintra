import { z } from "zod"

// Mirrors `/api/v1/schedule` in docs/api.md.

export const JOB_KINDS = ["timer", "alarm", "reminder", "task"] as const
export const JOB_STATES = ["active", "done", "missed", "cancelled"] as const

export const jobSchema = z.object({
  id: z.number(),
  kind: z.enum(JOB_KINDS),
  detail: z.string().nullable(),
  owner: z.string(),
  recipient: z.string(),
  state: z.enum(JOB_STATES),
  next_run: z.string().nullable(),
  last_run: z.string().nullable(),
  created_at: z.string(),
  zone: z.string(),
  repeats: z.boolean(),
  repeat: z.string().nullable(),
  deliver_to: z.string(),
})

export const scheduleSchema = z.object({
  enabled: z.boolean(),
  jobs: z.array(jobSchema),
})

export type Job = z.infer<typeof jobSchema>
export type Schedule = z.infer<typeof scheduleSchema>
