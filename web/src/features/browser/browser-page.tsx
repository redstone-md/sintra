import { useCallback, useState } from "react"
import type { TFunction } from "i18next"
import { useTranslation } from "react-i18next"
import { AppWindowIcon, GlobeIcon, LinkIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { LiveView } from "@/features/browser/live-view"
import { TabList } from "@/features/browser/tab-list"
import type { BrowserState } from "@/shared/api/browser-schema"
import { notifyError } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import { RefreshButton } from "@/shared/ui/refresh-button"
import { SettingsCard } from "@/shared/ui/settings-card"
import type { Stat } from "@/shared/ui/stat-strip"

/** The built-in browser: its tabs, a live view of one, and a page the owner opens by hand. */
export function BrowserPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.browser.view(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader
        icon={GlobeIcon}
        title={t("browser.title")}
        description={t("browser.description")}
        stats={resource.state === "ready" && resource.data.enabled ? browserStats(resource.data, t) : undefined}
        actions={<RefreshButton onClick={reload} busy={resource.state === "loading"} />}
      />
      {resource.state === "loading" && <PageSkeleton blocks={["h-16", "h-80"]} />}
      {resource.state === "error" && <LoadError error={resource.error} onRetry={reload} />}
      {resource.state === "ready" && <BrowserBody state={resource.data} reload={reload} />}
    </Page>
  )
}

function BrowserBody({ state, reload }: { state: BrowserState; reload: () => void }) {
  const { t } = useTranslation()
  const [picked, setPicked] = useState<string | null>(null)
  if (!state.enabled) {
    return (
      <Alert>
        <GlobeIcon />
        <AlertDescription>{t("browser.disabled")}</AlertDescription>
      </Alert>
    )
  }
  // The live view follows the picked tab, or the newest one.
  const selected = state.tabs.find((tab) => tab.id === picked) ?? state.tabs.at(-1) ?? null

  return (
    // The live view is the hero; opening a page and the tab list sit in a rail beside it.
    <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_22rem]">
      <LiveView key={selected?.id ?? "none"} tab={selected} />
      <div className="flex flex-col gap-4">
        <SettingsCard icon={LinkIcon} title={t("layout.browser.openTitle")} description={t("layout.browser.openHint")}>
          <OpenForm onOpened={reload} />
        </SettingsCard>
        <SettingsCard icon={AppWindowIcon} title={t("browser.tabs")}>
          <TabList tabs={state.tabs} selected={selected?.id ?? null} onSelect={setPicked} onChanged={reload} />
        </SettingsCard>
      </div>
    </div>
  )
}

function browserStats(state: BrowserState, t: TFunction): Stat[] {
  return [
    {
      label: t("dash.browser.state"),
      value: state.running ? t("dash.browser.running") : t("dash.browser.stopped"),
      hint: state.running ? undefined : t("browser.stopped"),
      tone: state.running ? "live" : "muted",
    },
    { label: t("browser.tabs"), value: `${state.tabs.length}/${state.max_tabs}` },
    {
      label: t("dash.browser.mode"),
      value: state.headless ? t("browser.headless") : t("browser.headed"),
      hint: t(`browser.engines.${state.engine}`),
    },
  ]
}

function OpenForm({ onOpened }: { onOpened: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const [url, setUrl] = useState("")
  const [busy, setBusy] = useState(false)
  const submit = (event: React.FormEvent) => {
    event.preventDefault()
    setBusy(true)
    client.browser.open(url.trim()).then(
      () => {
        setBusy(false)
        setUrl("")
        onOpened()
      },
      (error: unknown) => {
        setBusy(false)
        notifyError(error, t("browser.openFailed"))
      },
    )
  }
  return (
    <form onSubmit={submit} className="flex gap-2">
      <Input
        type="url"
        inputMode="url"
        value={url}
        onChange={(e) => setUrl(e.target.value)}
        placeholder={t("browser.openPlaceholder")}
        aria-label={t("browser.open")}
      />
      <Button type="submit" disabled={busy || !url.trim()}>
        {busy && <Spinner />}
        {t("browser.open")}
      </Button>
    </form>
  )
}
