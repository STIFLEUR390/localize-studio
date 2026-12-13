import { MoonIcon, SunIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { useTheme } from "@/components/theme-provider"
import { useI18n, type TranslationKey } from "@/lib/i18n"

export function AppHeader({
  title,
  root,
  busy,
  onRefresh,
  onIndex,
}: {
  title: TranslationKey
  root: string
  busy: boolean
  onRefresh: () => void
  onIndex: () => void
}) {
  const { t, language, setLanguage } = useI18n()
  const { theme, setTheme } = useTheme()
  const dark = theme === "dark"

  return (
    <header className="flex h-(--header-height) shrink-0 items-center gap-2 border-b px-4 transition-[width,height] ease-linear lg:px-6">
      <SidebarTrigger className="-ml-1" />
      <Separator orientation="vertical" className="mx-1 h-4" />
      <h1 className="text-base font-medium">{t(title)}</h1>
      <div className="ml-auto flex items-center gap-2">
        {root ? (
          <span className="hidden max-w-80 truncate text-xs text-muted-foreground lg:block">
            {root}
          </span>
        ) : null}
        <Button
          variant="outline"
          size="sm"
          onClick={onRefresh}
          disabled={!root || busy}
        >
          {t("common.refresh")}
        </Button>
        <Button size="sm" onClick={onIndex} disabled={!root || busy}>
          {busy ? t("common.indexing") : t("common.indexNow")}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          aria-label={t("settings.uiLanguage")}
          title={t("settings.uiLanguage")}
          onClick={() => setLanguage(language === "fr" ? "en" : "fr")}
        >
          {language.toUpperCase()}
        </Button>
        <Button
          variant="ghost"
          size="icon"
          aria-label={t("settings.theme")}
          onClick={() => setTheme(dark ? "light" : "dark")}
        >
          {dark ? <SunIcon /> : <MoonIcon />}
        </Button>
      </div>
    </header>
  )
}
