import { lazy, Suspense } from "react"
import { useTranslation } from "react-i18next"

import { AppSidebar } from "@/components/app-sidebar"
import { SiteHeader } from "@/components/site-header"
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { Spinner } from "@/components/ui/spinner"
import { useSession } from "@/features/auth/session-context"
import { TokenGate } from "@/features/auth/token-gate"
import { McpPage } from "@/features/mcp/mcp-page"
import { MemoryPage } from "@/features/memory/memory-page"
import { OverviewPage } from "@/features/overview/overview-page"
import { PlaygroundPage } from "@/features/playground/playground-page"
import { SchedulePage } from "@/features/schedule/schedule-page"
import { SettingsPage } from "@/features/settings/settings-page"
import { SkillsPage } from "@/features/skills/skills-page"
import { useRoute, type Route } from "@/shared/lib/use-route"

// Markdown and syntax highlighting are only needed in the chat, so it loads on demand.
const ChatPage = lazy(() => import("@/features/chat/chat-page").then((m) => ({ default: m.ChatPage })))

const PAGES = {
  overview: <OverviewPage />,
  chat: <ChatPage />,
  schedule: <SchedulePage />,
  memory: <MemoryPage />,
  playground: <PlaygroundPage />,
  mcp: <McpPage />,
  skills: <SkillsPage />,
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
  return (
    <SidebarProvider
      style={
        {
          "--sidebar-width": "calc(var(--spacing) * 64)",
          "--header-height": "calc(var(--spacing) * 12)",
        } as React.CSSProperties
      }
    >
      <AppSidebar variant="inset" route={route} onSignOut={signOut} />
      <SidebarInset>
        <SiteHeader title={t(`nav.${route}`)} />
        <main className="@container/main flex flex-1 flex-col gap-4 py-4 md:gap-6 md:py-6">
          <Suspense fallback={<Spinner className="mx-auto my-8" />}>{PAGES[route]}</Suspense>
        </main>
      </SidebarInset>
    </SidebarProvider>
  )
}
