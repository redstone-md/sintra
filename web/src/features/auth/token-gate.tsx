import { useState, type ReactNode } from "react"
import { useTranslation } from "react-i18next"
import { LoginForm } from "@/components/login-form"
import { useSession } from "@/features/auth/session-context"
import { ApiError, GatewayClient } from "@/shared/api/client"

/** Shows the sign-in screen until a token the gateway accepts is stored. */
export function TokenGate({ children }: { children: ReactNode }) {
  const { t } = useTranslation()
  const { client, signIn } = useSession()
  const [pending, setPending] = useState(false)
  const [error, setError] = useState<string | null>(null)

  if (client) return children

  const tryToken = async (token: string) => {
    setPending(true)
    setError(null)
    try {
      await new GatewayClient(token).status()
      signIn(token)
    } catch (e) {
      setError(e instanceof ApiError && e.unauthorized ? t("auth.invalid") : t("auth.unreachable"))
    } finally {
      setPending(false)
    }
  }

  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-6 md:p-10">
      <div className="w-full max-w-sm">
        <LoginForm onSubmit={tryToken} pending={pending} error={error} />
      </div>
    </div>
  )
}
