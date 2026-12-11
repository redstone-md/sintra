import { useEffect, useState } from "react"

export const routes = [
  "overview",
  "chat",
  "schedule",
  "memory",
  "playground",
  "channels",
  "mcp",
  "skills",
  "soundpad",
  "recordings",
  "browser",
  "monitoring",
  "users",
  "settings",
] as const
export type Route = (typeof routes)[number]

/** Path segments after `#/`, such as `["settings", "voice"]`. */
export function hashSegments(): string[] {
  return window.location.hash.replace(/^#\/?/, "").split("/")
}

function current(): Route {
  const [page] = hashSegments()
  return (routes as readonly string[]).includes(page) ? (page as Route) : "overview"
}

/** Hash routing: the gateway serves one index.html, so routes live after `#/`. */
export function useRoute(): Route {
  const [route, setRoute] = useState<Route>(current)
  useEffect(() => {
    const onChange = () => setRoute(current())
    window.addEventListener("hashchange", onChange)
    return () => window.removeEventListener("hashchange", onChange)
  }, [])
  return route
}

/** The segment after the page, such as `voice` in `#/settings/voice`; follows the hash. */
export function useSubRoute(): string {
  const [sub, setSub] = useState(() => hashSegments()[1] ?? "")
  useEffect(() => {
    const onChange = () => setSub(hashSegments()[1] ?? "")
    window.addEventListener("hashchange", onChange)
    return () => window.removeEventListener("hashchange", onChange)
  }, [])
  return sub
}
