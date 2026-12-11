import { HttpClient } from "@/shared/api/http"
import { seriesResponseSchema, type MetricsWindow, type SeriesResponse } from "@/features/metrics/api/metrics-schema"

function query(names: readonly string[], window: MetricsWindow): string {
  const params = new URLSearchParams({ window })
  if (names.length > 0) params.set("names", names.join(","))
  return params.toString()
}

/** `/api/v1/metrics`: series for the backfill and the live stream. */
export class MetricsClient extends HttpClient {
  series(names: readonly string[], window: MetricsWindow, signal?: AbortSignal): Promise<SeriesResponse> {
    return this.request(`/api/v1/metrics/series?${query(names, window)}`, seriesResponseSchema, { signal })
  }

  /**
   * Opens the server-sent event stream. Read with fetch rather than
   * EventSource, which cannot send the bearer token.
   */
  async stream(names: readonly string[], window: MetricsWindow, signal: AbortSignal): Promise<Response> {
    const response = await this.send(`/api/v1/metrics/stream?${query(names, window)}`, {
      signal,
      headers: { Accept: "text/event-stream" },
    })
    if (!response.ok || !response.body) throw await this.failure(response)
    return response
  }
}
