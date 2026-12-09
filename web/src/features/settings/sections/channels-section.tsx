import { useTranslation } from "react-i18next"
import { CircleAlertIcon, ExternalLinkIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldSeparator } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { ChannelStateBadge } from "@/features/channels/channel-state-badge"
import type { ChannelStatusFeed } from "@/features/channels/use-channel-status"
import { CHANNELS, type Draft, type KeySources } from "@/features/settings/domain/draft"
import { KeyField } from "@/features/settings/keys/key-field"
import type { ChannelId, ConfigView } from "@/shared/api/schema"
import { docsPage } from "@/shared/lib/docs"

type ChannelsSectionProps = {
  channels: Draft["channels"]
  saved: ConfigView["channels"]
  keySources: KeySources
  feed: ChannelStatusFeed
  onChange: (channels: Draft["channels"]) => void
  onKeyChange: (env: string, stored: boolean) => void
}

export function ChannelsSection({ channels, saved, keySources, feed, onChange, onKeyChange }: ChannelsSectionProps) {
  const { t } = useTranslation()
  return (
    <div className="grid gap-4 @5xl/main:grid-cols-2">
      {feed.stale && (
        <p className="text-muted-foreground text-xs @5xl/main:col-span-2">{t("channels.stale")}</p>
      )}
      {CHANNELS.map((id) => (
        <ChannelCard
          key={id}
          id={id}
          enabled={channels[id].enabled}
          savedEnabled={saved[id].enabled}
          tokenName={saved[id].token_name}
          keySources={keySources}
          feed={feed}
          onToggle={(enabled) => onChange({ ...channels, [id]: { enabled } })}
          onKeyChange={(env, stored) => {
            onKeyChange(env, stored)
            feed.refresh()
          }}
        />
      ))}
    </div>
  )
}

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

function ChannelCard({ id, enabled, savedEnabled, tokenName, keySources, feed, onToggle, onKeyChange }: ChannelCardProps) {
  const { t } = useTranslation()
  const status = feed.channels?.find((channel) => channel.id === id) ?? null
  const titleId = `channel-${id}-title`
  return (
    // Both cards have the same controls; the group name tells them apart.
    <Card role="group" aria-labelledby={titleId}>
      <CardHeader>
        <CardTitle id={titleId}>{t(`channels.names.${id}`)}</CardTitle>
        <CardDescription>{t(`settings.channels.${id}.description`)}</CardDescription>
        <CardAction>
          <ChannelStateBadge state={status?.state ?? null} />
        </CardAction>
      </CardHeader>
      <CardContent>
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
      </CardContent>
    </Card>
  )
}
