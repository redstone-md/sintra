import { lazy, Suspense, useState } from "react"
import { useTranslation } from "react-i18next"
import { motion } from "motion/react"

import { AppSidebar } from "@/components/app-sidebar"
import { SiteHeader } from "@/components/site-header"
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { Spinner } from "@/components/ui/spinner"
import { CommandMenu } from "@/app/shell/command-menu"
import { useGatewayStatus } from "@/app/shell/use-gateway-status"
import { useNavCounts } from "@/app/shell/use-nav-counts"
import { useSession } from "@/features/auth/session-context"
import { TokenGate } from "@/features/auth/token-gate"
import { BrowserPage } from "@/features/browser/browser-page"
import { ChannelsPage } from "@/features/channels/channels-page"
import { McpPage } from "@/features/mcp/mcp-page"
import { MemoryPage } from "@/features/memory/memory-page"
import "@/features/metrics/i18n"
import { OverviewPage } from "@/features/overview/overview-page"
import { PlaygroundPage } from "@/features/playground/playground-page"
import { SchedulePage } from "@/features/schedule/schedule-page"
import { SettingsPage } from "@/features/settings/settings-page"
import { SkillsPage } from "@/features/skills/skills-page"
import { RecordingsPage } from "@/features/recordings/recordings-page"
import { SoundpadPage } from "@/features/soundpad/soundpad-page"
import { UsersPage } from "@/features/users/users-page"
import { useRoute, useSubRoute, type Route } from "@/shared/lib/use-route"

// Markdown and syntax highlighting are only needed in the chat, so it loads on demand.
const ChatPage = lazy(() => import("@/features/chat/chat-page").then((m) => ({ default: m.ChatPage })))
// The monitoring charts are heavy and only that page draws most of them.
const MonitoringPage = lazy(() =>
  import("@/features/metrics/monitoring-page").then((m) => ({ default: m.MonitoringPage })),
)

const PAGES = {
  overview: <OverviewPage />,
  chat: <ChatPage />,
  schedule: <SchedulePage />,
  memory: <MemoryPage />,
  playground: <PlaygroundPage />,
  channels: <ChannelsPage />,
  mcp: <McpPage />,
  skills: <SkillsPage />,
  users: <UsersPage />,
  soundpad: <SoundpadPage />,
  recordings: <RecordingsPage />,
  browser: <BrowserPage />,
  monitoring: <MonitoringPage />,
  settings: <SettingsPage />,
} satisfies Record<Route, React.ReactNode>

export function App() {
  return (
    <TokenGate>
      <Shell />
    </TokenGate>
  )
}

function Shell() {
  const { t } = useTranslation()
  const { signOut } = useSession()
  const route = useRoute()
  const sub = useSubRoute()
  const health = useGatewayStatus()
  const counts = useNavCounts(health)
  const [searching, setSearching] = useState(false)

  return (
    <SidebarProvider
      style={
        {
          "--sidebar-width": "calc(var(--spacing) * 64)",
          "--header-height": "calc(var(--spacing) * 14)",
        } as React.CSSProperties
      }
    >
      <a
        href="#main"
        onClick={(event) => {
          // Hash routing owns the URL fragment, so the skip link moves focus by hand.
          event.preventDefault()
          document.getElementById("main")?.focus()
        }}
        className="sr-only z-50 rounded-md bg-background px-3 py-2 text-sm focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:ring-2 focus:ring-ring"
      >
        {t("shell.skip")}
      </a>
      <AppSidebar
        route={route}
        sub={sub}
        health={health}
        counts={counts}
        onSearch={() => setSearching(true)}
        onSignOut={signOut}
      />
      <SidebarInset>
        <SiteHeader route={route} sub={sub} health={health} onSearch={() => setSearching(true)} />
        <main id="main" tabIndex={-1} className="flex min-h-0 flex-1 flex-col outline-none">
          <Suspense fallback={<RouteFallback />}>
            {/* Keyed by route: each page fades in on arrival; no exit, so navigation never waits. */}
            <motion.div
              key={route}
              className="flex min-h-0 flex-1 flex-col"
              initial={{ opacity: 0, y: 8, filter: "blur(4px)" }}
              animate={{ opacity: 1, y: 0, filter: "blur(0px)" }}
            >
              {PAGES[route]}
            </motion.div>
          </Suspense>
        </main>
      </SidebarInset>
      <CommandMenu open={searching} onOpenChange={setSearching} onSignOut={signOut} />
    </SidebarProvider>
  )
}

/** Shown while a lazily loaded page arrives. */
function RouteFallback() {
  const { t } = useTranslation()
  return (
    <div role="status" className="mx-auto my-16 flex items-center gap-2 text-sm text-muted-foreground">
      <Spinner />
      {t("common.loading")}
    </div>
  )
}
