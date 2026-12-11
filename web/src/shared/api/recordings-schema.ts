import { z } from "zod"

// Mirrors /api/v1/recordings in crates/sintra-gateway/src/domain/recordings.rs
// and the manifest in crates/sintra-recording/src/domain/manifest.rs.

export const layerKindSchema = z.enum(["speaker", "sintra", "music", "effects"])

const fileSchema = z.object({
  file: z.string(),
  peaks: z.string(),
  bytes: z.number(),
})

export const layerSchema = fileSchema.extend({
  id: z.string(),
  kind: layerKindSchema,
  label: z.string(),
  user: z.string().optional(),
  person: z.string().optional(),
  voiced_ms: z.number(),
})

export const markerSchema = z.object({
  at_ms: z.number(),
  kind: z.enum(["turn", "interruption"]),
  layer: z.string(),
})

export const recordingSchema = z.object({
  id: z.string(),
  status: z.enum(["recording", "complete", "interrupted"]),
  room: z.object({ guild: z.string(), channel: z.string(), name: z.string() }),
  started_by: z.string().optional(),
  started_at: z.string(),
  ended_at: z.string().optional(),
  stop_reason: z.string().optional(),
  duration_ms: z.number(),
  peak_ms: z.number(),
  mix: fileSchema,
  layers: z.array(layerSchema),
  markers: z.array(markerSchema),
  dropped_frames: z.number(),
})

export const roomSchema = z.object({
  key: z.string(),
  guild: z.string(),
  channel: z.string(),
  people: z.number(),
  recording: z.string().optional(),
})

export const recordingsSchema = z.object({
  dir: z.string(),
  max_minutes: z.number(),
  keep_days: z.number(),
  max_total_mb: z.number(),
  used_bytes: z.number(),
  rooms: z.array(roomSchema),
  recordings: z.array(recordingSchema),
})

export const startedSchema = z.object({ id: z.string() })

export type LayerKind = z.infer<typeof layerKindSchema>
export type Layer = z.infer<typeof layerSchema>
export type Recording = z.infer<typeof recordingSchema>
export type RecordingRoom = z.infer<typeof roomSchema>
export type Recordings = z.infer<typeof recordingsSchema>
