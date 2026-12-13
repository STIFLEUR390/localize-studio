import { useState } from "react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Checkbox } from "@/components/ui/checkbox"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Separator } from "@/components/ui/separator"
import { useI18n } from "@/lib/i18n"
import type {
  ExtractionReport,
  Issue,
  StatusView,
} from "@/lib/api"

function splitList(value: string) {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean)
}

function formatDate(ms: number | null | undefined) {
  return ms ? new Date(ms).toLocaleString() : "—"
}

export function DashboardPage({
  root,
  status,
  scan,
  issues,
  busy,
  error,
  onOpenProject,
  onInitProject,
  onIndex,
}: {
  root: string
  status: StatusView | null
  scan: ExtractionReport | null
  issues: Issue[]
  busy: boolean
  error: string | null
  onOpenProject: (path: string) => void
  onInitProject: (
    path: string,
    source: string,
    targets: string[]
  ) => Promise<void>
  onIndex: (full: boolean) => Promise<void>
}) {
  const { t } = useI18n()
  const [path, setPath] = useState(root)
  const [source, setSource] = useState("en")
  const [targets, setTargets] = useState("fr")
  const [full, setFull] = useState(false)
  const [message, setMessage] = useState<string | null>(null)

  if (!root) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>{t("dashboard.title")}</CardTitle>
          <CardDescription>{t("dashboard.welcome")}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <form
            className="space-y-2"
            onSubmit={(event) => {
              event.preventDefault()
              if (path.trim()) onOpenProject(path.trim())
            }}
          >
            <Label htmlFor="project-root">{t("project.rootPath")}</Label>
            <div className="flex gap-2">
              <Input
                id="project-root"
                value={path}
                onChange={(event) => setPath(event.target.value)}
                placeholder={t("project.rootPlaceholder")}
                spellCheck={false}
              />
              <Button type="submit" disabled={!path.trim()}>
                {t("common.open")}
              </Button>
            </div>
          </form>
          <Separator />
          <div className="grid gap-3 md:grid-cols-[1fr_1fr_auto]">
            <div className="space-y-2">
              <Label htmlFor="source-locale">
                {t("project.sourceLocale")}
              </Label>
              <Input
                id="source-locale"
                value={source}
                onChange={(event) => setSource(event.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="target-locales">
                {t("project.targetLocales")}
              </Label>
              <Input
                id="target-locales"
                value={targets}
                onChange={(event) => setTargets(event.target.value)}
              />
            </div>
            <Button
              variant="outline"
              className="self-end"
              disabled={!path.trim() || busy}
              onClick={() =>
                onInitProject(path.trim(), source.trim(), splitList(targets))
              }
            >
              {t("common.initialise")}
            </Button>
          </div>
          {error ? (
            <p className="text-sm text-destructive">{error}</p>
          ) : null}
        </CardContent>
      </Card>
    )
  }

  if (!status) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>{t("common.error")}</CardTitle>
          <CardDescription>
            {error ?? t("error.projectMissing")}
          </CardDescription>
        </CardHeader>
        <CardContent className="flex items-center gap-3">
          <Button
            disabled={busy}
            onClick={() => onInitProject(root, "en", ["fr"])}
          >
            {t("common.initialise")}
          </Button>
          <span className="text-sm text-muted-foreground">{root}</span>
        </CardContent>
      </Card>
    )
  }

  const errorIssues = issues.filter(
    (issue) => issue.severity === "error"
  ).length

  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <Metric
          label={t("dashboard.filesIndexed")}
          value={status.file_count.toLocaleString()}
          hint={t("common.files")}
        />
        <Metric
          label={t("dashboard.graph")}
          value={`${status.graph_nodes.toLocaleString()} / ${status.graph_edges.toLocaleString()}`}
          hint={`${t("dashboard.graph")}: nœuds / arêtes`}
        />
        <Metric
          label={t("dashboard.hardcoded")}
          value={(scan?.coverage.hardcoded ?? 0).toLocaleString()}
          hint={t("explorer.candidates")}
        />
        <Metric
          label={t("dashboard.qaIssues")}
          value={errorIssues.toLocaleString()}
          hint={`${issues.length} ${t("dashboard.qaIssues").toLowerCase()}`}
        />
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>{t("dashboard.coverage")}</CardTitle>
            <CardDescription>
              {scan
                ? `${scan.coverage.resource_keys.toLocaleString()} ${t("explorer.resources").toLowerCase()}`
                : t("dashboard.noScan")}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-2">
            {scan?.coverage.locales.map((locale) => (
              <div
                key={locale.locale}
                className="flex items-center justify-between rounded-md border px-3 py-2 text-sm"
              >
                <span className="font-mono">{locale.locale}</span>
                <Badge variant="outline">
                  {locale.keys.toLocaleString()} clés
                </Badge>
              </div>
            ))}
            {!scan ? (
              <p className="text-sm text-muted-foreground">
                {t("dashboard.noScan")}
              </p>
            ) : null}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>{t("common.indexNow")}</CardTitle>
            <CardDescription>
              {t("dashboard.lastRun")} :{" "}
              {formatDate(status.last_run?.finished_at)}
              {status.last_run
                ? ` · ${status.last_run.duration_ms} ms`
                : ""}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <label className="flex items-center gap-2 text-sm">
              <Checkbox
                checked={full}
                onCheckedChange={(checked) => setFull(checked)}
              />
              {t("common.full")}
            </label>
            <div className="flex items-center gap-3">
              <Button
                disabled={busy}
                onClick={() => {
                  setMessage(null)
                  void onIndex(full).then(() =>
                    setMessage(t("dashboard.indexDone"))
                  )
                }}
              >
                {busy ? t("common.indexing") : t("common.indexNow")}
              </Button>
              {message ? (
                <span className="text-sm text-muted-foreground">
                  {message}
                </span>
              ) : null}
            </div>
            {error ? (
              <p className="text-sm text-destructive">{error}</p>
            ) : null}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function Metric({
  label,
  value,
  hint,
}: {
  label: string
  value: string
  hint: string
}) {
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardDescription>{label}</CardDescription>
        <CardTitle className="text-3xl tabular-nums">{value}</CardTitle>
      </CardHeader>
      <CardContent>
        <p className="text-xs text-muted-foreground">{hint}</p>
      </CardContent>
    </Card>
  )
}
