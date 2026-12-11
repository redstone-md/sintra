import { useMemo, useSyncExternalStore } from "react"

import { useClient } from "@/features/auth/session-context"
import type { MetricsClient } from "@/features/metrics/api/metrics-client"
import type { MetricsWindow } from "@/features/metrics/api/metrics-schema"
import { MetricsFeed, type FeedState } from "@/features/metrics/lib/feed"

// Components asking for the same window and names share one connection.
const feeds = new WeakMap<MetricsClient, Map<string, MetricsFeed>>()

function feedFor(client: MetricsClient, window: MetricsWindow, names: readonly string[]): MetricsFeed {
  let byKey = feeds.get(client)
  if (!byKey) {
    byKey = new Map()
    feeds.set(client, byKey)
  }
  const key = `${window}|${names.join(",")}`
  let feed = byKey.get(key)
  if (!feed) {
    feed = new MetricsFeed(client, window, names)
    byKey.set(key, feed)
  }
  return feed
}

/** The live metrics of `window`, limited to `names` (families end in a dot; empty means all). */
export function useMetrics(window: MetricsWindow, names: readonly string[] = []): FeedState {
  const client = useClient().metrics
  const key = names.join(",")
  // The joined key, not the array's identity, decides when the feed changes.
  const feed = useMemo(() => feedFor(client, window, key ? key.split(",") : []), [client, window, key])
  return useSyncExternalStore(feed.subscribe, feed.getState)
}
