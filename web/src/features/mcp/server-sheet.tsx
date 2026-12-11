import { useState } from "react"
import { useTranslation } from "react-i18next"
import { PlugZapIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { ProbeResult } from "@/features/mcp/probe-result"
import { SERVER_NAME, secretRefs, toConfig, type ServerDraft } from "@/features/mcp/server-draft"
import { BehaviourFields, TransportFields } from "@/features/mcp/server-fields"
import { KeyField } from "@/features/settings/keys/key-field"
import type { McpView, Probe } from "@/shared/api/extensions-schema"
import type { KeySource } from "@/shared/api/schema"

type ServerSheetProps = {
  /** The draft and the name it is saved under; `null` closes the sheet. */
  editing: { draft: ServerDraft; original: string | null } | null
  takenNames: string[]
  secretSources: Record<string, KeySource>
  onSaved: (view: McpView) => void
  onClose: () => void
}

export function ServerSheet({ editing, onClose, ...rest }: ServerSheetProps) {
  return (
    <Sheet open={editing !== null} onOpenChange={(open) => !open && onClose()}>
      <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-lg">
        {editing && (
          <ServerForm key={editing.original ?? "new"} initial={editing.draft} original={editing.original} onClose={onClose} {...rest} />
        )}
      </SheetContent>
    </Sheet>
  )
}

type FormProps = Omit<ServerSheetProps, "editing"> & { initial: ServerDraft; original: string | null }

function ServerForm({ initial, original, takenNames, secretSources, onSaved, onClose }: FormProps) {
  const { t } = useTranslation()
  const client = useClient()
  const [draft, setDraft] = useState(initial)
  const [busy, setBusy] = useState<"save" | "test" | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [probe, setProbe] = useState<Probe | string | null>(null)
  const [sources, setSources] = useState(secretSources)
  const set = (patch: Partial<ServerDraft>) => setDraft((current) => ({ ...current, ...patch }))
  const name = draft.name.trim()
  const nameValid = SERVER_NAME.test(name) && name.length <= 32
  const nameTaken = name !== original && takenNames.includes(name)
  const target = draft.transport === "stdio" ? draft.command.trim() : draft.url.trim()
  const complete = nameValid && !nameTaken && target !== ""

  const run = async (kind: "save" | "test") => {
    setBusy(kind)
    setError(null)
    try {
      if (kind === "save") onSaved(await client.saveMcpServer(original ?? name, toConfig(draft)))
      else setProbe(await client.testMcpServer(toConfig(draft)))
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e)
      if (kind === "save") setError(message)
      else setProbe(message)
    } finally {
      setBusy(null)
    }
  }

  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (complete) void run("save")
      }}
    >
      <SheetHeader>
        <SheetTitle>{original ? t("mcp.sheet.editTitle", { name: original }) : t("mcp.sheet.addTitle")}</SheetTitle>
        <SheetDescription>{t("mcp.sheet.hint")}</SheetDescription>
      </SheetHeader>
      <div className="flex-1 overflow-y-auto px-4 pb-4">
        <FieldGroup>
          <Field data-invalid={(name !== "" && (!nameValid || nameTaken)) || undefined}>
            <FieldLabel htmlFor="mcp-name">{t("mcp.sheet.name")}</FieldLabel>
            <Input id="mcp-name" value={draft.name} onChange={(e) => set({ name: e.target.value })} />
            {name !== "" && !nameValid && <FieldError>{t("mcp.sheet.nameInvalid")}</FieldError>}
            {nameTaken && <FieldError>{t("mcp.sheet.nameTaken")}</FieldError>}
            <FieldDescription>{t("mcp.sheet.nameHint")}</FieldDescription>
          </Field>
          <TransportFields draft={draft} set={set} />
          {secretRefs(draft).map((secret) => (
            <KeyField
              key={secret}
              id={`mcp-secret-${secret}`}
              env={secret}
              source={sources[secret] ?? null}
              onStored={(env, stored) => setSources((s) => ({ ...s, [env]: stored ? "file" : null }))}
            />
          ))}
          <FieldSeparator />
          <BehaviourFields draft={draft} set={set} />
          {error && <FieldError>{error}</FieldError>}
        </FieldGroup>
      </div>
      <SheetFooter className="flex-row flex-wrap items-center justify-end border-t">
        <div className="mr-auto flex min-w-0 flex-1 flex-col items-start gap-1">
          <Button type="button" variant="outline" size="sm" disabled={!target || busy !== null} onClick={() => void run("test")}>
            {busy === "test" ? <Spinner /> : <PlugZapIcon />}
            {t("mcp.test")}
          </Button>
          <ProbeResult probe={probe} />
        </div>
        <Button type="button" variant="ghost" onClick={onClose}>
          {t("mcp.sheet.cancel")}
        </Button>
        <Button type="submit" disabled={!complete || busy !== null}>
          {busy === "save" ? t("mcp.sheet.saving") : t("mcp.sheet.save")}
        </Button>
      </SheetFooter>
    </form>
  )
}
