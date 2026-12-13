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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useI18n } from "@/lib/i18n"
import type { ExtractionReport, Issue, Severity } from "@/lib/api"

export function QaPage({
  issues,
  scan,
  busy,
  onValidate,
}: {
  issues: Issue[]
  scan: ExtractionReport | null
  busy: boolean
  onValidate: () => Promise<void>
}) {
  const { t } = useI18n()
  const [severity, setSeverity] = useState<"all" | Severity>("all")
  const [query, setQuery] = useState("")

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase()
    return issues.filter((issue) => {
      const matchesSeverity =
        severity === "all" || issue.severity === severity
      const matchesQuery =
        !needle ||
        issue.message.toLowerCase().includes(needle) ||
        issue.rule_id.toLowerCase().includes(needle) ||
        (issue.key ?? "").toLowerCase().includes(needle) ||
        (issue.file ?? "").toLowerCase().includes(needle)
      return matchesSeverity && matchesQuery
    })
  }, [issues, severity, query])

  if (!scan) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>{t("qa.title")}</CardTitle>
          <CardDescription>{t("qa.needsIndex")}</CardDescription>
        </CardHeader>
        <CardContent>
          <Button onClick={() => void onValidate()} disabled={busy}>
            {t("qa.run")}
          </Button>
        </CardContent>
      </Card>
    )
  }

  const counts = {
    error: issues.filter((issue) => issue.severity === "error").length,
    warning: issues.filter((issue) => issue.severity === "warning").length,
    info: issues.filter((issue) => issue.severity === "info").length,
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant="destructive">
          {counts.error} {t("qa.errors")}
        </Badge>
        <Badge variant="outline">
          {counts.warning} {t("qa.warnings")}
        </Badge>
        <Badge variant="secondary">
          {counts.info} {t("qa.infos")}
        </Badge>
        <div className="ml-auto flex items-center gap-2">
          <Input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("common.search")}
            className="w-56"
          />
          <Select
            value={severity}
            onValueChange={(value) =>
              setSeverity(value as "all" | Severity)
            }
          >
            <SelectTrigger className="w-40">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">{t("qa.all")}</SelectItem>
              <SelectItem value="error">{t("qa.errors")}</SelectItem>
              <SelectItem value="warning">{t("qa.warnings")}</SelectItem>
              <SelectItem value="info">{t("qa.infos")}</SelectItem>
            </SelectContent>
          </Select>
          <Button
            variant="outline"
            onClick={() => void onValidate()}
            disabled={busy}
          >
            {t("qa.run")}
          </Button>
        </div>
      </div>

      {filtered.length === 0 ? (
        <Card>
          <CardContent className="py-8 text-center text-sm text-muted-foreground">
            {t("qa.noIssues")}
          </CardContent>
        </Card>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("qa.severity")}</TableHead>
              <TableHead>{t("qa.rule")}</TableHead>
              <TableHead>{t("qa.message")}</TableHead>
              <TableHead>{t("qa.location")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {filtered.slice(0, 500).map((issue, index) => (
              <TableRow key={`${issue.rule_id}:${index}`}>
                <TableCell>
                  <Badge variant={severityVariant(issue.severity)}>
                    {issue.severity}
                  </Badge>
                </TableCell>
                <TableCell className="font-mono text-xs">
                  {issue.rule_id}
                </TableCell>
                <TableCell className="max-w-140">
                  <p className="text-sm">{issue.message}</p>
                  {issue.evidence ? (
                    <p className="truncate text-xs text-muted-foreground">
                      {issue.evidence}
                    </p>
                  ) : null}
                </TableCell>
                <TableCell className="text-xs text-muted-foreground">
                  {issue.file
                    ? `${issue.file}${issue.line ? `:${issue.line}` : ""}`
                    : "—"}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </div>
  )
}

function severityVariant(severity: Severity) {
  switch (severity) {
    case "error":
      return "destructive" as const
    case "warning":
      return "outline" as const
    case "info":
      return "secondary" as const
  }
}
