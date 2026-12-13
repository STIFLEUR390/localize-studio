import { useEffect, useState } from "react"

import { getVersion } from "@tauri-apps/api/app"
import { relaunch } from "@tauri-apps/plugin-process"
import { check, type Update } from "@tauri-apps/plugin-updater"

import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Separator } from "@/components/ui/separator"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useTheme } from "@/components/theme-provider"
import { useI18n, type Language } from "@/lib/i18n"
import type { ConfigPatch, ProjectConfig } from "@/lib/api"

function UpdateCard() {
  const { t } = useI18n()
  const [version, setVersion] = useState("")
  const [update, setUpdate] = useState<Update | null>(null)
  const [status, setStatus] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    void getVersion()
      .then(setVersion)
      .catch(() => setVersion(""))
  }, [])

  async function findUpdate() {
    setBusy(true)
    setError(null)
    setStatus(null)
    setUpdate(null)
    try {
      const found = await check()
      setUpdate(found)
      setStatus(
        found
          ? t("updates.available", { version: found.version })
          : t("updates.upToDate")
      )
      return found
    } catch (caught) {
      setError(String(caught))
      return null
    } finally {
      setBusy(false)
    }
  }

  async function install() {
    if (!update) return
    setBusy(true)
    setError(null)
    try {
      setStatus(t("updates.downloading"))
      await update.downloadAndInstall()
      await relaunch()
    } catch (caught) {
      setError(String(caught))
      setStatus(null)
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("updates.title")}</CardTitle>
        <CardDescription>
          {t("updates.version")} : {version || "…"}
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant="outline"
            disabled={busy}
            onClick={() => void findUpdate()}
          >
            {busy ? t("updates.checking") : t("updates.check")}
          </Button>
          <Button disabled={busy || !update} onClick={() => void install()}>
            {t("updates.install")}
          </Button>
          {status ? (
            <span className="text-sm text-muted-foreground">{status}</span>
          ) : null}
        </div>
        {update?.body ? (
          <pre className="max-h-40 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap">
            {update.body}
          </pre>
        ) : null}
        {error ? <p className="text-sm text-destructive">{error}</p> : null}
      </CardContent>
    </Card>
  )
}

function splitList(value: string) {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean)
}

export function SettingsPage({
  root,
  config,
  busy,
  onSave,
  onReinit,
}: {
  root: string
  config: ProjectConfig | null
  busy: boolean
  onSave: (patch: ConfigPatch) => Promise<void>
  onReinit: () => Promise<void>
}) {
  const { t, language, setLanguage } = useI18n()
  const { theme, setTheme } = useTheme()
  const [source, setSource] = useState(config?.source_locale ?? "")
  const [targets, setTargets] = useState(
    config?.target_locales.join(", ") ?? ""
  )
  const [includes, setIncludes] = useState(
    config?.forced_includes.join("\n") ?? ""
  )
  const [excludes, setExcludes] = useState(config?.excludes.join("\n") ?? "")
  const [maxSize, setMaxSize] = useState(
    String(config?.max_file_size ?? 1048576)
  )
  const [message, setMessage] = useState<string | null>(null)

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>{t("settings.uiLanguage")}</CardTitle>
          <CardDescription>
            {t("settings.uiLanguage")} / {t("settings.theme")}
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          <div className="space-y-2">
            <Label>{t("settings.uiLanguage")}</Label>
            <Select
              value={language}
              onValueChange={(value) => setLanguage(value as Language)}
            >
              <SelectTrigger className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="fr">{t("settings.french")}</SelectItem>
                <SelectItem value="en">{t("settings.english")}</SelectItem>
              </SelectContent>
            </Select>
          </div>
          <div className="space-y-2">
            <Label>{t("settings.theme")}</Label>
            <Select
              value={theme}
              onValueChange={(value) =>
                setTheme(value as "light" | "dark" | "system")
              }
            >
              <SelectTrigger className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="light">{t("settings.light")}</SelectItem>
                <SelectItem value="dark">{t("settings.dark")}</SelectItem>
                <SelectItem value="system">{t("settings.system")}</SelectItem>
              </SelectContent>
            </Select>
          </div>
        </CardContent>
      </Card>

      {!config ? (
        <Card>
          <CardHeader>
            <CardTitle>{t("settings.projectConfig")}</CardTitle>
            <CardDescription>{t("settings.noProject")}</CardDescription>
          </CardHeader>
        </Card>
      ) : (
        <Card>
          <CardHeader>
            <CardTitle>{t("settings.projectConfig")}</CardTitle>
            <CardDescription>{root}</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="settings-source">
                  {t("project.sourceLocale")}
                </Label>
                <Input
                  id="settings-source"
                  value={source}
                  onChange={(event) => setSource(event.target.value)}
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="settings-targets">
                  {t("project.targetLocales")}
                </Label>
                <Input
                  id="settings-targets"
                  value={targets}
                  onChange={(event) => setTargets(event.target.value)}
                />
              </div>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="settings-includes">
                  {t("settings.forcedIncludes")}
                </Label>
                <textarea
                  id="settings-includes"
                  value={includes}
                  onChange={(event) => setIncludes(event.target.value)}
                  rows={4}
                  className="w-full rounded-lg border border-input bg-transparent px-3 py-2 font-mono text-xs outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="settings-excludes">
                  {t("settings.excludes")}
                </Label>
                <textarea
                  id="settings-excludes"
                  value={excludes}
                  onChange={(event) => setExcludes(event.target.value)}
                  rows={4}
                  className="w-full rounded-lg border border-input bg-transparent px-3 py-2 font-mono text-xs outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
                />
              </div>
            </div>
            <div className="max-w-60 space-y-2">
              <Label htmlFor="settings-max">{t("settings.maxFileSize")}</Label>
              <Input
                id="settings-max"
                type="number"
                value={maxSize}
                onChange={(event) => setMaxSize(event.target.value)}
              />
            </div>
            <Separator />
            <div className="flex flex-wrap items-center gap-2">
              <Button
                disabled={busy}
                onClick={() => {
                  setMessage(null)
                  void onSave({
                    source_locale: source.trim(),
                    target_locales: splitList(targets),
                    forced_includes: includes
                      .split("\n")
                      .map((item) => item.trim())
                      .filter(Boolean),
                    excludes: excludes
                      .split("\n")
                      .map((item) => item.trim())
                      .filter(Boolean),
                    max_file_size: Number(maxSize) || 0,
                  }).then(() => setMessage(t("settings.saved")))
                }}
              >
                {t("common.save")}
              </Button>
              <Button
                variant="outline"
                disabled={busy}
                onClick={() => {
                  if (window.confirm(t("settings.confirmReinit"))) {
                    void onReinit()
                  }
                }}
              >
                {t("settings.reinit")}
              </Button>
              {message ? (
                <span className="text-sm text-muted-foreground">{message}</span>
              ) : null}
            </div>
          </CardContent>
        </Card>
      )}
      <UpdateCard />
    </div>
  )
}
