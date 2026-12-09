import { useState } from "react"
import { useTranslation } from "react-i18next"
import { KeyRoundIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { ApiError } from "@/shared/api/client"
import type { KeySource } from "@/shared/api/schema"

type KeyFieldProps = { env: string; source: KeySource; onStored: (env: string, stored: boolean) => void }

const ENV_NAME = /^[A-Z][A-Z0-9_]{1,63}$/

/** Write-only: the key goes straight to the secrets file and is never read back. */
export function KeyField({ env, source, onStored }: KeyFieldProps) {
  const { t } = useTranslation()
  const client = useClient()
  const [value, setValue] = useState("")
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const validName = ENV_NAME.test(env)

  const run = async (action: () => Promise<void>, stored: boolean) => {
    setBusy(true)
    setError(null)
    try {
      await action()
      onStored(env, stored)
      setValue("")
    } catch (e) {
      setError(e instanceof ApiError ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Field data-invalid={error ? true : undefined}>
      <div className="flex items-center justify-between gap-2">
        <FieldLabel htmlFor="provider-key">{t("keys.label")}</FieldLabel>
        <KeyStatus source={source} />
      </div>
      <InputGroup>
        <InputGroupAddon>
          <KeyRoundIcon />
        </InputGroupAddon>
        <InputGroupInput
          id="provider-key"
          type="password"
          autoComplete="off"
          value={value}
          disabled={!validName || busy}
          placeholder={source ? t("keys.replacePlaceholder") : t("keys.placeholder")}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => {
            // Enter stores the key instead of submitting the provider form.
            if (e.key !== "Enter") return
            e.preventDefault()
            if (value.trim() && !busy) run(() => client.setSecret(env, value.trim()), true)
          }}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton
            variant="secondary"
            disabled={!value.trim() || busy}
            onClick={() => run(() => client.setSecret(env, value.trim()), true)}
          >
            {busy && <Spinner />}
            {t("keys.store")}
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>
        {!validName ? t("keys.badName") : source === "env" ? t("keys.envWins", { env }) : t("keys.hint")}
      </FieldDescription>
      {source === "file" && (
        <Button
          variant="ghost"
          size="sm"
          className="w-fit text-destructive"
          disabled={busy}
          onClick={() => run(() => client.deleteSecret(env), false)}
        >
          <Trash2Icon />
          {t("keys.remove")}
        </Button>
      )}
      {error && <FieldError>{error}</FieldError>}
    </Field>
  )
}

export function KeyStatus({ source, keyless = false }: { source: KeySource; keyless?: boolean }) {
  const { t } = useTranslation()
  if (keyless) return <Badge variant="outline">{t("overview.keyNone")}</Badge>
  if (source) return <Badge title={t(`keySource.${source}`)}>{t(`keys.status.${source}`)}</Badge>
  return <Badge variant="destructive">{t("overview.keyMissing")}</Badge>
}
