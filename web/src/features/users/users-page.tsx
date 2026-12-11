import { useState } from "react"
import { useTranslation } from "react-i18next"
import { FileWarningIcon, RefreshCwIcon, UserPlusIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { useClient } from "@/features/auth/session-context"
import { newDraft, splitAccount, toDraft, displayName } from "@/features/users/domain/person-draft"
import { GuestsCard } from "@/features/users/guests-card"
import { PeopleList } from "@/features/users/people-list"
import { PersonSheet, type PersonEditing } from "@/features/users/person-sheet"
import { RolesTab } from "@/features/users/roles-tab"
import { UnknownCard } from "@/features/users/unknown-card"
import { useUsers } from "@/features/users/use-users"
import type { Person } from "@/shared/api/users-schema"
import { notifySuccess } from "@/shared/lib/notify"
import { LoadError } from "@/shared/ui/load-error"
import { MasonryGrid } from "@/shared/ui/masonry-grid"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"

/** People and roles of acl.toml: who may talk to Sintra and what they may use. Saves apply at once. */
export function UsersPage() {
  const { t } = useTranslation()
  const client = useClient()
  const { resource, reload, apply, replace } = useUsers()
  const [editing, setEditing] = useState<PersonEditing | null>(null)
  const users = resource.state === "ready" ? resource.data : null

  const submit = async (original: string | null, person: Person) => {
    // The sheet shows a failure next to its fields, so this throws instead of toasting.
    replace(await (original ? client.users.update(original, person) : client.users.create(person)))
    setEditing(null)
    notifySuccess(t("users.saved", { name: displayName(person) }))
  }

  return (
    <Page>
      <PageHeader
        title={t("users.title")}
        description={t("users.hint")}
        actions={
          <>
            <Button
              variant="outline"
              title={t("users.reloadHint")}
              onClick={() => void apply(client.users.reload(), () => notifySuccess(t("users.reloaded")))}
            >
              <RefreshCwIcon />
              {t("users.reload")}
            </Button>
            <Button disabled={!users} onClick={() => setEditing({ draft: newDraft(), original: null })}>
              <UserPlusIcon />
              {t("users.add")}
            </Button>
          </>
        }
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-24", "h-24", "h-48"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {users && (
        <Tabs defaultValue="people" className="gap-4">
          <TabsList>
            <TabsTrigger value="people">{t("users.tabs.people")}</TabsTrigger>
            <TabsTrigger value="roles">{t("users.tabs.roles")}</TabsTrigger>
          </TabsList>
          <TabsContent value="people" className="flex flex-col gap-4">
            {!users.exists && (
              <Alert>
                <FileWarningIcon />
                <AlertTitle>{t("users.noFile")}</AlertTitle>
                <AlertDescription>{t("users.noFileText", { path: users.path })}</AlertDescription>
              </Alert>
            )}
            <PeopleList
              people={users.people}
              onEdit={(person) => setEditing({ draft: toDraft(person), original: person.id })}
              onRemove={(person) =>
                void apply(client.users.remove(person.id), () =>
                  notifySuccess(t("users.removed", { name: displayName(person) })),
                )
              }
            />
            <MasonryGrid columns={2}>
              <UnknownCard
                key="unknown"
                unknown={users.unknown}
                people={users.people}
                onAdd={(entry) => setEditing({ draft: newDraft(entry), original: null })}
                onLink={(entry, person) => {
                  const draft = toDraft(person)
                  setEditing({ draft: { ...draft, accounts: [...draft.accounts, splitAccount(entry.account)] }, original: person.id })
                }}
                onDismiss={(entry) => void client.users.dismiss(entry.account).then(reload)}
              />
              <GuestsCard
                key={`guests-${users.guests?.roles.join() ?? "off"}`}
                guests={users.guests}
                knownRoles={users.roles}
                onSave={(guests) => apply(client.users.setGuests(guests), () => notifySuccess(t("users.guests.saved")))}
              />
            </MasonryGrid>
          </TabsContent>
          <TabsContent value="roles">
            <RolesTab people={users.people} />
          </TabsContent>
        </Tabs>
      )}
      <PersonSheet
        editing={editing}
        knownRoles={users?.roles ?? []}
        takenIds={users?.people.map((p) => p.id) ?? []}
        onSubmit={submit}
        onClose={() => setEditing(null)}
      />
    </Page>
  )
}
