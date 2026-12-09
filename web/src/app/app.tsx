import { useTranslation } from "react-i18next"

import { AppSidebar } from "@/components/app-sidebar"
import { SiteHeader } from "@/components/site-header"
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { useSession } from "@/features/auth/session-context"
import { TokenGate } from "@/features/auth/token-gate"
import { OverviewPage } from "@/features/overview/overview-page"
import { PlaygroundPage } from "@/features/playground/playground-page"
import { SettingsPage } from "@/features/settings/settings-page"
import { useRoute, type Route } from "@/shared/lib/use-route"

const PAGES = {
  overview: <OverviewPage />,
  playground: <PlaygroundPage />,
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
          {PAGES[route]}
        </main>
      </SidebarInset>
    </SidebarProvider>
  )
}
