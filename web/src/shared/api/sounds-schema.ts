import { z } from "zod"

// Mirrors /api/v1/sounds in crates/sintra-gateway/src/domain/sounds.rs.

export const soundSourceSchema = z.enum(["local", "upload", "myinstants", "freesound", "link"])

export const soundSchema = z.object({
  id: z.string(),
  name: z.string(),
  aliases: z.array(z.string()).default([]),
  tags: z.array(z.string()).default([]),
  file: z.string(),
  source: soundSourceSchema,
  url: z.string().optional(),
  licence: z.string().optional(),
  attribution: z.string().optional(),
  duration_ms: z.number(),
  loudness_db: z.number().optional(),
  trimmed: z.boolean().default(false),
  added: z.string().optional(),
})

export const soundsSchema = z.object({
  dir: z.string(),
  max_seconds: z.number(),
  freesound: z.boolean(),
  sounds: z.array(soundSchema),
})

export const candidateSchema = z.object({
  source: soundSourceSchema,
  title: z.string(),
  audio_url: z.string(),
  page_url: z.string().optional(),
  licence: z.string().optional(),
  attribution: z.string().optional(),
  duration_ms: z.number().optional(),
})

export const soundSearchSchema = z.object({
  soundpad: z.array(soundSchema),
  internet: z.array(candidateSchema),
})

export const seedReportSchema = z.object({
  added: z.array(z.string()),
  kept: z.array(z.string()),
  failed: z.array(z.tuple([z.string(), z.string()])),
})

export type Sound = z.infer<typeof soundSchema>
export type Sounds = z.infer<typeof soundsSchema>
export type Candidate = z.infer<typeof candidateSchema>
export type SoundSearch = z.infer<typeof soundSearchSchema>
export type SeedReport = z.infer<typeof seedReportSchema>

/** What `POST /sounds/fetch` takes: exactly one of candidate, url or query. */
export type SoundFetch = ({ candidate: Candidate } | { url: string } | { query: string }) & {
  name?: string
  aliases?: string[]
  start_seconds?: number
}

export type SoundChange = {
  name?: string
  aliases?: string[]
  tags?: string[]
}
