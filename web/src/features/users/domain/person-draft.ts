import type { Person, UnknownAccount } from "@/shared/api/users-schema"

/** Channels Sintra has adapters for; an account on another one is typed as `<channel>:<id>`. */
export const CHANNELS = ["telegram", "discord"] as const

/** Ids and roles the gateway accepts for new entries. */
export const ID_PATTERN = /^[a-z0-9][a-z0-9_-]{0,31}$/

export type AccountDraft = { channel: string; user: string }

export type PersonDraft = {
  id: string
  name: string
  roles: string[]
  /** `""` follows the language of each message. */
  locale: "" | "ru" | "en"
  timezone: string
  accounts: AccountDraft[]
}

export function splitAccount(account: string): AccountDraft {
  const at = account.indexOf(":")
  return at < 0 ? { channel: "telegram", user: account } : { channel: account.slice(0, at), user: account.slice(at + 1) }
}

export function toDraft(person: Person): PersonDraft {
  return {
    id: person.id,
    name: person.name ?? "",
    roles: person.roles,
    locale: person.locale ?? "",
    timezone: person.timezone ?? "",
    accounts: person.accounts.map(splitAccount),
  }
}

/** A new person, prefilled from an account that wrote to Sintra. */
export function newDraft(from?: UnknownAccount): PersonDraft {
  const name = from?.name.trim() ?? ""
  // Names in Cyrillic give no Latin id, so the account stands in.
  const id = suggestId(name) || (from ? suggestId(from.account) : "")
  return {
    id,
    name,
    roles: ["member"],
    locale: "",
    timezone: "",
    accounts: from ? [splitAccount(from.account)] : [{ channel: "telegram", user: "" }],
  }
}

/** A lowercase id from a display name, empty when it has no Latin letters or digits. */
function suggestId(name: string): string {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 32)
}

export function toPerson(draft: PersonDraft): Person {
  return {
    id: draft.id.trim(),
    name: draft.name.trim() || null,
    roles: draft.roles,
    locale: draft.locale || null,
    timezone: draft.timezone.trim() || null,
    accounts: draft.accounts
      .filter((a) => a.user.trim() !== "")
      .map((a) => `${a.channel.trim()}:${a.user.trim()}`),
  }
}

/** Platform user ids are numbers on Telegram and Discord; elsewhere anything goes. */
export function accountValid(account: AccountDraft): boolean {
  const user = account.user.trim()
  if (user === "") return true
  if (account.channel === "telegram" || account.channel === "discord") return /^\d{3,20}$/.test(user)
  return /^[a-z0-9_-]+$/.test(account.channel) && !/\s/.test(user)
}

export function displayName(person: { id: string; name?: string | null }): string {
  return person.name?.trim() || person.id
}
