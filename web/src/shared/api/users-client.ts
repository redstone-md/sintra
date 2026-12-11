import { HttpClient, noContent } from "@/shared/api/http"
import { rolesSchema, usersSchema, type Guests, type Person, type Roles, type Rule, type Users } from "@/shared/api/users-schema"

const path = (id: string) => `/api/v1/users/people/${encodeURIComponent(id)}`

/** `/api/v1/users`: people, guests and role rules of acl.toml, applied without a restart. */
export class UsersClient extends HttpClient {
  view(): Promise<Users> {
    return this.request("/api/v1/users", usersSchema)
  }

  create(person: Person): Promise<Users> {
    return this.request("/api/v1/users/people", usersSchema, { method: "POST", body: JSON.stringify(person) })
  }

  update(id: string, person: Person): Promise<Users> {
    return this.request(path(id), usersSchema, { method: "PUT", body: JSON.stringify(person) })
  }

  remove(id: string): Promise<Users> {
    return this.request(path(id), usersSchema, { method: "DELETE" })
  }

  /** `null` ignores senders acl.toml does not list. */
  setGuests(guests: Guests | null): Promise<Users> {
    return this.request("/api/v1/users/guests", usersSchema, { method: "PUT", body: JSON.stringify(guests) })
  }

  /** Applies acl.toml as it is on disk after an edit by hand. */
  reload(): Promise<Users> {
    return this.request("/api/v1/users/reload", usersSchema, { method: "POST" })
  }

  dismiss(account: string): Promise<void> {
    return this.request(`/api/v1/users/unknown/${encodeURIComponent(account)}`, noContent, { method: "DELETE" })
  }

  roles(): Promise<Roles> {
    return this.request("/api/v1/users/roles", rolesSchema)
  }

  saveRules(rules: Rule[]): Promise<Roles> {
    return this.request("/api/v1/users/roles", rolesSchema, { method: "PUT", body: JSON.stringify({ rules }) })
  }
}
