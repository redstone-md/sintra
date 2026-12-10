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

const STATE_VARIANT = {
  active: "default",
  done: "secondary",
  missed: "destructive",
  cancelled: "outline",
} as const satisfies Record<Job["state"], "default" | "secondary" | "destructive" | "outline">

/** The job list; `onChanged` reloads it after a cancel. */
export function JobTable({ jobs, onChanged }: { jobs: Job[]; onChanged: () => void }) {
  const { t, i18n } = useTranslation()
  const client = useClient()
  const [busy, setBusy] = useState<number | null>(null)
  const [failed, setFailed] = useState<string | null>(null)

  const cancel = (id: number) => {
    setBusy(id)
    setFailed(null)
    client.cancelJob(id).then(
      () => {
        setBusy(null)
        onChanged()
      },
      (error: unknown) => {
        setBusy(null)
        setFailed(`${t("schedule.cancelFailed")}: ${String(error)}`)
      },
    )
  }

  return (
    <div className="flex flex-col gap-2">
      {failed && <p className="text-sm text-destructive">{failed}</p>}
      <Table>
        <TableHeader>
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
                <Badge variant={STATE_VARIANT[job.state]}>{t(`schedule.states.${job.state}`)}</Badge>
              </TableCell>
              <TableCell className="text-right">
                {job.state === "active" && (
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={busy !== null}
                    aria-label={t("schedule.cancelLabel", { id: job.id })}
                    title={t("schedule.cancel")}
                    onClick={() => cancel(job.id)}
                  >
                    {busy === job.id ? <Spinner /> : <XIcon />}
                  </Button>
                )}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  )
}
