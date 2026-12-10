import { useState } from "react"

import { useVoices } from "@/features/settings/voices/use-voices"
import type { VoiceSettings, Voices } from "@/shared/api/voices-schema"

function settingsOf(voices: Voices): VoiceSettings {
  const defaults: VoiceSettings["defaults"] = {}
  for (const v of voices.voices) if (v.default) defaults[v.locale] = v.name
  return { defaults, rate: voices.rate }
}

/** The voice catalog and the unsaved default voices and rate; both voice cards read it. */
export function useVoiceDraft() {
  const state = useVoices()
  // Edits stay apart from the list, which polling replaces during downloads.
  const [edits, setDraft] = useState<VoiceSettings | null>(null)
  const saved = state.voices ? settingsOf(state.voices) : null
  const draft = edits ?? saved
  const dirty = draft !== null && JSON.stringify(draft) !== JSON.stringify(saved)
  const save = () => {
    if (draft) void state.save(draft).then((ok) => ok && setDraft(null))
  }
  return { ...state, draft, setDraft, dirty, saveDraft: save }
}

export type VoiceDraft = ReturnType<typeof useVoiceDraft>
