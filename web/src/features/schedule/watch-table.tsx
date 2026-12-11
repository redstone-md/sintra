import { useState } from "react"
import { useTranslation } from "react-i18next"
import { XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { useClient } from "@/features/auth/session-context"
import type { Watch } from "@/shared/api/watch-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { ConfirmAction } from "@/shared/ui/confirm-action"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const STATE_TONE = {
  active: "success",
  expired: "muted",
  failed: "danger",
  cancelled: "muted",
} as const satisfies Record<Watch["state"], Tone>

/** The watches; `onChanged` reloads them after a cancel. */
export function WatchTable({ watches, onChanged }: { watches: Watch[]; onChanged: () => void }) {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const [busy, setBusy] = useState<number | null>(null)
  const time = (value: string) =>
    new Intl.DateTimeFormat(i18n.language, { dateStyle: "short", timeStyle: "short" }).format(new Date(value))

  const cancel = (id: number) => {
    setBusy(id)
    client.cancelWatch(id).then(
      () => {
        setBusy(null)
        notifySuccess(t("toast.watchCancelled"))
        onChanged()
      },
      (error: unknown) => {
        setBusy(null)
        notifyError(error, t("schedule.watches.cancelFailed"))
      },
    )
  }

  return (
    <Table className="[&_td:first-child]:pl-4 [&_td:last-child]:pr-4 [&_th:first-child]:pl-4 [&_th:last-child]:pr-4">
      <TableHeader className="bg-muted/50">
        <TableRow>
          <TableHead>{t("schedule.watches.colWhat")}</TableHead>
          <TableHead className="hidden lg:table-cell">{t("schedule.watches.colInstruction")}</TableHead>
          <TableHead className="hidden md:table-cell">{t("schedule.colWho")}</TableHead>
          <TableHead>{t("schedule.watches.colExpires")}</TableHead>
          <TableHead>{t("schedule.colState")}</TableHead>
          <TableHead className="w-10" />
        </TableRow>
      </TableHeader>
      <TableBody>
        {watches.map((watch) => (
          <TableRow key={watch.id}>
            <TableCell className="max-w-48 sm:max-w-80">
              <div className="truncate font-medium" title={watch.label}>
                {watch.label}
              </div>
              <div className="truncate font-mono text-xs text-muted-foreground" title={watch.url}>
                {watch.tab && `${watch.tab} · `}
                {watch.path ? `${watch.url} · ${watch.path}` : watch.url}
              </div>
              <div className="text-xs text-muted-foreground">
                {t("schedule.watches.every", { seconds: watch.every_seconds })} ·{" "}
                {t("schedule.watches.changes", { count: watch.changes })}
              </div>
            </TableCell>
            <TableCell className="hidden max-w-80 lg:table-cell">
              <div className="line-clamp-2 text-sm" title={watch.instruction}>
                {watch.instruction}
              </div>
            </TableCell>
            <TableCell className="hidden font-mono text-xs md:table-cell">
              <div>{watch.owner}</div>
              <div className="text-muted-foreground">
                {watch.voice ? t("schedule.deliver.voice") : (watch.channel ?? t("schedule.deliver.dm"))}
              </div>
            </TableCell>
            <TableCell className="text-sm whitespace-nowrap tabular-nums">{time(watch.expires_at)}</TableCell>
            <TableCell>
              <Badge variant="outline" className="gap-1.5" title={watch.last_error ?? undefined}>
                <StatusDot tone={watch.state === "active" && watch.failures > 0 ? "warning" : STATE_TONE[watch.state]} />
                {t(`schedule.watches.states.${watch.state}`)}
              </Badge>
            </TableCell>
            <TableCell className="text-right">
              {watch.state === "active" && (
                <ConfirmAction
                  destructive
                  title={t("schedule.watches.cancelTitle")}
                  description={watch.label}
                  confirmLabel={t("schedule.watches.cancelConfirm")}
                  onConfirm={() => cancel(watch.id)}
                >
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    disabled={busy !== null}
                    aria-label={t("schedule.watches.cancelLabel", { label: watch.label })}
                    title={t("schedule.watches.cancel")}
                  >
                    {busy === watch.id ? <Spinner /> : <XIcon />}
                  </Button>
                </ConfirmAction>
              )}
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  )
}
