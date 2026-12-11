import { useTranslation } from "react-i18next"
import { CrownIcon, ExternalLinkIcon } from "lucide-react"

import { FieldDescription, FieldGroup } from "@/components/ui/field"
import { KeyField } from "@/features/settings/keys/key-field"
import type { KeySources } from "@/features/settings/domain/draft"
import type { ConfigView } from "@/shared/api/schema"
import { docsPage } from "@/shared/lib/docs"
import { SettingsCard } from "@/shared/ui/settings-card"

type LichessCardProps = {
  lichess: ConfigView["lichess"]
  keySources: KeySources
  onKeyChange: (env: string, stored: boolean) => void
}

/** The Lichess token; `[lichess]` itself stays in sintra.toml. */
export function LichessCard({ lichess, keySources, onKeyChange }: LichessCardProps) {
  const { t } = useTranslation()
  return (
    <SettingsCard icon={CrownIcon} title={t("settings.lichess.title")} description={t("settings.lichess.description")}>
      <FieldGroup>
        <FieldDescription>{lichess.enabled ? t("settings.lichess.on") : t("settings.lichess.off")}</FieldDescription>
        <KeyField
          id="lichess-token"
          noun="tokens"
          env={lichess.token_name}
          source={keySources[lichess.token_name] ?? null}
          onStored={onKeyChange}
        />
        <FieldDescription>
          {t("settings.lichess.tokenHint")}{" "}
          <a href={docsPage("lichess.md")} target="_blank" rel="noreferrer">
            {t("settings.lichess.guide")}
            <ExternalLinkIcon className="ml-1 inline size-3" aria-hidden />
          </a>
        </FieldDescription>
      </FieldGroup>
    </SettingsCard>
  )
}
