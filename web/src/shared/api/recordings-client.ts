import { HttpClient } from "@/shared/api/http"
import {
  recordingSchema,
  recordingsSchema,
  startedSchema,
  type Recording,
  type Recordings,
} from "@/shared/api/recordings-schema"

const BASE = "/api/v1/recordings"

/** The layer id the gateway uses for the whole mix. */
export const MIX = "mix"

/** `/api/v1/recordings`: stored conversations, their layers and the rooms that can record. */
export class RecordingsClient extends HttpClient {
  list(): Promise<Recordings> {
    return this.request(BASE, recordingsSchema)
  }

  remove(id: string): Promise<Recording> {
    return this.request(`${BASE}/${encodeURIComponent(id)}`, recordingSchema, { method: "DELETE" })
  }

  /** Starts recording a voice room and returns the new recording's id. */
  async start(room: string): Promise<string> {
    const started = await this.request(`${BASE}/rooms/${encodeURIComponent(room)}/start`, startedSchema, {
      method: "POST",
    })
    return started.id
  }

  stop(room: string): Promise<Recording> {
    return this.request(`${BASE}/rooms/${encodeURIComponent(room)}/stop`, recordingSchema, { method: "POST" })
  }

  /** Plays the mix or one layer into a voice room through the music queue; returns the title. */
  async play(id: string, room: string, layer?: string): Promise<string> {
    const started = await this.request(`${BASE}/${encodeURIComponent(id)}/play`, startedSchema, {
      method: "POST",
      body: JSON.stringify({ room, layer }),
    })
    return started.id
  }

  /** One layer's Ogg Opus file; the token rules out a plain `src` URL. */
  audio(id: string, layer: string, download = false): Promise<Blob> {
    return this.blob(
      `${BASE}/${encodeURIComponent(id)}/audio/${encodeURIComponent(layer)}${download ? "?download=1" : ""}`,
    )
  }

  /** One byte per `peak_ms` of the layer, 0 silent to 255 full scale. */
  async peaks(id: string, layer: string): Promise<Uint8Array> {
    const blob = await this.blob(`${BASE}/${encodeURIComponent(id)}/peaks/${encodeURIComponent(layer)}`)
    return new Uint8Array(await blob.arrayBuffer())
  }

  private async blob(path: string): Promise<Blob> {
    const response = await this.send(path, {})
    if (!response.ok) throw await this.failure(response)
    return response.blob()
  }
}
