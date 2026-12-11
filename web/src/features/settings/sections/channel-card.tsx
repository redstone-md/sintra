import { useTranslation } from "react-i18next"
import { CircleAlertIcon, ExternalLinkIcon, HeadphonesIcon, SendIcon, type LucideIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldSeparator } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { ChannelStateBadge } from "@/features/channels/channel-state-badge"
import type { ChannelStatusFeed } from "@/features/channels/use-channel-status"
import type { KeySources } from "@/features/settings/domain/draft"
import { KeyField } from "@/features/settings/keys/key-field"
import type { ChannelId } from "@/shared/api/schema"
import { docsPage } from "@/shared/lib/docs"
import { SettingsCard } from "@/shared/ui/settings-card"

const ICONS: Record<ChannelId, LucideIcon> = { telegram: SendIcon, discord: HeadphonesIcon }

type ChannelCardProps = {
  id: ChannelId
  enabled: boolean
  /** The switch as saved; the live state describes only that. */
  savedEnabled: boolean
  tokenName: string
  keySources: KeySources
  feed: ChannelStatusFeed
  onToggle: (enabled: boolean) => void
  onKeyChange: (env: string, stored: boolean) => void
}

/** One chat channel: the Connect switch, its bot token and the live state. */
export function ChannelCard({ id, enabled, savedEnabled, tokenName, keySources, feed, onToggle, onKeyChange }: ChannelCardProps) {
  const { t } = useTranslation()
  const status = feed.channels?.find((channel) => channel.id === id) ?? null
  const titleId = `channel-${id}-title`
  return (
    // Both cards have the same controls; the group name tells them apart.
    <SettingsCard
      role="group"
      aria-labelledby={titleId}
      titleId={titleId}
      icon={ICONS[id]}
      title={t(`channels.names.${id}`)}
      description={t(`settings.channels.${id}.description`)}
      action={<ChannelStateBadge state={status?.state ?? null} />}
    >
      <FieldGroup className="gap-4">
        {status?.state === "error" && status.detail && (
          <Alert variant="destructive">
            <CircleAlertIcon />
            <AlertTitle>{t("settings.channels.errorTitle")}</AlertTitle>
            <AlertDescription>{status.detail}</AlertDescription>
          </Alert>
        )}
        <Field orientation="horizontal">
          <FieldContent>
            <FieldLabel htmlFor={`channel-${id}`}>{t("settings.channels.enabled")}</FieldLabel>
            <FieldDescription>
              {status && enabled === savedEnabled
                ? t(`channels.hints.${status.state}`)
                : t("settings.channels.enabledHint")}
            </FieldDescription>
          </FieldContent>
          <Switch id={`channel-${id}`} checked={enabled} onCheckedChange={onToggle} />
        </Field>
        <FieldSeparator />
        <KeyField
          id={`channel-${id}-token`}
          noun="tokens"
          env={tokenName}
          source={keySources[tokenName] ?? null}
          onStored={onKeyChange}
        />
        <FieldDescription>
          {t(`settings.channels.${id}.tokenHint`)}{" "}
          <a href={docsPage("channels.md", id)} target="_blank" rel="noreferrer">
            {t("settings.channels.guide")}
            <ExternalLinkIcon className="ml-1 inline size-3" aria-hidden />
          </a>
        </FieldDescription>
      </FieldGroup>
    </SettingsCard>
  )
}
