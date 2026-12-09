import { useCallback, useMemo, useState, type ReactNode } from "react"
import { SessionContext } from "@/features/auth/session-context"
import { GatewayClient } from "@/shared/api/client"

const STORAGE_KEY = "sintra.token"

/** Holds the gateway token. It is kept in localStorage so a reload stays signed in. */
export function SessionProvider({ children }: { children: ReactNode }) {
  const [token, setToken] = useState<string | null>(() => localStorage.getItem(STORAGE_KEY))

  const signIn = useCallback((next: string) => {
    localStorage.setItem(STORAGE_KEY, next)
    setToken(next)
  }, [])

  const signOut = useCallback(() => {
    localStorage.removeItem(STORAGE_KEY)
    setToken(null)
  }, [])

  const value = useMemo(
    () => ({ client: token ? new GatewayClient(token) : null, signIn, signOut }),
    [token, signIn, signOut],
  )
  return <SessionContext.Provider value={value}>{children}</SessionContext.Provider>
}
