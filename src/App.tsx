import { useCallback, useEffect, useState, type CSSProperties } from "react"

import { AppHeader } from "@/components/app-header"
import { AppNav, type Page } from "@/components/app-nav"
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { TooltipProvider } from "@/components/ui/tooltip"
import {
  api,
  type ConfigPatch,
  type ExtractionReport,
  type Issue,
  type ProjectConfig,
  type StatusView,
} from "@/lib/api"
import type { TranslationKey } from "@/lib/i18n"
import { DashboardPage } from "@/pages/dashboard"
import { EditorPage } from "@/pages/editor"
import { ExplorerPage } from "@/pages/explorer"
import { QaPage } from "@/pages/qa"
import { SettingsPage } from "@/pages/settings"
import { TranslationPage } from "@/pages/translation"

const STORAGE_KEY = "localize.project-root"

const TITLES: Record<Page, TranslationKey> = {
  dashboard: "dashboard.title",
  explorer: "explorer.title",
  editor: "editor.title",
  translation: "translation.title",
  qa: "qa.title",
  settings: "settings.title",
}

export default function App() {
  const [root, setRoot] = useState(
    () => window.localStorage.getItem(STORAGE_KEY) ?? ""
  )
  const [page, setPage] = useState<Page>("dashboard")
  const [status, setStatus] = useState<StatusView | null>(null)
  const [config, setConfig] = useState<ProjectConfig | null>(null)
  const [scan, setScan] = useState<ExtractionReport | null>(null)
  const [issues, setIssues] = useState<Issue[]>([])
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async (target: string) => {
    if (!target) {
      setStatus(null)
      setConfig(null)
      setScan(null)
      setIssues([])
      return
    }
    setBusy(true)
    setError(null)
    try {
      const nextStatus = await api.status(target)
      setStatus(nextStatus)
      setConfig(await api.config(target))
      const report = await api.scan(target)
      setScan(report)
      setIssues(report ? await api.validate(target) : [])
    } catch (caught) {
      setStatus(null)
      setConfig(null)
      setScan(null)
      setIssues([])
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }, [])

  useEffect(() => {
    // Chargement initial puis à chaque changement de projet.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void load(root)
  }, [load, root])

  const openProject = (path: string) => {
    const trimmed = path.trim()
    if (!trimmed) return
    window.localStorage.setItem(STORAGE_KEY, trimmed)
    setRoot(trimmed)
    setPage("dashboard")
  }

  const initialise = async (
    path: string,
    source: string,
    targets: string[],
    force: boolean
  ) => {
    setBusy(true)
    setError(null)
    try {
      await api.init(path, source, targets, force)
      window.localStorage.setItem(STORAGE_KEY, path)
      setRoot(path)
      await load(path)
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  const runIndex = async (full: boolean) => {
    if (!root) return
    setBusy(true)
    setError(null)
    try {
      await api.index(root, full)
      await load(root)
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  const validate = async () => {
    if (!root) return
    setBusy(true)
    setError(null)
    try {
      setIssues(await api.validate(root))
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  const saveConfig = async (patch: ConfigPatch) => {
    if (!root) return
    setBusy(true)
    setError(null)
    try {
      setConfig(await api.updateConfig(root, patch))
      await load(root)
    } catch (caught) {
      setError(String(caught))
      throw caught
    } finally {
      setBusy(false)
    }
  }

  return (
    <TooltipProvider>
      <SidebarProvider
        style={
          {
            "--sidebar-width": "calc(var(--spacing) * 64)",
            "--header-height": "calc(var(--spacing) * 12)",
          } as CSSProperties
        }
      >
        <AppNav page={page} root={root} onNavigate={setPage} />
        <SidebarInset>
          <AppHeader
            title={TITLES[page]}
            root={root}
            busy={busy}
            onRefresh={() => void load(root)}
            onIndex={() => void runIndex(false)}
          />
          <main className="@container/main flex-1 space-y-4 p-4 lg:p-6">
            {error && page !== "dashboard" ? (
              <p className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
                {error}
              </p>
            ) : null}

            {page === "dashboard" ? (
              <DashboardPage
                key={root}
                root={root}
                status={status}
                scan={scan}
                issues={issues}
                busy={busy}
                error={error}
                onOpenProject={openProject}
                onInitProject={(path, source, targets) =>
                  initialise(path, source, targets, false)
                }
                onIndex={runIndex}
              />
            ) : null}
            {page === "explorer" ? (
              <ExplorerPage
                scan={scan}
                busy={busy}
                onRefresh={() => void load(root)}
              />
            ) : null}
            {page === "editor" ? (
              <EditorPage
                root={root}
                scan={scan}
                config={config}
                onChanged={() => runIndex(false)}
              />
            ) : null}
            {page === "translation" ? (
              <TranslationPage
                key={root}
                root={root}
                scan={scan}
                config={config}
                onChanged={() => runIndex(false)}
              />
            ) : null}
            {page === "qa" ? (
              <QaPage
                issues={issues}
                scan={scan}
                busy={busy}
                onValidate={validate}
              />
            ) : null}
            {page === "settings" ? (
              <SettingsPage
                key={
                  config
                    ? `${config.source_locale}:${config.target_locales.join(",")}:${config.version}`
                    : "none"
                }
                root={root}
                config={config}
                busy={busy}
                onSave={saveConfig}
                onReinit={() =>
                  initialise(
                    root,
                    config?.source_locale ?? "en",
                    config?.target_locales ?? ["fr"],
                    true
                  )
                }
              />
            ) : null}
          </main>
        </SidebarInset>
      </SidebarProvider>
    </TooltipProvider>
  )
}
