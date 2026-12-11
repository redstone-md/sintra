import { useState, type FormEvent } from "react"
import { useTranslation } from "react-i18next"
import { ActivityIcon, AudioLinesIcon, KeyRoundIcon, MessagesSquareIcon, ShieldCheckIcon } from "lucide-react"
import { cn } from "cn"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { DotPattern } from "@/components/ui/dot-pattern"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group"
import { Spinner } from "@/components/ui/spinner"
import { DOCS_URL } from "@/shared/lib/docs"

type LoginFormProps = Omit<React.ComponentProps<"div">, "onSubmit"> & {
  onSubmit: (token: string) => void
  pending: boolean
  error: string | null
}

const POINTS = [
  { key: "voice", icon: AudioLinesIcon },
  { key: "channels", icon: MessagesSquareIcon },
  { key: "live", icon: ActivityIcon },
  { key: "local", icon: ShieldCheckIcon },
] as const

/** login-04: the token form beside a panel on what this console runs; the panel drops on phones. */
export function LoginForm({ className, onSubmit, pending, error, ...props }: LoginFormProps) {
  const { t } = useTranslation()
  const [token, setToken] = useState("")

  const submit = (event: FormEvent) => {
    event.preventDefault()
    if (token.trim()) onSubmit(token.trim())
  }

  return (
    <div className={cn("flex flex-col gap-6", className)} {...props}>
      <Card className="overflow-hidden p-0">
        <CardContent className="grid p-0 md:grid-cols-2">
          <form onSubmit={submit} className="p-6 md:p-8">
            <FieldGroup>
              <div className="flex flex-col items-center gap-2 text-center">
                <h1 className="text-2xl font-semibold tracking-tight">{t("auth.title")}</h1>
                <p className="text-sm text-balance text-muted-foreground">{t("auth.description")}</p>
              </div>
              <Field data-invalid={error ? true : undefined}>
                <FieldLabel htmlFor="token">{t("auth.token")}</FieldLabel>
                <InputGroup>
                  <InputGroupAddon>
                    <KeyRoundIcon />
                  </InputGroupAddon>
                  <InputGroupInput
                    id="token"
                    type="password"
                    autoComplete="current-password"
                    className="font-mono"
                    value={token}
                    onChange={(event) => setToken(event.target.value)}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? "token-error" : undefined}
                    required
                    autoFocus
                  />
                </InputGroup>
              </Field>
              {error && (
                <Alert variant="destructive" id="token-error">
                  <AlertDescription>{error}</AlertDescription>
                </Alert>
              )}
              <Field>
                <Button type="submit" disabled={pending || !token.trim()}>
                  {pending && <Spinner />}
                  {pending ? t("auth.checking") : t("auth.submit")}
                </Button>
                <FieldDescription className="text-center">{t("auth.hint")}</FieldDescription>
              </Field>
            </FieldGroup>
          </form>
          <aside className="relative hidden flex-col justify-between gap-6 overflow-hidden border-l bg-muted/40 p-8 md:flex">
            <DotPattern
              width={18}
              height={18}
              className="text-primary/25 [mask-image:radial-gradient(360px_circle_at_top_right,white,transparent)]"
            />
            <div className="relative flex items-center gap-2 font-semibold">
              <span className="flex size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                <AudioLinesIcon className="size-4" />
              </span>
              {t("app.name")}
            </div>
            <ul className="relative flex flex-col gap-4">
              {POINTS.map(({ key, icon: Icon }) => (
                <li key={key} className="flex items-start gap-3 text-sm">
                  <Icon className="mt-0.5 size-4 shrink-0 text-primary" aria-hidden />
                  <span className="text-muted-foreground">{t(`dash.login.${key}`)}</span>
                </li>
              ))}
            </ul>
          </aside>
        </CardContent>
      </Card>
      <FieldDescription className="px-6 text-center">
        <a href={DOCS_URL} target="_blank" rel="noreferrer">
          {t("nav.docs")}
        </a>
      </FieldDescription>
    </div>
  )
}
