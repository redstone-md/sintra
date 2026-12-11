import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { PlusIcon, SparklesIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { useClient } from "@/features/auth/session-context"
import { ActiveSkillsCard } from "@/features/skills/active-card"
import { SkillSheet, type SkillOpen } from "@/features/skills/editor/skill-sheet"
import { InstallCard } from "@/features/skills/install-card"
import { SkillItem } from "@/features/skills/skill-item"
import type { Skill } from "@/shared/api/extensions-schema"
import { useResource } from "@/shared/lib/use-resource"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"
import { MasonryGrid } from "@/shared/ui/masonry-grid"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** Skills from the workspace, the data directory and the builtins: write, edit, install and remove. */
export function SkillsPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.skills(), [client])
  const [resource, reload] = useResource(load)
  // Lives above the list, which unmounts while the list reloads after a save.
  const [open, setOpen] = useState<SkillOpen>(null)
  const names = resource.state === "ready" ? resource.data.map((s) => s.name) : []

  return (
    <Page>
      <PageHeader
        title={t("skills.title")}
        description={t("skills.hint")}
        actions={
          <Button onClick={() => setOpen("new")}>
            <PlusIcon />
            {t("skills.new")}
          </Button>
        }
      />
      {/* The two tools side by side above the collection, which packs as masonry. */}
      <BentoGrid>
        <BentoTile size="wide">
          <InstallCard onInstalled={reload} />
        </BentoTile>
        <BentoTile size="wide">
          <ActiveSkillsCard />
        </BentoTile>
      </BentoGrid>
      {resource.state === "loading" && <PageSkeleton blocks={["h-20", "h-20", "h-20"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <SkillList skills={resource.data} onChanged={reload} onOpen={setOpen} />}
      <SkillSheet open={open} taken={names} onChanged={reload} onClose={() => setOpen(null)} />
    </Page>
  )
}

type SkillListProps = { skills: Skill[]; onChanged: () => void; onOpen: (open: SkillOpen) => void }

function SkillList({ skills, onChanged, onOpen }: SkillListProps) {
  const { t } = useTranslation()
  const client = useClient()
  const names = skills.map((s) => s.name)

  const remove = async (name: string) => {
    try {
      await client.removeSkill(name)
      notifySuccess(t("toast.skillRemoved", { name }))
      onChanged()
    } catch (e) {
      notifyError(e)
    }
  }
  const duplicate = async (name: string) => {
    let copy = `${name}-copy`
    for (let n = 2; names.includes(copy); n++) copy = `${name}-copy-${n}`
    try {
      await client.skillEditor.copy(name, copy)
      onChanged()
      onOpen({ name: copy })
    } catch (e) {
      notifyError(e)
    }
  }
  return (
    <>
      {skills.length === 0 ? (
        <EmptyState framed icon={SparklesIcon} title={t("skills.emptyTitle")} description={t("skills.emptyText")} />
      ) : (
        <MasonryGrid>
          {skills.map((skill) => (
            <SkillItem
              key={skill.name}
              skill={skill}
              onOpen={() => onOpen({ name: skill.name })}
              onDuplicate={() => void duplicate(skill.name)}
              onRemove={() => void remove(skill.name)}
            />
          ))}
        </MasonryGrid>
      )}
    </>
  )
}
