import { useState, type FormEvent } from "react"
import { useTranslation } from "react-i18next"
import { AudioLinesIcon } from "lucide-react"

import { cn } from "@/lib/utils"
import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"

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
      <form onSubmit={submit}>
        <FieldGroup>
          <div className="flex flex-col items-center gap-2 text-center">
            <div className="flex size-10 items-center justify-center rounded-md bg-primary text-primary-foreground">
              <AudioLinesIcon className="size-6" />
            </div>
            <h1 className="text-xl font-bold">{t("auth.title")}</h1>
            <FieldDescription>{t("auth.description")}</FieldDescription>
          </div>
          <Field>
            <FieldLabel htmlFor="token">{t("auth.token")}</FieldLabel>
            <Input
              id="token"
              type="password"
              autoComplete="current-password"
              className="font-mono"
              value={token}
              onChange={(event) => setToken(event.target.value)}
              required
              autoFocus
            />
          </Field>
          {error && (
            <Alert variant="destructive">
              <AlertDescription>{error}</AlertDescription>
            </Alert>
          )}
          <Field>
            <Button type="submit" disabled={pending}>
              {pending && <Spinner />}
              {pending ? t("auth.checking") : t("auth.submit")}
            </Button>
          </Field>
        </FieldGroup>
      </form>
      <FieldDescription className="px-6 text-center">{t("auth.hint")}</FieldDescription>
    </div>
  )
}
