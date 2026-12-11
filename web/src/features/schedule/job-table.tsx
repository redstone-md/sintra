import { useState } from "react"
import { useTranslation } from "react-i18next"
import { XIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { useClient } from "@/features/auth/session-context"
import { byRelevance, formatRunTime } from "@/features/schedule/domain/when"
import type { Job } from "@/shared/api/schedule-schema"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { ConfirmAction } from "@/shared/ui/confirm-action"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const STATE_TONE = {
  active: "success",
  done: "muted",
  missed: "danger",
  cancelled: "muted",
} as const satisfies Record<Job["state"], Tone>

/** The job list; `onChanged` reloads it after a cancel. */
export function JobTable({ jobs, onChanged }: { jobs: Job[]; onChanged: () => void }) {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const [busy, setBusy] = useState<number | null>(null)

  const cancel = (id: number) => {
    setBusy(id)
    client.cancelJob(id).then(
      () => {
        setBusy(null)
        notifySuccess(t("toast.jobCancelled"))
        onChanged()
      },
      (error: unknown) => {
        setBusy(null)
        notifyError(error, t("schedule.cancelFailed"))
      },
    )
  }

  return (
    <Table className="[&_td:first-child]:pl-4 [&_td:last-child]:pr-4 [&_th:first-child]:pl-4 [&_th:last-child]:pr-4">
      <TableHeader className="bg-muted/50">
        <TableRow>
          <TableHead>{t("schedule.colKind")}</TableHead>
          <TableHead>{t("schedule.colWhat")}</TableHead>
          <TableHead className="hidden md:table-cell">{t("schedule.colWho")}</TableHead>
          <TableHead>{t("schedule.colNext")}</TableHead>
          <TableHead className="hidden lg:table-cell">{t("schedule.colDeliver")}</TableHead>
          <TableHead>{t("schedule.colState")}</TableHead>
          <TableHead className="w-10" />
        </TableRow>
      </TableHeader>
      <TableBody>
        {[...jobs].sort(byRelevance).map((job) => (
          <TableRow key={job.id}>
            <TableCell className="font-medium">{t(`schedule.kinds.${job.kind}`)}</TableCell>
            <TableCell className="max-w-48 sm:max-w-80">
              <div className="truncate" title={job.detail ?? undefined}>
                {job.detail ?? t("schedule.noDetail")}
              </div>
              <div className="truncate font-mono text-xs text-muted-foreground">
                {job.repeat ? t("schedule.repeats", { rule: job.repeat }) : t("schedule.once")}
              </div>
            </TableCell>
            <TableCell className="hidden font-mono text-xs md:table-cell">
              <div>{job.recipient}</div>
              {job.owner !== job.recipient && (
                <div className="text-muted-foreground">{t("schedule.by", { owner: job.owner })}</div>
              )}
            </TableCell>
            <TableCell className="text-sm whitespace-nowrap tabular-nums">
              {job.next_run ? formatRunTime(job.next_run, job.zone, i18n.language) : t("schedule.noDetail")}
            </TableCell>
            <TableCell className="hidden text-sm lg:table-cell">
              {t(`schedule.deliver.${job.deliver_to}`, { defaultValue: job.deliver_to })}
            </TableCell>
            <TableCell>
              <Badge variant="outline" className="gap-1.5">
                <StatusDot tone={STATE_TONE[job.state]} />
                {t(`schedule.states.${job.state}`)}
              </Badge>
            </TableCell>
            <TableCell className="text-right">
              {job.state === "active" && (
                <ConfirmAction
                  destructive
                  title={t("schedule.cancelTitle")}
                  description={job.detail ?? t(`schedule.kinds.${job.kind}`)}
                  confirmLabel={t("schedule.cancelConfirm")}
                  onConfirm={() => cancel(job.id)}
                >
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    disabled={busy !== null}
                    aria-label={t("schedule.cancelLabel", { id: job.id })}
                    title={t("schedule.cancel")}
                  >
                    {busy === job.id ? <Spinner /> : <XIcon />}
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
