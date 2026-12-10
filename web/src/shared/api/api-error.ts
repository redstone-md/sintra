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
