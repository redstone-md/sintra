import { HttpClient } from "@/shared/api/http"
import {
  seedReportSchema,
  soundSchema,
  soundSearchSchema,
  soundsSchema,
  type SeedReport,
  type Sound,
  type SoundChange,
  type SoundFetch,
  type SoundSearch,
  type Sounds,
} from "@/shared/api/sounds-schema"

const BASE = "/api/v1/sounds"

/** The soundpad calls; GatewayClient inherits them to keep client.ts under the size limit. */
export class SoundsClient extends HttpClient {
  sounds(): Promise<Sounds> {
    return this.request(BASE, soundsSchema)
  }

  /** Local matches and internet results that are not stored yet. */
  searchSounds(query: string): Promise<SoundSearch> {
    return this.request(`${BASE}/search?q=${encodeURIComponent(query)}`, soundSearchSchema)
  }

  /** Downloads a search result, a link or the best match of a query into the soundpad. */
  fetchSound(body: SoundFetch): Promise<Sound> {
    return this.request(`${BASE}/fetch`, soundSchema, {
      method: "POST",
      body: JSON.stringify(body),
    })
  }

  /** Downloads the starter meme pack. */
  seedSounds(): Promise<SeedReport> {
    return this.request(`${BASE}/seed`, seedReportSchema, { method: "POST" })
  }

  uploadSound(name: string, file: File): Promise<Sound> {
    const ext = file.name.split(".").pop()?.toLowerCase() ?? ""
    const query = `name=${encodeURIComponent(name)}&ext=${encodeURIComponent(ext)}`
    return this.request(`${BASE}/upload?${query}`, soundSchema, {
      method: "POST",
      body: file,
      headers: { "Content-Type": file.type || "application/octet-stream" },
    })
  }

  updateSound(id: string, change: SoundChange): Promise<Sound> {
    return this.request(`${BASE}/${encodeURIComponent(id)}`, soundSchema, {
      method: "PUT",
      body: JSON.stringify(change),
    })
  }

  deleteSound(id: string): Promise<Sound> {
    return this.request(`${BASE}/${encodeURIComponent(id)}`, soundSchema, {
      method: "DELETE",
    })
  }

  /** The stored file, for an `<audio>` element; the token rules out a plain `src` URL. */
  async soundAudio(id: string): Promise<Blob> {
    const response = await this.send(`${BASE}/${encodeURIComponent(id)}/audio`, {})
    if (!response.ok) throw await this.failure(response)
    return response.blob()
  }
}
