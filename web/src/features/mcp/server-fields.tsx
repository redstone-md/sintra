import { useTranslation } from "react-i18next"

import { Field, FieldContent, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Switch } from "@/components/ui/switch"
import { Textarea } from "@/components/ui/textarea"
import { RISKS, type ServerDraft } from "@/features/mcp/server-draft"

type FieldsProps = { draft: ServerDraft; set: (patch: Partial<ServerDraft>) => void }

/** Command, arguments and environment, or URL and headers. */
export function TransportFields({ draft, set }: FieldsProps) {
  const { t } = useTranslation()
  return (
    <>
      <Field>
        <FieldLabel htmlFor="mcp-transport">{t("mcp.sheet.transport")}</FieldLabel>
        <Select value={draft.transport} onValueChange={(transport: "stdio" | "http") => set({ transport })}>
          <SelectTrigger id="mcp-transport" className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="stdio">{t("mcp.sheet.stdio")}</SelectItem>
            <SelectItem value="http">{t("mcp.sheet.http")}</SelectItem>
          </SelectContent>
        </Select>
      </Field>
      {draft.transport === "stdio" ? (
        <>
          <Field>
            <FieldLabel htmlFor="mcp-command">{t("mcp.sheet.command")}</FieldLabel>
            <Input
              id="mcp-command"
              className="font-mono text-xs"
              placeholder="npx"
              value={draft.command}
              onChange={(e) => set({ command: e.target.value })}
            />
            <FieldDescription>{t("mcp.heavy")}</FieldDescription>
          </Field>
          <TextField id="mcp-args" label={t("mcp.sheet.args")} value={draft.args} onChange={(args) => set({ args })} />
          <TextField id="mcp-env" label={t("mcp.sheet.env")} value={draft.env} onChange={(env) => set({ env })} />
          <Field>
            <FieldLabel htmlFor="mcp-env-file">{t("mcp.sheet.envFile")}</FieldLabel>
            <Input
              id="mcp-env-file"
              className="font-mono text-xs"
              value={draft.envFile}
              onChange={(e) => set({ envFile: e.target.value })}
            />
            <FieldDescription>{t("mcp.sheet.envFileHint")}</FieldDescription>
          </Field>
        </>
      ) : (
        <>
          <Field>
            <FieldLabel htmlFor="mcp-url">{t("mcp.sheet.url")}</FieldLabel>
            <Input
              id="mcp-url"
              className="font-mono text-xs"
              placeholder="https://example.com/mcp"
              value={draft.url}
              onChange={(e) => set({ url: e.target.value })}
            />
          </Field>
          <TextField
            id="mcp-headers"
            label={t("mcp.sheet.headers")}
            hint={t("mcp.sheet.headersHint")}
            value={draft.headers}
            onChange={(headers) => set({ headers })}
          />
        </>
      )}
    </>
  )
}

/** Switches, timeout, capability and risk. */
export function BehaviourFields({ draft, set }: FieldsProps) {
  const { t } = useTranslation()
  const toggle = (id: string, key: "enabled" | "hidden" | "deferred", label: string, hint?: string) => (
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel htmlFor={id}>{label}</FieldLabel>
        {hint && <FieldDescription>{hint}</FieldDescription>}
      </FieldContent>
      <Switch id={id} checked={draft[key]} onCheckedChange={(on) => set({ [key]: on })} />
    </Field>
  )
  return (
    <>
      {toggle("mcp-enabled", "enabled", t("mcp.sheet.enabled"))}
      {toggle("mcp-hidden", "hidden", t("mcp.sheet.hiddenLabel"), t("mcp.sheet.hiddenHint"))}
      {toggle("mcp-deferred", "deferred", t("mcp.sheet.deferredLabel"), t("mcp.sheet.deferredHint"))}
      <Field>
        <FieldLabel htmlFor="mcp-timeout">{t("mcp.sheet.timeout")}</FieldLabel>
        <Input
          id="mcp-timeout"
          type="number"
          min={1}
          max={600}
          value={draft.timeout}
          onChange={(e) => set({ timeout: Number(e.target.value) })}
        />
      </Field>
      <Field>
        <FieldLabel htmlFor="mcp-capability">{t("mcp.sheet.capability")}</FieldLabel>
        <Input
          id="mcp-capability"
          className="font-mono text-xs"
          placeholder={`mcp.${draft.name || "name"}`}
          value={draft.capability}
          onChange={(e) => set({ capability: e.target.value })}
        />
        <FieldDescription>{t("mcp.sheet.capabilityHint", { name: draft.name || "name" })}</FieldDescription>
      </Field>
      <Field>
        <FieldLabel htmlFor="mcp-risk">{t("mcp.sheet.risk")}</FieldLabel>
        <Select value={draft.risk} onValueChange={(risk: ServerDraft["risk"]) => set({ risk })}>
          <SelectTrigger id="mcp-risk" className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {RISKS.map((risk) => (
              <SelectItem key={risk} value={risk}>
                {t(`mcp.sheet.risks.${risk}`)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </Field>
    </>
  )
}

type TextFieldProps = { id: string; label: string; hint?: string; value: string; onChange: (value: string) => void }

function TextField({ id, label, hint, value, onChange }: TextFieldProps) {
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Textarea id={id} rows={3} className="font-mono text-xs" value={value} onChange={(e) => onChange(e.target.value)} />
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
}
