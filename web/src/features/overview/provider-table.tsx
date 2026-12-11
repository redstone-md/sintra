import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import type { Provider } from "@/shared/api/schema"
import { hostOf } from "@/shared/lib/format"
import { StatusDot } from "@/shared/ui/status-dot"

export function ProviderTable({ providers, className }: { providers: Provider[]; className?: string }) {
  const { t } = useTranslation()
  return (
    <Card className={className}>
      <CardHeader>
        <CardTitle>{t("overview.chain")}</CardTitle>
        <CardDescription>{t("overview.chainHint")}</CardDescription>
        <CardAction>
          <Button variant="ghost" size="sm" asChild>
            <a href="#/settings">{t("overviewCards.configure")}</a>
          </Button>
        </CardAction>
      </CardHeader>
      {/* The endpoint column shows only when the tile is wide enough, whatever the screen. */}
      <CardContent className="@container">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-8">{t("overview.colOrder")}</TableHead>
              <TableHead>{t("overview.colName")}</TableHead>
              <TableHead>{t("overview.colModel")}</TableHead>
              <TableHead className="hidden @xl:table-cell">{t("overview.colEndpoint")}</TableHead>
              <TableHead className="text-right">{t("overview.colKey")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {providers.map((provider, index) => (
              <TableRow key={provider.name}>
                <TableCell className="font-mono text-xs text-muted-foreground tabular-nums">{index + 1}</TableCell>
                <TableCell className="font-medium">{provider.name}</TableCell>
                <TableCell className="max-w-24 truncate font-mono text-xs @md:max-w-48" title={provider.model}>
                  {provider.model}
                </TableCell>
                <TableCell className="hidden font-mono text-xs text-muted-foreground @xl:table-cell">
                  {hostOf(provider.base_url)}
                </TableCell>
                <TableCell className="text-right">
                  <KeyBadge provider={provider} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </CardContent>
    </Card>
  )
}

function KeyBadge({ provider }: { provider: Provider }) {
  const { t } = useTranslation()
  if (provider.kind === "chatgpt") return <Badge variant="outline">{t("chatgpt.badge")}</Badge>
  if (!provider.api_key_env) return <Badge variant="outline">{t("overview.keyNone")}</Badge>
  if (provider.key_source)
    return (
      <Badge variant="outline" className="gap-1.5" title={t(`keySource.${provider.key_source}`)}>
        <StatusDot tone="success" />
        {t("overview.keySet")}
      </Badge>
    )
  return (
    <Badge variant="outline" className="gap-1.5" title={t("overview.keyMissingTitle", { env: provider.api_key_env })}>
      <StatusDot tone="danger" />
      {t("overview.keyMissing")}
    </Badge>
  )
}
