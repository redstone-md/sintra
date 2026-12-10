import { useState, type FormEvent } from "react"
import { useTranslation } from "react-i18next"
import { KeyRoundIcon } from "lucide-react"
import { cn } from "cn"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group"
import { Spinner } from "@/components/ui/spinner"
import { DOCS_URL } from "@/shared/lib/docs"

type LoginFormProps = Omit<React.ComponentProps<"div">, "onSubmit"> & {
  onSubmit: (token: string) => void
  pending: boolean
  error: string | null
}

export function LoginForm({ className, onSubmit, pending, error, ...props }: LoginFormProps) {
  const { t } = useTranslation()
  const [token, setToken] = useState("")

  const submit = (event: FormEvent) => {
    event.preventDefault()
    if (token.trim()) onSubmit(token.trim())
  }

  return (
    <div className={cn("flex flex-col gap-6", className)} {...props}>
      <Card>
        <CardHeader className="text-center">
          <CardTitle className="text-xl">{t("auth.title")}</CardTitle>
          <CardDescription>{t("auth.description")}</CardDescription>
        </CardHeader>
        <CardContent>
          <form onSubmit={submit}>
            <FieldGroup>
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
