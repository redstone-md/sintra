import { useState, type ReactNode } from "react"
import { useTranslation } from "react-i18next"
import { AudioLinesIcon, LanguagesIcon } from "lucide-react"

import { LoginForm } from "@/components/login-form"
import { Button } from "@/components/ui/button"
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { useSession } from "@/features/auth/session-context"
import { ApiError, GatewayClient } from "@/shared/api/client"
import { LanguageItems, ThemeItems } from "@/shared/ui/preferences"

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
    <div className="relative flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10">
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon-sm" className="absolute top-4 right-4" aria-label={t("shell.language")}>
            <LanguagesIcon />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <LanguageItems label />
          <DropdownMenuSeparator />
          <ThemeItems label />
        </DropdownMenuContent>
      </DropdownMenu>
      <main className="flex w-full max-w-sm flex-col gap-6 md:max-w-4xl">
        <div className="flex items-center gap-2 self-center font-medium md:hidden">
          <div className="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground">
            <AudioLinesIcon className="size-4" />
          </div>
          {t("app.name")}
        </div>
        <LoginForm onSubmit={tryToken} pending={pending} error={error} />
      </main>
    </div>
  )
}
