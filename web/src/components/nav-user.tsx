import { useTranslation } from "react-i18next"
import { BookOpenIcon, ChevronsUpDownIcon, KeyRoundIcon, LanguagesIcon, LogOutIcon, SunMoonIcon } from "lucide-react"

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from "@/components/ui/sidebar"
import { LanguageItems, ThemeItems } from "@/shared/ui/preferences"
import { DOCS_URL } from "@/shared/lib/docs"

/** The owner's menu: preferences, documentation and signing out. */
export function NavUser({ onSignOut }: { onSignOut: () => void }) {
  const { t } = useTranslation()
  const { isMobile } = useSidebar()
  const who = (
    <>
      <div className="flex aspect-square size-8 items-center justify-center rounded-lg border bg-background">
        <KeyRoundIcon className="size-4" />
      </div>
      <div className="grid flex-1 text-left text-sm leading-tight">
        <span className="truncate font-medium">{t("shell.owner")}</span>
        <span className="truncate text-xs text-muted-foreground">{t("shell.ownerHint")}</span>
      </div>
    </>
  )

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton
              size="lg"
              aria-label={t("shell.menu")}
              className="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
            >
              {who}
              <ChevronsUpDownIcon className="ml-auto size-4" />
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          <DropdownMenuContent className="min-w-56" side={isMobile ? "bottom" : "right"} align="end" sideOffset={4}>
            <DropdownMenuLabel className="p-0 font-normal">
              <div className="flex items-center gap-2 px-1 py-1.5">{who}</div>
            </DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              <DropdownMenuSub>
                <DropdownMenuSubTrigger>
                  <SunMoonIcon />
                  {t("shell.theme.label")}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <ThemeItems />
                </DropdownMenuSubContent>
              </DropdownMenuSub>
              <DropdownMenuSub>
                <DropdownMenuSubTrigger>
                  <LanguagesIcon />
                  {t("shell.language")}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <LanguageItems />
                </DropdownMenuSubContent>
              </DropdownMenuSub>
              <DropdownMenuItem asChild>
                <a href={DOCS_URL} target="_blank" rel="noreferrer">
                  <BookOpenIcon />
                  {t("nav.docs")}
                </a>
              </DropdownMenuItem>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem variant="destructive" onSelect={onSignOut}>
              <LogOutIcon />
              {t("nav.signOut")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  )
}
