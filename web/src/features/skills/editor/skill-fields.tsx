import { lazy, Suspense } from "react"
import { useTranslation } from "react-i18next"

import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { Switch } from "@/components/ui/switch"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Textarea } from "@/components/ui/textarea"
import { MAX_DESCRIPTION, draftProblems } from "@/features/skills/domain/draft"
import type { SkillDraft } from "@/shared/api/extensions-schema"

const SkillPreview = lazy(() => import("@/features/skills/editor/skill-preview"))

type SkillFieldsProps = { draft: SkillDraft; taken: string[]; onChange: (draft: SkillDraft) => void }

/** Name, description, switch and the instructions with a rendered preview. */
export function SkillFields({ draft, taken, onChange }: SkillFieldsProps) {
  const { t } = useTranslation()
  const set = (patch: Partial<SkillDraft>) => onChange({ ...draft, ...patch })
  const problems = draftProblems(draft, taken)
  return (
    <FieldGroup>
      <Field data-invalid={problems.name || problems.taken || undefined}>
        <FieldLabel htmlFor="skill-name">{t("skills.editor.name")}</FieldLabel>
        <Input
          id="skill-name"
          className="font-mono"
          value={draft.name}
          spellCheck={false}
          autoCapitalize="none"
          onChange={(e) => set({ name: e.target.value })}
        />
        {problems.name && <FieldError>{t("skills.editor.nameInvalid")}</FieldError>}
        {problems.taken && <FieldError>{t("skills.editor.nameTaken")}</FieldError>}
        <FieldDescription>{t("skills.editor.nameHint")}</FieldDescription>
      </Field>
      <Field data-invalid={problems.description || undefined}>
        <FieldLabel htmlFor="skill-description">{t("skills.editor.description")}</FieldLabel>
        <Textarea id="skill-description" rows={3} value={draft.description} onChange={(e) => set({ description: e.target.value })} />
        <FieldDescription>
          {t("skills.editor.descriptionHint")} {draft.description.trim().length}/{MAX_DESCRIPTION}
        </FieldDescription>
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel htmlFor="skill-enabled">{t("skills.editor.enabled")}</FieldLabel>
          <FieldDescription>{t("skills.editor.enabledHint")}</FieldDescription>
        </FieldContent>
        <Switch id="skill-enabled" checked={draft.enabled} onCheckedChange={(enabled) => set({ enabled })} />
      </Field>
      <Tabs defaultValue="write" className="gap-2">
        <div className="flex items-center justify-between gap-2">
          <FieldLabel htmlFor="skill-body">{t("skills.editor.body")}</FieldLabel>
          <TabsList>
            <TabsTrigger value="write">{t("skills.editor.write")}</TabsTrigger>
            <TabsTrigger value="preview">{t("skills.editor.preview")}</TabsTrigger>
          </TabsList>
        </div>
        <TabsContent value="write">
          <Textarea
            id="skill-body"
            className="min-h-72 font-mono text-xs"
            value={draft.body}
            placeholder={t("skills.editor.bodyPlaceholder")}
            onChange={(e) => set({ body: e.target.value })}
          />
        </TabsContent>
        <TabsContent value="preview" className="min-h-72 rounded-md border p-3">
          <Suspense fallback={<Spinner />}>
            <SkillPreview body={draft.body || t("skills.editor.emptyBody")} />
          </Suspense>
        </TabsContent>
      </Tabs>
    </FieldGroup>
  )
}
