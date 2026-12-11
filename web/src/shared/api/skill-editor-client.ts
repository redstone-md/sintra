import { HttpClient } from "@/shared/api/http"
import { skillDetailSchema, type SkillDetail, type SkillDraft } from "@/shared/api/extensions-schema"

const path = (name: string) => `/api/v1/skills/${encodeURIComponent(name)}`

/** One skill with its instructions; create, save and copy workspace skills. */
export class SkillEditorClient extends HttpClient {
  get(name: string): Promise<SkillDetail> {
    return this.request(path(name), skillDetailSchema)
  }

  create(draft: SkillDraft): Promise<SkillDetail> {
    return this.request("/api/v1/skills", skillDetailSchema, { method: "POST", body: JSON.stringify(draft) })
  }

  /** Saves `name`; a different `draft.name` renames it. */
  update(name: string, draft: SkillDraft): Promise<SkillDetail> {
    return this.request(path(name), skillDetailSchema, { method: "PUT", body: JSON.stringify(draft) })
  }

  /** Copies any skill into the workspace; without `newName` the copy overrides the original. */
  copy(name: string, newName?: string): Promise<SkillDetail> {
    return this.request(`${path(name)}/copy`, skillDetailSchema, {
      method: "POST",
      body: JSON.stringify(newName ? { name: newName } : {}),
    })
  }
}
