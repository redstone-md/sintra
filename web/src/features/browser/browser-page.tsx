import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { AppWindowIcon, GlobeIcon, LinkIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { StatCard } from "@/components/section-cards"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { LiveView } from "@/features/browser/live-view"
import { TabList } from "@/features/browser/tab-list"
import type { BrowserState } from "@/shared/api/browser-schema"
import { notifyError } from "@/shared/lib/notify"
import { useResource } from "@/shared/lib/use-resource"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { LoadError } from "@/shared/ui/load-error"
import { Page, PageHeader } from "@/shared/ui/page"
import { PageSkeleton } from "@/shared/ui/page-skeleton"
import { RefreshButton } from "@/shared/ui/refresh-button"
import { SettingsCard } from "@/shared/ui/settings-card"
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
    // Bento: state and the open form on top, the tab list beside the wider live view.
    <BentoGrid columns={3}>
      <BentoTile>
        <StatCard
          label={t("browser.tabs")}
          icon={AppWindowIcon}
          value={state.tabs.length}
          footer={
            <>
              <StatusDot tone={state.running ? "live" : "muted"} />
              {state.running ? t("browser.running") : t("browser.stopped")}
            </>
          }
          hint={`${t(`browser.engines.${state.engine}`)} · ${state.headless ? t("browser.headless") : t("browser.headed")} · ${t("browser.tabsCount", { count: state.tabs.length, max: state.max_tabs })}`}
        />
      </BentoTile>
      <BentoTile size="wide">
        <SettingsCard icon={LinkIcon} title={t("layout.browser.openTitle")} description={t("layout.browser.openHint")}>
          <OpenForm onOpened={reload} />
        </SettingsCard>
      </BentoTile>
      <BentoTile className="*:flex-none">
        <SettingsCard icon={GlobeIcon} title={t("browser.tabs")}>
          <TabList tabs={state.tabs} selected={selected?.id ?? null} onSelect={setPicked} onChanged={reload} />
        </SettingsCard>
      </BentoTile>
      <BentoTile size="wide" className="*:flex-none">
        <LiveView key={selected?.id ?? "none"} tab={selected} />
      </BentoTile>
    </BentoGrid>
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
