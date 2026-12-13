import { useMemo, useState } from "react"

import { Badge } from "@/components/ui/badge"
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useI18n } from "@/lib/i18n"
import {
  api,
  type ApplyResult,
  type ChangePlan,
  type ExtractionReport,
  type ProjectConfig,
} from "@/lib/api"

export function EditorPage({
  root,
  scan,
  config,
  onChanged,
}: {
  root: string
  scan: ExtractionReport | null
  config: ProjectConfig | null
  onChanged: () => Promise<void>
}) {
  const { t } = useI18n()
  const locales = useMemo(() => {
    if (!config) return []
    return [config.source_locale, ...config.target_locales]
  }, [config])

  const [locale, setLocale] = useState(locales[0] ?? "")
  const [query, setQuery] = useState("")
  const [selectedKey, setSelectedKey] = useState("")
  const [value, setValue] = useState("")
  const [plan, setPlan] = useState<ChangePlan | null>(null)
  const [result, setResult] = useState<ApplyResult | null>(null)
  const [message, setMessage] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)

  const activeLocale = locales.includes(locale) ? locale : (locales[0] ?? "")

  const resources = useMemo(() => {
    if (!scan) return []
    return scan.resources
      .filter((resource) => resource.locale === activeLocale)
      .sort((left, right) => left.key.localeCompare(right.key))
  }, [scan, activeLocale])

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase()
    if (!needle) return resources
    return resources.filter(
      (resource) =>
        resource.key.toLowerCase().includes(needle) ||
        resource.value.toLowerCase().includes(needle)
    )
  }, [resources, query])

  const selected =
    resources.find((resource) => resource.key === selectedKey) ?? null

  function changeLocale(next: string) {
    setLocale(next)
    setSelectedKey("")
    setValue("")
    setPlan(null)
    setResult(null)
    setMessage(null)
  }

  function changeKey(next: string) {
    setSelectedKey(next)
    setValue(
      resources.find((resource) => resource.key === next)?.value ?? ""
    )
    setPlan(null)
    setResult(null)
    setMessage(null)
  }

  if (!scan) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>{t("editor.title")}</CardTitle>
          <CardDescription>{t("editor.noResources")}</CardDescription>
        </CardHeader>
      </Card>
    )
  }

  async function preview() {
    if (!root || !selected) return
    setBusy(true)
    setError(null)
    setMessage(null)
    try {
      setPlan(await api.preview(root, selected.file, selected.key, value))
      setResult(null)
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  async function apply() {
    if (!root || !plan) return
    setBusy(true)
    setError(null)
    try {
      const applied = await api.apply(
        root,
        plan.file,
        plan.key,
        plan.new_value,
        plan.precondition_hash
      )
      setResult(applied)
      setMessage(t("editor.applied", { path: applied.backup_path }))
      await onChanged()
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  async function rollback() {
    if (!root || !result || !plan) return
    setBusy(true)
    setError(null)
    try {
      await api.rollback(root, result.backup_path, plan.file)
      setMessage(t("editor.rolledBack"))
      setPlan(null)
      setResult(null)
      await onChanged()
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="grid gap-4 xl:grid-cols-2">
      <Card>
        <CardHeader>
          <CardTitle>{t("editor.title")}</CardTitle>
          <CardDescription>
            {t("editor.file")} : {selected?.file ?? "—"}
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>{t("editor.locale")}</Label>
              <Select
                value={activeLocale}
                onValueChange={(next) => {
                  if (next) changeLocale(next)
                }}
              >
                <SelectTrigger className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {locales.map((available) => (
                    <SelectItem key={available} value={available}>
                      {available}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label>{t("editor.chooseKey")}</Label>
              <Input
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder={t("editor.searchKey")}
              />
            </div>
          </div>

          <Select
            value={selectedKey}
            onValueChange={(next) => {
              if (next) changeKey(next)
            }}
          >
            <SelectTrigger className="w-full">
              <SelectValue placeholder={t("editor.selectKey")} />
            </SelectTrigger>
            <SelectContent>
              {filtered.slice(0, 500).map((resource) => (
                <SelectItem key={resource.key} value={resource.key}>
                  {resource.key}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          {selected ? (
            <>
              <div className="space-y-2">
                <Label htmlFor="translation">
                  {t("editor.translation")}
                </Label>
                <textarea
                  id="translation"
                  value={value}
                  onChange={(event) => setValue(event.target.value)}
                  rows={4}
                  className="w-full rounded-lg border border-input bg-transparent px-3 py-2 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
                />
              </div>
              <div className="flex items-center gap-2">
                <Button
                  variant="outline"
                  disabled={busy || value === selected.value}
                  onClick={() => void preview()}
                >
                  {t("editor.preview")}
                </Button>
                <Badge variant="outline" className="font-mono text-xs">
                  {selected.locale}
                </Badge>
              </div>
            </>
          ) : (
            <p className="text-sm text-muted-foreground">
              {t("editor.selectKey")}
            </p>
          )}

          {error ? (
            <p className="text-sm text-destructive">{error}</p>
          ) : null}
          {message ? (
            <p className="text-sm text-muted-foreground">{message}</p>
          ) : null}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>{t("editor.preview")}</CardTitle>
          <CardDescription>
            {plan ? (
              <>
                {t("editor.hash")} :{" "}
                <span className="font-mono">
                  {plan.precondition_hash.slice(0, 12)}…
                </span>
              </>
            ) : (
              t("editor.noPlan")
            )}
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <pre className="max-h-96 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap">
            {plan?.diff ?? "—"}
          </pre>
          <div className="flex flex-wrap items-center gap-2">
            <Button disabled={!plan || busy} onClick={() => void apply()}>
              {t("editor.apply")}
            </Button>
            <Button
              variant="outline"
              disabled={!result || busy}
              onClick={() => void rollback()}
            >
              {t("editor.rollback")}
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  )
}
