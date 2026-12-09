import { useTranslation } from "react-i18next"
import { BotIcon, CircleCheckIcon, CircleDashedIcon, ZapIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardHeader, CardTitle, CardAction } from "@/components/ui/card"
import { Item, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "@/components/ui/item"
import { IntentSummary } from "@/features/playground/intent-summary"
import type { ParseResult } from "@/shared/api/schema"

export function ParseResultCard({ result }: { result: ParseResult }) {
  const { t } = useTranslation()
  return (
    <Card>
      <CardHeader>
        <CardTitle className="font-mono text-base">{result.text || "—"}</CardTitle>
        <CardAction>
          <Badge variant={result.addressed ? "default" : "outline"}>
            {result.addressed ? <CircleCheckIcon /> : <CircleDashedIcon />}
            {result.addressed ? t("playground.addressed") : t("playground.notAddressed")}
          </Badge>
        </CardAction>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <ItemGroup>
          <Item variant="muted">
            <ItemMedia variant="icon">{result.fast_intent ? <ZapIcon /> : <BotIcon />}</ItemMedia>
            <ItemContent>
              <ItemTitle>{t("playground.intent")}</ItemTitle>
              <div className="text-sm">
                {result.fast_intent ? (
                  <IntentSummary intent={result.fast_intent} />
                ) : (
                  <ItemDescription>{t("playground.agent")}</ItemDescription>
                )}
              </div>
            </ItemContent>
          </Item>
        </ItemGroup>
        <details className="text-sm">
          <summary className="cursor-pointer text-muted-foreground">{t("playground.raw")}</summary>
          <pre className="mt-2 overflow-x-auto rounded-md bg-muted p-3 font-mono text-xs">
            {JSON.stringify(result, null, 2)}
          </pre>
        </details>
      </CardContent>
    </Card>
  )
}
