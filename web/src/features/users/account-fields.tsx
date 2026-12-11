import { useTranslation } from "react-i18next"
import { PlusIcon, XIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { FieldError } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { CHANNELS, accountValid, type AccountDraft } from "@/features/users/domain/person-draft"

type AccountFieldsProps = {
  value: AccountDraft[]
  onChange: (accounts: AccountDraft[]) => void
}

/** One row per linked account: the channel and the platform user id. */
export function AccountFields({ value, onChange }: AccountFieldsProps) {
  const { t } = useTranslation()
  const set = (index: number, patch: Partial<AccountDraft>) =>
    onChange(value.map((account, i) => (i === index ? { ...account, ...patch } : account)))
  const channels = (current: string) => [...new Set([...CHANNELS, current])]

  return (
    <div className="flex flex-col gap-2">
      {value.map((account, index) => (
        <div key={index} className="flex flex-col gap-1">
          <div className="flex items-center gap-2">
            <Select value={account.channel} onValueChange={(channel) => set(index, { channel })}>
              <SelectTrigger aria-label={t("users.person.channel")} className="w-32 shrink-0">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {channels(account.channel).map((channel) => (
                  <SelectItem key={channel} value={channel}>
                    {t(`users.channel.${channel}`, { defaultValue: channel })}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Input
              aria-label={t("users.person.userId")}
              aria-invalid={!accountValid(account) || undefined}
              inputMode={account.channel === "telegram" || account.channel === "discord" ? "numeric" : undefined}
              placeholder={t("users.person.userIdPlaceholder")}
              className="font-mono"
              value={account.user}
              onChange={(e) => set(index, { user: e.target.value })}
            />
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("users.person.unlink")}
              title={t("users.person.unlink")}
              onClick={() => onChange(value.filter((_, i) => i !== index))}
            >
              <XIcon />
            </Button>
          </div>
          {!accountValid(account) && <FieldError>{t("users.person.userIdInvalid")}</FieldError>}
        </div>
      ))}
      <Button
        variant="outline"
        size="sm"
        className="self-start"
        onClick={() => onChange([...value, { channel: "telegram", user: "" }])}
      >
        <PlusIcon />
        {t("users.person.link")}
      </Button>
    </div>
  )
}
