import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { GlobeIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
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
import { StatusDot } from "@/shared/ui/status-dot"

/** The built-in browser: its tabs, a live view of one, and a page the owner opens by hand. */
export function BrowserPage() {
  const { t } = useTranslation()
  const client = useClient()
  const load = useCallback(() => client.browser.view(), [client])
  const [resource, reload] = useResource(load)

  return (
    <Page>
      <PageHeader
        title={t("browser.title")}
        description={t("browser.description")}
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
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant="outline" className="gap-1.5">
          <StatusDot tone={state.running ? "success" : "muted"} />
          {state.running ? t("browser.running") : t("browser.stopped")}
        </Badge>
        <Badge variant="outline">{state.headless ? t("browser.headless") : t("browser.headed")}</Badge>
        <Badge variant="outline">{t("browser.tabsCount", { count: state.tabs.length, max: state.max_tabs })}</Badge>
      </div>
      <OpenForm onOpened={reload} />
      <div className="grid items-start gap-4 xl:grid-cols-5">
        <div className="min-w-0 xl:col-span-2">
          <TabList tabs={state.tabs} selected={selected?.id ?? null} onSelect={setPicked} onChanged={reload} />
        </div>
        <div className="min-w-0 xl:col-span-3">
          <LiveView key={selected?.id ?? "none"} tab={selected} />
        </div>
      </div>
    </div>
  )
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
    <form onSubmit={submit} className="flex max-w-2xl gap-2">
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
