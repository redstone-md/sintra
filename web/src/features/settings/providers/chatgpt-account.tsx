import { useCallback, useEffect, useState } from "react"
import { useTranslation } from "react-i18next"
import { LogInIcon, LogOutIcon, RotateCcwIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field"
import { Skeleton } from "@/components/ui/skeleton"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import type { ChatgptAccount, DeviceStart } from "@/shared/api/chatgpt-schema"

type Phase =
  | { state: "loading" }
  | { state: "signed-out"; expired?: boolean }
  | { state: "signed-in"; account: ChatgptAccount }
  | { state: "waiting"; device: DeviceStart }

/** Signs the gateway's ChatGPT account in with a device code; tokens never reach the browser. */
export function ChatgptAccountField() {
  const { t } = useTranslation()
  const client = useClient()
  const [phase, setPhase] = useState<Phase>({ state: "loading" })
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const act = useCallback(async (action: () => Promise<Phase>) => {
    setBusy(true)
    setError(null)
    try {
      setPhase(await action())
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }, [])

  useEffect(() => {
    let cancelled = false
    client.chatgptStatus().then(
      (status) => {
        if (!cancelled) setPhase(status.account ? { state: "signed-in", account: status.account } : { state: "signed-out" })
      },
      (e: unknown) => {
        if (cancelled) return
        setPhase({ state: "signed-out" })
        setError(e instanceof Error ? e.message : String(e))
      },
    )
    return () => {
      cancelled = true
    }
  }, [client])

  useEffect(() => {
    if (phase.state !== "waiting") return
    // The gateway asks auth.openai.com at most once per interval, however often this polls.
    const timer = window.setInterval(async () => {
      try {
        const poll = await client.pollChatgptLogin()
        if (poll.state === "signed_in" && poll.account) setPhase({ state: "signed-in", account: poll.account })
        else if (poll.state === "expired") setPhase({ state: "signed-out", expired: true })
        else if (poll.state === "idle") setPhase({ state: "signed-out" })
      } catch (e) {
        setError(e instanceof Error ? e.message : String(e))
      }
    }, phase.device.interval_secs * 1000)
    return () => window.clearInterval(timer)
  }, [client, phase])

  const start = () => act(async () => ({ state: "waiting", device: await client.startChatgptLogin() }))
  const signOut = () =>
    act(async () => {
      await client.signOutChatgpt()
      return { state: "signed-out" }
    })

  if (phase.state === "loading") return <Skeleton className="h-9" />
  return (
    <Field data-invalid={error ? true : undefined}>
      <div className="flex items-center justify-between gap-2">
        <FieldLabel>{t("chatgpt.label")}</FieldLabel>
        {phase.state === "signed-in" ? (
          <Badge>{t("chatgpt.signedIn")}</Badge>
        ) : (
          <Badge variant="destructive">{t("chatgpt.signedOut")}</Badge>
        )}
      </div>
      {phase.state === "signed-in" && (
        <>
          <p className="text-sm">
            {phase.account.email ?? t("chatgpt.noEmail")}
            {phase.account.plan && <Badge variant="secondary" className="ml-2">{phase.account.plan}</Badge>}
          </p>
          <FieldDescription>{t("chatgpt.accountHint")}</FieldDescription>
          <Button type="button" variant="ghost" size="sm" className="w-fit! text-destructive" disabled={busy} onClick={signOut}>
            {busy ? <Spinner /> : <LogOutIcon />}
            {t("chatgpt.signOut")}
          </Button>
        </>
      )}
      {phase.state === "signed-out" && (
        <>
          <Button type="button" className="w-fit" disabled={busy} onClick={start}>
            {busy ? <Spinner /> : <LogInIcon />}
            {t("chatgpt.signIn")}
          </Button>
          <FieldDescription>{t("chatgpt.hint")}</FieldDescription>
          {phase.expired && <FieldError>{t("chatgpt.expired")}</FieldError>}
        </>
      )}
      {phase.state === "waiting" && <DeviceCode device={phase.device} busy={busy} onRestart={start} />}
      {error && <FieldError>{error}</FieldError>}
    </Field>
  )
}

type DeviceCodeProps = { device: DeviceStart; busy: boolean; onRestart: () => void }

function DeviceCode({ device, busy, onRestart }: DeviceCodeProps) {
  const { t } = useTranslation()
  return (
    <>
      <Alert>
        <LogInIcon />
        <AlertTitle>{t("chatgpt.codeTitle")}</AlertTitle>
        <AlertDescription>
          <p>{t("chatgpt.step1")}</p>
          <a className="underline" href={device.verification_url} target="_blank" rel="noreferrer">
            {device.verification_url}
          </a>
          <p>{t("chatgpt.step2")}</p>
          <p className="font-mono text-lg tracking-widest text-foreground select-all">{device.user_code}</p>
          <p>{t("chatgpt.codeWarning")}</p>
        </AlertDescription>
      </Alert>
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Spinner />
        {t("chatgpt.waiting")}
        <Button type="button" variant="ghost" size="sm" className="ml-auto" disabled={busy} onClick={onRestart}>
          <RotateCcwIcon />
          {t("chatgpt.restart")}
        </Button>
      </div>
    </>
  )
}
