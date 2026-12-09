import { createContext, useContext } from "react"
import type { GatewayClient } from "@/shared/api/client"

export type Session = {
  client: GatewayClient | null
  signIn: (token: string) => void
  signOut: () => void
}

export const SessionContext = createContext<Session | null>(null)

export function useSession(): Session {
  const session = useContext(SessionContext)
  if (!session) throw new Error("useSession outside SessionProvider")
  return session
}

/** The signed-in client; only call below `TokenGate`. */
export function useClient(): GatewayClient {
  const { client } = useSession()
  if (!client) throw new Error("useClient without a session")
  return client
}
