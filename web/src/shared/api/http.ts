import { z } from "zod"

// 204 responses carry no body; `request` reads it as null.
export const noContent = z.null().transform((): void => undefined)

/** Raised for any failed gateway call; `status` is 0 for network errors. */
export class ApiError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = "ApiError"
    this.status = status
  }

  get unauthorized(): boolean {
    return this.status === 401
  }
}

/** Authorized JSON calls with schema-checked responses; the API clients extend it. */
export class HttpClient {
  private readonly token: string
  private readonly baseUrl: string

  constructor(token: string, baseUrl = "") {
    this.token = token
    this.baseUrl = baseUrl
  }

  protected async send(path: string, init: RequestInit): Promise<Response> {
    try {
      return await fetch(this.baseUrl + path, {
        ...init,
        headers: {
          Authorization: `Bearer ${this.token}`,
          "Content-Type": "application/json",
        },
      })
    } catch {
      throw new ApiError(0, "network")
    }
  }

  protected async failure(response: Response): Promise<ApiError> {
    const body: unknown = await response.json().catch(() => null)
    const message = body && typeof body === "object" && "error" in body ? String(body.error) : response.statusText
    return new ApiError(response.status, message)
  }

  protected async request<T>(path: string, schema: z.ZodType<T>, init: RequestInit = {}): Promise<T> {
    const response = await this.send(path, init)
    if (!response.ok) throw await this.failure(response)
    const body: unknown = await response.json().catch(() => null)
    const parsed = schema.safeParse(body)
    if (!parsed.success) {
      throw new ApiError(response.status, "unexpected response shape")
    }
    return parsed.data
  }
}
