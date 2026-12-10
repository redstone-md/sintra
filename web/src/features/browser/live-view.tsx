import { useRef, useState } from "react"
import { useTranslation } from "react-i18next"
import { MonitorIcon, PauseIcon, PlayIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { useClient } from "@/features/auth/session-context"
import { useLiveFrame } from "@/features/browser/use-live-frame"
import type { BrowserTab, LiveInput } from "@/shared/api/browser-schema"
import { notifyError } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"

/** Keys forwarded by name; other printable keys are typed as text. */
const NAMED_KEYS = new Set([
  "Enter", "Tab", "Backspace", "Delete", "Escape", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
  "Home", "End", "PageUp", "PageDown",
])
/** Wheel events come in bursts; one scroll per this many milliseconds. */
const WHEEL_MS = 150

/** A tab's frames with the owner's clicks, keys, wheel and typed text sent back to it. */
export function LiveView({ tab }: { tab: BrowserTab | null }) {
  const { t } = useTranslation()
  const client = useClient()
  const [paused, setPaused] = useState(false)
  const [text, setText] = useState("")
  const lastWheel = useRef(0)
  const frame = useLiveFrame(tab?.id ?? null, paused)

  if (!tab) {
    return (
      <Card>
        <CardContent>
          <EmptyState icon={MonitorIcon} title={t("browser.live")} description={t("browser.pick")} />
        </CardContent>
      </Card>
    )
  }

  const send = (input: LiveInput) => {
    client.browser.input(tab.id, input).then(frame.refresh, (error: unknown) => notifyError(error, t("browser.inputFailed")))
  }
  const onClick = (event: React.MouseEvent<HTMLImageElement>) => {
    const box = event.currentTarget.getBoundingClientRect()
    send({ kind: "click", x: (event.clientX - box.left) / box.width, y: (event.clientY - box.top) / box.height })
  }
  const onKeyDown = (event: React.KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return
    if (NAMED_KEYS.has(event.key)) send({ kind: "key", key: event.key })
    else if (event.key.length === 1) send({ kind: "type", text: event.key })
    else return
    event.preventDefault()
  }
  const onWheel = (event: React.WheelEvent) => {
    const now = Date.now()
    if (now - lastWheel.current < WHEEL_MS) return
    lastWheel.current = now
    send({ kind: "scroll", dy: event.deltaY })
  }
  const typeText = (event: React.FormEvent) => {
    event.preventDefault()
    if (!text) return
    send({ kind: "type", text })
    setText("")
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("browser.live")}</CardTitle>
        <CardDescription className="truncate" title={tab.url}>
          {tab.id} · {tab.title || tab.url}
        </CardDescription>
        <CardAction>
          <Button variant="outline" size="sm" onClick={() => setPaused((p) => !p)}>
            {paused ? <PlayIcon /> : <PauseIcon />}
            {paused ? t("browser.resume") : t("browser.pause")}
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <p className="text-sm text-muted-foreground">{t("browser.liveHint")}</p>
        {frame.failed && (
          <Alert variant="destructive">
            <AlertDescription>{t("browser.frameFailed")}</AlertDescription>
          </Alert>
        )}
        <div
          tabIndex={0}
          role="application"
          aria-label={t("browser.frameAlt", { id: tab.id })}
          onKeyDown={onKeyDown}
          onWheel={onWheel}
          className="overflow-hidden rounded-md border bg-muted outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {frame.src ? (
            <img
              src={frame.src}
              alt={t("browser.frameAlt", { id: tab.id })}
              onClick={onClick}
              className="block h-auto w-full cursor-crosshair select-none"
              draggable={false}
            />
          ) : (
            <Skeleton className="aspect-[16/10] w-full" />
          )}
        </div>
        <form onSubmit={typeText} className="flex gap-2">
          <Input value={text} onChange={(e) => setText(e.target.value)} placeholder={t("browser.typePlaceholder")} />
          <Button type="submit" variant="outline" disabled={!text}>
            {t("browser.send")}
          </Button>
        </form>
      </CardContent>
    </Card>
  )
}
