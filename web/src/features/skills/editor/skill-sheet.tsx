import { lazy, Suspense, useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { CopyPlusIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { FieldError } from "@/components/ui/field"
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { draftProblems } from "@/features/skills/domain/draft"
import { SkillFields } from "@/features/skills/editor/skill-fields"
import type { SkillDetail, SkillDraft } from "@/shared/api/extensions-schema"
import { errorText, notifySuccess } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"

const SkillPreview = lazy(() => import("@/features/skills/editor/skill-preview"))

/** `null` closes the sheet; a name opens that skill, `new` starts an empty one. */
export type SkillOpen = { name: string } | "new" | null

type SkillSheetProps = { open: SkillOpen; taken: string[]; onChanged: () => void; onClose: () => void }

const EMPTY: SkillDraft = { name: "", description: "", body: "", enabled: true }

export function SkillSheet({ open, onClose, ...rest }: SkillSheetProps) {
  return (
    <Sheet open={open !== null} onOpenChange={(o) => !o && onClose()}>
      <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-2xl">
        {open === "new" && <SkillForm original={null} initial={EMPTY} onClose={onClose} {...rest} />}
        {open !== null && open !== "new" && <ExistingSkill key={open.name} name={open.name} onClose={onClose} {...rest} />}
      </SheetContent>
    </Sheet>
  )
}

type Rest = Omit<SkillSheetProps, "open">

/** Loads the skill, then edits it in place or shows it read-only with a way to copy it. */
function ExistingSkill({ name, ...rest }: Rest & { name: string }) {
  const client = useClient()
  const [current, setCurrent] = useState(name)
  const load = useCallback(() => client.skillEditor.get(current), [client, current])
  const [resource, reload] = useResource(load)
  if (resource.state === "loading") return <Spinner className="m-8 mx-auto" />
  if (resource.state === "error") return <LoadError error={resource.error} onRetry={reload} />
  const skill = resource.data
  if (skill.editable) {
    const initial = { name: skill.name, description: skill.description, body: skill.body, enabled: skill.enabled }
    return <SkillForm key={skill.name} original={skill.name} initial={initial} {...rest} />
  }
  return <ReadOnlySkill skill={skill} onCopied={setCurrent} {...rest} />
}

function ReadOnlySkill({ skill, onCopied, onChanged, onClose }: Rest & { skill: SkillDetail; onCopied: (name: string) => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const copy = async () => {
    setBusy(true)
    try {
      const copied = await client.skillEditor.copy(skill.name)
      notifySuccess(t("skills.editor.copied", { name: copied.name }))
      onChanged()
      onCopied(copied.name)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <SheetHeader>
        <SheetTitle className="flex flex-wrap items-center gap-2 font-mono">
          {skill.name}
          <Badge variant="secondary">{t(`skills.tier.${skill.tier}`)}</Badge>
        </SheetTitle>
        <SheetDescription>{skill.description}</SheetDescription>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <p className="mb-3 text-sm text-muted-foreground">{t("skills.editor.readOnly")}</p>
        <Suspense fallback={<Spinner />}>
          <SkillPreview body={skill.body} />
        </Suspense>
        {error && <FieldError>{error}</FieldError>}
      </div>
      <SheetFooter className="flex-row justify-end border-t">
        <Button variant="ghost" onClick={onClose}>
          {t("confirm.cancel")}
        </Button>
        <Button disabled={busy} onClick={() => void copy()}>
          <CopyPlusIcon />
          {t("skills.editor.copyToEdit")}
        </Button>
      </SheetFooter>
    </div>
  )
}

function SkillForm({ original, initial, taken, onChanged, onClose }: Rest & { original: string | null; initial: SkillDraft }) {
  const { t } = useTranslation()
  const client = useClient()
  const [draft, setDraft] = useState(initial)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const others = taken.filter((name) => name !== original)
  const problems = draftProblems(draft, others)
  const ready = problems.complete && !problems.name && !problems.taken && !problems.description

  const save = async () => {
    setBusy(true)
    setError(null)
    try {
      const saved = original ? await client.skillEditor.update(original, draft) : await client.skillEditor.create(draft)
      notifySuccess(t("skills.editor.saved", { name: saved.name }))
      onChanged()
      onClose()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (ready && !busy) void save()
      }}
    >
      <SheetHeader>
        <SheetTitle>{original ? t("skills.editor.editTitle", { name: original }) : t("skills.editor.newTitle")}</SheetTitle>
        <SheetDescription>{t("skills.editor.hint")}</SheetDescription>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <SkillFields draft={draft} taken={others} onChange={setDraft} />
        {error && <FieldError className="mt-3">{error}</FieldError>}
      </div>
      <SheetFooter className="flex-row justify-end border-t">
        <Button type="button" variant="ghost" onClick={onClose}>
          {t("confirm.cancel")}
        </Button>
        <Button type="submit" disabled={!ready || busy}>
          {busy ? t("users.saving") : t("users.save")}
        </Button>
      </SheetFooter>
    </form>
  )
}
