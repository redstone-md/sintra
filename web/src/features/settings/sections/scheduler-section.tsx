import { useTranslation } from "react-i18next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { MAX_GRACE_SECONDS, MAX_JOBS_PER_PERSON, type Draft } from "@/features/settings/domain/draft"

type Scheduler = Draft["scheduler"]

/** The `[scheduler]` section. */
export function SchedulerSection({
  scheduler,
  onChange,
}: {
  scheduler: Scheduler
  onChange: (scheduler: Scheduler) => void
}) {
  const { t } = useTranslation()
  const whole = (value: string, min: number, max: number) => {
    const n = Math.round(Number(value))
    return value.trim() !== "" && n >= min && n <= max ? n : null
  }
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.scheduler.title")}</CardTitle>
        <CardDescription>{t("settings.scheduler.description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <Field orientation="horizontal">
            <FieldContent>
              <FieldLabel htmlFor="scheduler-enabled">{t("settings.scheduler.enabled")}</FieldLabel>
              <FieldDescription>{t("settings.scheduler.enabledHint")}</FieldDescription>
            </FieldContent>
            <Switch
              id="scheduler-enabled"
              checked={scheduler.enabled}
              onCheckedChange={(enabled) => onChange({ ...scheduler, enabled })}
            />
          </Field>
          <Field>
            <FieldLabel htmlFor="scheduler-grace">{t("settings.scheduler.grace")}</FieldLabel>
            <Input
              id="scheduler-grace"
              type="number"
              min={0}
              max={MAX_GRACE_SECONDS}
              className="w-full sm:w-40"
              value={scheduler.grace_seconds}
              onChange={(e) => {
                const grace = whole(e.target.value, 0, MAX_GRACE_SECONDS)
                if (grace !== null) onChange({ ...scheduler, grace_seconds: grace })
              }}
            />
            <FieldDescription>{t("settings.scheduler.graceHint", { max: MAX_GRACE_SECONDS })}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="scheduler-max-jobs">{t("settings.scheduler.maxJobs")}</FieldLabel>
            <Input
              id="scheduler-max-jobs"
              type="number"
              min={1}
              max={MAX_JOBS_PER_PERSON}
              className="w-full sm:w-40"
              value={scheduler.max_jobs_per_person}
              onChange={(e) => {
                const max = whole(e.target.value, 1, MAX_JOBS_PER_PERSON)
                if (max !== null) onChange({ ...scheduler, max_jobs_per_person: max })
              }}
            />
            <FieldDescription>{t("settings.scheduler.maxJobsHint", { max: MAX_JOBS_PER_PERSON })}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="scheduler-timezone">{t("settings.scheduler.timezone")}</FieldLabel>
            <Input
              id="scheduler-timezone"
              className="w-full font-mono sm:w-64"
              placeholder="Europe/Moscow"
              value={scheduler.timezone ?? ""}
              onChange={(e) => onChange({ ...scheduler, timezone: e.target.value.trim() || undefined })}
            />
            <FieldDescription>{t("settings.scheduler.timezoneHint")}</FieldDescription>
          </Field>
        </FieldGroup>
      </CardContent>
    </Card>
  )
}
