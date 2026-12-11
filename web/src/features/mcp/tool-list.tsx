import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ChevronDownIcon } from "lucide-react"
import { cn } from "cn"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Switch } from "@/components/ui/switch"
import type { McpServer } from "@/shared/api/extensions-schema"

// Enough to recognise a server at a glance; the rest unfolds on request so cards stay comparable in height.
const PREVIEW = 5

type ToolListProps = { tools: McpServer["tools"]; busy: boolean; onToggle: (original: string, enabled: boolean) => void }

/** A server's tools as a compact list with a switch each, folded after the first few. */
export function ToolList({ tools, busy, onToggle }: ToolListProps) {
  const { t } = useTranslation()
  const [all, setAll] = useState(false)
  if (tools.length === 0) {
    return <p className="rounded-lg border border-dashed p-4 text-center text-sm text-muted-foreground">{t("mcp.noTools")}</p>
  }
  const shown = all ? tools : tools.slice(0, PREVIEW)
  return (
    <div className="flex flex-col">
      <ul className="divide-y rounded-lg border">
        {shown.map((tool) => (
          <li key={tool.name} className={cn("flex items-center gap-3 px-3 py-2", !tool.enabled && "opacity-60")}>
            <div className="flex min-w-0 flex-1 flex-col">
              <span className="truncate font-mono text-xs font-medium" title={tool.name}>
                {tool.original}
              </span>
              <span className="line-clamp-1 text-xs text-muted-foreground" title={tool.description}>
                {tool.description}
              </span>
            </div>
            <Badge variant="secondary" className="shrink-0">
              {t(`mcp.sheet.risks.${tool.risk}`)}
            </Badge>
            <Switch
              aria-label={t("mcp.toolToggle", { name: tool.name })}
              checked={tool.enabled}
              disabled={busy}
              onCheckedChange={(on) => onToggle(tool.original, on)}
            />
          </li>
        ))}
      </ul>
      {tools.length > PREVIEW && (
        <Button variant="ghost" size="sm" className="mt-1 self-start" aria-expanded={all} onClick={() => setAll(!all)}>
          <ChevronDownIcon className={cn("transition-transform", all && "rotate-180")} />
          {all ? t("dash.mcp.fewer") : t("dash.mcp.allTools", { count: tools.length })}
        </Button>
      )}
    </div>
  )
}
