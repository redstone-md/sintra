import { Fragment } from "react"
import { useTranslation } from "react-i18next"
import { LanguagesIcon, SearchIcon } from "lucide-react"

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { Button } from "@/components/ui/button"
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Kbd } from "@/components/ui/kbd"
import { Separator } from "@/components/ui/separator"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { entryOf, hrefOf } from "@/app/navigation"
import { GatewayBadge } from "@/app/shell/gateway-badge"
import { LanguageItems, ThemeItems } from "@/shared/ui/preferences"
import { THEME_ICONS } from "@/shared/ui/theme-icons"
import type { GatewayHealth } from "@/app/shell/use-gateway-status"
import { useTheme } from "@/shared/lib/theme"
import { isCategory } from "@/features/settings/categories"
import type { Route } from "@/shared/lib/use-route"

type SiteHeaderProps = { route: Route; sub: string; health: GatewayHealth; onSearch: () => void }

/** Sticky bar of the inset: sidebar toggle, where you are, gateway state, search and preferences. */
export function SiteHeader({ route, sub, health, onSearch }: SiteHeaderProps) {
  const { t } = useTranslation()
  const { group } = entryOf(route)
  const crumbs = [t("app.name"), ...(group ? [t(`dash.groups.${group}`)] : [])]
  const category = route === "settings" && isCategory(sub) ? t(`layout.categories.${sub}.title`) : null

  return (
    <header className="sticky top-0 z-20 flex h-(--header-height) shrink-0 items-center gap-2 border-b bg-background/80 backdrop-blur supports-[backdrop-filter]:bg-background/60 md:rounded-t-xl">
      <div className="flex w-full items-center gap-2 px-4 lg:px-6">
        <SidebarTrigger className="-ml-1" />
        <Separator orientation="vertical" className="mr-1 data-[orientation=vertical]:h-4" />
        <Breadcrumb className="min-w-0">
          <BreadcrumbList className="flex-nowrap">
            {crumbs.map((crumb, i) => (
              <Fragment key={crumb}>
                <BreadcrumbItem className="hidden md:inline-flex">
                  {i === 0 ? <BreadcrumbLink href={hrefOf("overview")}>{crumb}</BreadcrumbLink> : crumb}
                </BreadcrumbItem>
                <BreadcrumbSeparator className="hidden md:block" />
              </Fragment>
            ))}
            <BreadcrumbItem className="min-w-0">
              {category ? (
                <BreadcrumbLink href={hrefOf(route)} className="truncate">
                  {t(`nav.${route}`)}
                </BreadcrumbLink>
              ) : (
                <BreadcrumbPage className="truncate">{t(`nav.${route}`)}</BreadcrumbPage>
              )}
            </BreadcrumbItem>
            {category && (
              <>
                <BreadcrumbSeparator />
                <BreadcrumbItem className="min-w-0">
                  <BreadcrumbPage className="truncate">{category}</BreadcrumbPage>
                </BreadcrumbItem>
              </>
            )}
          </BreadcrumbList>
        </Breadcrumb>
        <div className="ml-auto flex items-center gap-1.5">
          <GatewayBadge health={health} />
          <Button
            variant="outline"
            size="sm"
            className="hidden gap-2 text-muted-foreground sm:inline-flex lg:w-56 lg:justify-start"
            onClick={onSearch}
          >
            <SearchIcon />
            <span className="hidden lg:inline">{t("shell.search")}…</span>
            <Kbd className="ml-auto hidden lg:inline-flex">⌘K</Kbd>
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            className="sm:hidden"
            aria-label={t("shell.search")}
            onClick={onSearch}
          >
            <SearchIcon />
          </Button>
          <ThemeMenu />
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon-sm" aria-label={t("shell.language")} title={t("shell.language")}>
                <LanguagesIcon />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <LanguageItems label />
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </div>
    </header>
  )
}

function ThemeMenu() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const Icon = THEME_ICONS[theme]
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-sm" aria-label={t("shell.theme.label")} title={t("shell.theme.label")}>
          <Icon />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <ThemeItems label />
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
