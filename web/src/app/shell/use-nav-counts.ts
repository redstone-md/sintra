import { useEffect, useState } from "react"

import type { NavCount } from "@/app/navigation"
import type { GatewayHealth } from "@/app/shell/use-gateway-status"
import { useClient } from "@/features/auth/session-context"
import type { GatewayClient } from "@/shared/api/client"

/** A badge: a plain count, or a part of a whole such as connected of enabled. */
export type Count = { value: number; total?: number; attention?: boolean }
export type NavCounts = Partial<Record<NavCount, Count>>

// Counts change by hand (a new skill, a cancelled job), so a slow refresh plus one per navigation is enough.
const REFRESH_MS = 60_000

const settle = <T,>(request: Promise<T>) => request.catch(() => null)

async function loadCounts(client: GatewayClient): Promise<NavCounts> {
  const [schedule, people, sounds, recordings, skills, users, browser] = await Promise.all([
    settle(client.schedule()),
    settle(client.memoryPeople()),
    settle(client.sounds()),
    settle(client.recordings.list()),
    settle(client.skills()),
    settle(client.users.view()),
    settle(client.browser.view()),
  ])
  const counts: NavCounts = {}
  if (schedule) counts.jobs = { value: schedule.jobs.filter((job) => job.state === "active").length }
  if (people) counts.people = { value: people.people.length }
  if (sounds) counts.sounds = { value: sounds.sounds.length }
  if (recordings) counts.recordings = { value: recordings.recordings.length }
  if (skills) counts.skills = { value: skills.length }
  if (users) counts.users = { value: users.people.length, attention: users.unknown.length > 0 }
  if (browser?.enabled) counts.tabs = { value: browser.tabs.length, total: browser.max_tabs }
  return counts
}

/**
 * Live counts for the sidebar badges. Channels and MCP come from the gateway
 * status the shell already polls; the rest is fetched on arrival, on every
 * page change and once a minute. A request that fails just leaves its badge out.
 */
export function useNavCounts(health: GatewayHealth): NavCounts {
  const client = useClient()
  const [counts, setCounts] = useState<NavCounts>({})

  useEffect(() => {
    let alive = true
    const refresh = () => void loadCounts(client).then((next) => alive && setCounts(next))
    refresh()
    const timer = window.setInterval(refresh, REFRESH_MS)
    window.addEventListener("hashchange", refresh)
    return () => {
      alive = false
      window.clearInterval(timer)
      window.removeEventListener("hashchange", refresh)
    }
  }, [client])

  if (health.state !== "online") return counts
  const { channels, mcp } = health.status
  const enabled = channels.filter((channel) => channel.enabled)
  return {
    ...counts,
    channels: {
      value: enabled.filter((channel) => channel.state === "connected").length,
      total: enabled.length,
      attention: enabled.some((channel) => channel.state === "error" || channel.state === "missing_token"),
    },
    mcp: {
      value: mcp.filter((server) => server.state === "connected").length,
      total: mcp.length,
      attention: mcp.some((server) => server.last_error !== null),
    },
  }
}
