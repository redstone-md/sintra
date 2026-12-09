import { useState } from "react"

import { useClient } from "@/features/auth/session-context"
import { toProviderInput, type DraftProvider } from "@/features/settings/domain/draft"
import type { ProviderTest } from "@/shared/api/agent-schema"

export type TestState =
  | { state: "idle" }
  | { state: "running" }
  | { state: "done"; result: ProviderTest }
  | { state: "failed"; message: string }

/** Sends the provider's current values, saved or not, to `POST /providers/test`. */
export function useProviderTest() {
  const client = useClient()
  const [test, setTest] = useState<TestState>({ state: "idle" })
  const run = async (provider: DraftProvider) => {
    setTest({ state: "running" })
    try {
      setTest({ state: "done", result: await client.testProvider(toProviderInput(provider)) })
    } catch (e) {
      setTest({ state: "failed", message: e instanceof Error ? e.message : String(e) })
    }
  }
  return { test, run }
}

