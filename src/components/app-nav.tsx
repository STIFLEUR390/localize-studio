import {
  FolderSearchIcon,
  LanguagesIcon,
  LayoutDashboardIcon,
  PencilLineIcon,
  Settings2Icon,
  ShieldCheckIcon,
  type LucideIcon,
} from "lucide-react"

import logoUrl from "../../assets/logo/localize-studio-1024.png"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
} from "@/components/ui/sidebar"
import { useI18n, type TranslationKey } from "@/lib/i18n"

export type Page =
  | "dashboard"
  | "explorer"
  | "editor"
  | "translation"
  | "qa"
  | "settings"

const ITEMS: { page: Page; label: TranslationKey; icon: LucideIcon }[] = [
  { page: "dashboard", label: "nav.dashboard", icon: LayoutDashboardIcon },
  { page: "explorer", label: "nav.explorer", icon: FolderSearchIcon },
  { page: "editor", label: "nav.editor", icon: PencilLineIcon },
  { page: "translation", label: "nav.translation", icon: LanguagesIcon },
  { page: "qa", label: "nav.qa", icon: ShieldCheckIcon },
  { page: "settings", label: "nav.settings", icon: Settings2Icon },
]

export function AppNav({
  page,
  root,
  onNavigate,
}: {
  page: Page
  root: string
  onNavigate: (page: Page) => void
}) {
  const { t } = useI18n()

  return (
    <Sidebar collapsible="icon" variant="inset">
      <SidebarHeader>
        <div className="flex items-center gap-2 px-1 py-1">
          <img
            src={logoUrl}
            alt=""
            className="size-8 shrink-0 rounded-lg"
          />
          <div className="grid min-w-0 leading-tight group-data-[collapsible=icon]:hidden">
            <span className="truncate text-sm font-semibold">
              Localize Studio
            </span>
            <span className="truncate text-xs text-muted-foreground">
              local-first
            </span>
          </div>
        </div>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>{t("nav.workspace")}</SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu>
              {ITEMS.map((item) => (
                <SidebarMenuItem key={item.page}>
                  <SidebarMenuButton
                    isActive={page === item.page}
                    tooltip={t(item.label)}
                    onClick={() => onNavigate(item.page)}
                  >
                    <item.icon />
                    <span>{t(item.label)}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <p className="truncate px-2 py-1 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden">
          {root || t("project.none")}
        </p>
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  )
}
