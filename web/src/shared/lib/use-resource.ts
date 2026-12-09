import { useCallback, useEffect, useState } from "react"

export type Resource<T> =
  | { state: "loading" }
  | { state: "ready"; data: T }
  | { state: "error"; error: unknown }

/** Loads data once on mount and on `reload`. */
export function useResource<T>(load: () => Promise<T>): [Resource<T>, () => void] {
  const [resource, setResource] = useState<Resource<T>>({ state: "loading" })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let cancelled = false
    load().then(
      (data) => !cancelled && setResource({ state: "ready", data }),
      (error: unknown) => !cancelled && setResource({ state: "error", error }),
    )
    return () => {
      cancelled = true
    }
  }, [load, attempt])

  const reload = useCallback(() => {
    setResource({ state: "loading" })
    setAttempt((n) => n + 1)
  }, [])
  return [resource, reload]
}
