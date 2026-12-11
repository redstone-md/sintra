import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { PlusIcon, SparklesIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { useClient } from "@/features/auth/session-context"
import { ActiveSkillsCard } from "@/features/skills/active-card"
import { SkillSheet, type SkillOpen } from "@/features/skills/editor/skill-sheet"
import { InstallCard } from "@/features/skills/install-card"
import { SkillItem } from "@/features/skills/skill-item"
import type { Skill } from "@/shared/api/extensions-schema"
import { useResource } from "@/shared/lib/use-resource"
import { notifyError, notifySuccess } from "@/shared/lib/notify"
import { EmptyState } from "@/shared/ui/empty-state"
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
        icon={SparklesIcon}
        title={t("skills.title")}
        description={t("skills.hint")}
        stats={
          resource.state === "ready"
            ? [
                { label: t("dash.skills.total"), value: resource.data.length },
                { label: t("dash.skills.enabled"), value: resource.data.filter((s) => s.enabled).length, tone: "success" },
                { label: t("skills.tier.workspace"), value: resource.data.filter((s) => s.tier === "workspace").length },
                { label: t("dash.skills.modified"), value: resource.data.filter((s) => s.lock === "modified").length },
              ]
            : undefined
        }
        actions={
          <Button onClick={() => setOpen("new")}>
            <PlusIcon />
            {t("skills.new")}
          </Button>
        }
      />
      {/* The library takes the room; installing and the live state sit in a rail beside it. */}
      <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_22rem]">
        <div className="flex min-w-0 flex-col gap-4">
          {resource.state === "loading" && <PageSkeleton blocks={["h-10", "h-24", "h-24"]} />}
          {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
          {resource.state === "ready" && <SkillList skills={resource.data} onChanged={reload} onOpen={setOpen} />}
        </div>
        <div className="flex flex-col gap-4 xl:sticky xl:top-[calc(var(--header-height)+1rem)]">
          <InstallCard onInstalled={reload} />
          <ActiveSkillsCard />
        </div>
      </div>
      <SkillSheet open={open} taken={names} onChanged={reload} onClose={() => setOpen(null)} />
    </Page>
  )
}

type SkillListProps = { skills: Skill[]; onChanged: () => void; onOpen: (open: SkillOpen) => void }

const TIERS = ["all", "workspace", "user", "builtin"] as const

function SkillList({ skills, onChanged, onOpen }: SkillListProps) {
  const { t } = useTranslation()
  const client = useClient()
  const [tier, setTier] = useState<(typeof TIERS)[number]>("all")
  const shown = tier === "all" ? skills : skills.filter((skill) => skill.tier === tier)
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
      {skills.length > 0 && (
        <ToggleGroup
          type="single"
          variant="outline"
          size="sm"
          value={tier}
          onValueChange={(value) => value && setTier(value as typeof tier)}
          aria-label={t("dash.skills.filter")}
          className="self-start"
        >
          {TIERS.map((id) => (
            <ToggleGroupItem key={id} value={id} className="px-3">
              {id === "all" ? t("dash.skills.all") : t(`skills.tier.${id}`)}
              <span className="ml-1 font-mono text-xs text-muted-foreground">
                {id === "all" ? skills.length : skills.filter((skill) => skill.tier === id).length}
              </span>
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      )}
      {shown.length === 0 ? (
        <EmptyState framed icon={SparklesIcon} title={t("skills.emptyTitle")} description={t("skills.emptyText")} />
      ) : (
        <MasonryGrid columns={2}>
          {shown.map((skill) => (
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
