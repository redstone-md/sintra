import { HttpClient, noContent } from "@/shared/api/http"
import { browserSchema, type BrowserState, type LiveInput } from "@/shared/api/browser-schema"

/** `/api/v1/browser`: the built-in browser's tabs and their live view. */
export class BrowserClient extends HttpClient {
  view(): Promise<BrowserState> {
    return this.request("/api/v1/browser", browserSchema)
  }

  /** Opens a page in a new dashboard tab and returns the browser as it is now. */
  open(url: string): Promise<BrowserState> {
    return this.request("/api/v1/browser/tabs", browserSchema, { method: "POST", body: JSON.stringify({ url }) })
  }

  close(id: string): Promise<void> {
    return this.request(`/api/v1/browser/tabs/${encodeURIComponent(id)}`, noContent, { method: "DELETE" })
  }

  /** The tab's viewport as a JPEG. */
  async screenshot(id: string, signal?: AbortSignal): Promise<Blob> {
    const response = await this.send(`/api/v1/browser/tabs/${encodeURIComponent(id)}/screenshot`, { signal })
    if (!response.ok) throw await this.failure(response)
    return response.blob()
  }

  input(id: string, input: LiveInput): Promise<void> {
    return this.request(`/api/v1/browser/tabs/${encodeURIComponent(id)}/input`, noContent, {
      method: "POST",
      body: JSON.stringify(input),
    })
  }
}
