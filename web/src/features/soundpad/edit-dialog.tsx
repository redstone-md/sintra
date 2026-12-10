import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import type { Sound } from "@/shared/api/sounds-schema"
import { errorText, notifySuccess } from "@/shared/lib/notify"

/** Comma-separated words, trimmed, empties dropped. */
function words(text: string): string[] {
  return text
    .split(",")
    .map((word) => word.trim())
    .filter(Boolean)
}

type EditDialogProps = {
  sound: Sound | null
  onClose: () => void
  onSaved: () => void
}

/** Rename a sound and set the aliases and tags it is found by. */
export function EditDialog({ sound, onClose, onSaved }: EditDialogProps) {
  return (
    <Dialog open={sound !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent>
        {sound && <EditForm key={sound.id} sound={sound} onClose={onClose} onSaved={onSaved} />}
      </DialogContent>
    </Dialog>
  )
}

function EditForm({ sound, onClose, onSaved }: { sound: Sound; onClose: () => void; onSaved: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [name, setName] = useState(sound.name)
  const [aliases, setAliases] = useState(sound.aliases.join(", "))
  const [tags, setTags] = useState(sound.tags.join(", "))
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const save = async () => {
    setBusy(true)
    setError(null)
    try {
      const saved = await client.updateSound(sound.id, {
        name: name.trim(),
        aliases: words(aliases),
        tags: words(tags),
      })
      notifySuccess(t("soundpad.editor.saved", { name: saved.name }))
      onSaved()
      onClose()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (name.trim()) void save()
      }}
    >
      <DialogHeader>
        <DialogTitle>{t("soundpad.editor.title", { name: sound.name })}</DialogTitle>
        <DialogDescription>{t("soundpad.editor.hint")}</DialogDescription>
      </DialogHeader>
      <FieldGroup>
        <Field data-invalid={error ? true : undefined}>
          <FieldLabel htmlFor="sound-name">{t("soundpad.editor.name")}</FieldLabel>
          <Input id="sound-name" value={name} onChange={(e) => setName(e.target.value)} />
          {error && <FieldError>{error}</FieldError>}
        </Field>
        <Field>
          <FieldLabel htmlFor="sound-aliases">{t("soundpad.editor.aliases")}</FieldLabel>
          <Input id="sound-aliases" value={aliases} onChange={(e) => setAliases(e.target.value)} />
        </Field>
        <Field>
          <FieldLabel htmlFor="sound-tags">{t("soundpad.editor.tags")}</FieldLabel>
          <Input id="sound-tags" value={tags} onChange={(e) => setTags(e.target.value)} />
        </Field>
      </FieldGroup>
      <DialogFooter>
        <Button type="button" variant="ghost" onClick={onClose}>
          {t("soundpad.editor.cancel")}
        </Button>
        <Button type="submit" disabled={busy || !name.trim()}>
          {busy && <Spinner />}
          {t("soundpad.editor.save")}
        </Button>
      </DialogFooter>
    </form>
  )
}
