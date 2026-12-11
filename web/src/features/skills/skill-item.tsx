import { useTranslation } from "react-i18next"
import { CopyIcon, EyeIcon, PencilIcon, Trash2Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Item, ItemActions, ItemContent, ItemDescription, ItemFooter, ItemTitle } from "@/components/ui/item"
import type { Skill } from "@/shared/api/extensions-schema"
import { ConfirmAction } from "@/shared/ui/confirm-action"

type SkillItemProps = {
  skill: Skill
  onOpen: () => void
  onDuplicate: () => void
  onRemove: () => void
}

/** One skill: where it comes from, whether it is on, and what can be done with it. */
export function SkillItem({ skill, onOpen, onDuplicate, onRemove }: SkillItemProps) {
  const { t } = useTranslation()
  const removable = skill.editable || skill.tier === "user"
  return (
    <Item variant="outline" className="bg-card">
      <ItemContent className="min-w-0">
        <ItemTitle className="flex flex-wrap items-center gap-2">
          <button type="button" className="font-mono hover:underline focus-visible:underline" onClick={onOpen}>
            {skill.name}
          </button>
          <Badge variant="secondary">{t(`skills.tier.${skill.tier}`)}</Badge>
          {!skill.enabled && <Badge variant="outline">{t("skills.off")}</Badge>}
          {skill.lock !== "unlocked" && (
            <Badge variant={skill.lock === "verified" ? "outline" : "destructive"}>{t(`skills.lock.${skill.lock}`)}</Badge>
          )}
        </ItemTitle>
        <ItemDescription className="line-clamp-3">{skill.description}</ItemDescription>
        {skill.source && <p className="font-mono text-xs break-all text-muted-foreground">{skill.source}</p>}
      </ItemContent>
      <ItemFooter className="justify-end">
        <ItemActions>
          <Button variant="ghost" size="sm" onClick={onOpen}>
            {skill.editable ? <PencilIcon /> : <EyeIcon />}
            {skill.editable ? t("skills.edit") : t("skills.view")}
          </Button>
          <Button variant="ghost" size="icon-sm" aria-label={t("skills.duplicate")} title={t("skills.duplicate")} onClick={onDuplicate}>
            <CopyIcon />
          </Button>
          {removable && (
            <ConfirmAction
              destructive
              title={t("skills.removeTitle", { name: skill.name })}
              description={skill.editable ? t("skills.removeWorkspace") : t("skills.removeInstalled")}
              confirmLabel={t("skills.remove")}
              onConfirm={onRemove}
            >
              <Button variant="ghost" size="icon-sm" aria-label={t("skills.remove")} title={t("skills.remove")}>
                <Trash2Icon />
              </Button>
            </ConfirmAction>
          )}
        </ItemActions>
      </ItemFooter>
    </Item>
  )
}
