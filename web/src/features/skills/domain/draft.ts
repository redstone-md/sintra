import type { SkillDraft } from "@/shared/api/extensions-schema"

/** Same rules as the gateway: letters and digits in groups joined by single hyphens. */
export const SKILL_NAME = /^[A-Za-z0-9]+(-[A-Za-z0-9]+)*$/
export const MAX_DESCRIPTION = 1024
const RESERVED = ["install", "active"]

export function draftProblems(draft: SkillDraft, taken: string[]) {
  const name = draft.name.trim()
  return {
    name: name !== "" && (!SKILL_NAME.test(name) || name.length > 64 || RESERVED.includes(name)),
    taken: taken.includes(name),
    description: draft.description.trim().length > MAX_DESCRIPTION,
    complete: name !== "" && draft.description.trim() !== "" && draft.body.trim() !== "",
  }
}
