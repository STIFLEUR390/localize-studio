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
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/components/ui/tabs"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { useI18n } from "@/lib/i18n"
import type { CandidateKind, ExtractionReport } from "@/lib/api"

const LIMIT = 300

export function ExplorerPage({
  scan,
  busy,
  onRefresh,
}: {
  scan: ExtractionReport | null
  busy: boolean
  onRefresh: () => void
}) {
  const { t } = useI18n()
  const [query, setQuery] = useState("")
  const [kind, setKind] = useState<"all" | CandidateKind>("all")

  if (!scan) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>{t("explorer.title")}</CardTitle>
          <CardDescription>{t("explorer.empty")}</CardDescription>
        </CardHeader>
        <CardContent>
          <Button onClick={onRefresh} disabled={busy}>
            {t("common.refresh")}
          </Button>
        </CardContent>
      </Card>
    )
  }

  const needle = query.trim().toLowerCase()
  const matches = (value: string) =>
    !needle || value.toLowerCase().includes(needle)

  const candidates = scan.candidates
    .filter(
      (candidate) =>
        (kind === "all" || candidate.kind === kind) &&
        (matches(candidate.text) || matches(candidate.file))
    )
    .slice(0, LIMIT)
  const usages = scan.usages
    .filter((usage) => matches(usage.key) || matches(usage.file))
    .slice(0, LIMIT)
  const resources = scan.resources
    .filter(
      (resource) =>
        matches(resource.key) ||
        matches(resource.value) ||
        matches(resource.locale)
    )
    .slice(0, LIMIT)

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <Input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t("common.search")}
          className="max-w-sm"
        />
        <Select
          value={kind}
          onValueChange={(value) => setKind(value as "all" | CandidateKind)}
        >
          <SelectTrigger className="w-48">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="all">{t("explorer.allKinds")}</SelectItem>
            <SelectItem value="i18n_call">
              {t("explorer.i18nCall")}
            </SelectItem>
            <SelectItem value="hardcoded_text">
              {t("explorer.hardcoded")}
            </SelectItem>
            <SelectItem value="dynamic_key">
              {t("explorer.dynamicKey")}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>

      <Tabs defaultValue="candidates">
        <TabsList>
          <TabsTrigger value="candidates">
            {t("explorer.candidates")} ({scan.candidates.length})
          </TabsTrigger>
          <TabsTrigger value="usages">
            {t("explorer.usages")} ({scan.usages.length})
          </TabsTrigger>
          <TabsTrigger value="resources">
            {t("explorer.resources")} ({scan.resources.length})
          </TabsTrigger>
        </TabsList>

        <TabsContent value="candidates" className="mt-4 space-y-2">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>{t("explorer.text")}</TableHead>
                <TableHead>{t("explorer.kind")}</TableHead>
                <TableHead className="text-right">
                  {t("explorer.confidence")}
                </TableHead>
                <TableHead>{t("explorer.file")}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {candidates.map((candidate) => (
                <TableRow key={`${candidate.file}:${candidate.span.start}`}>
                  <TableCell className="max-w-120 truncate font-mono text-xs">
                    {candidate.text}
                  </TableCell>
                  <TableCell>
                    <Badge variant={kindVariant(candidate.kind)}>
                      {kindLabel(candidate.kind, t)}
                    </Badge>
                  </TableCell>
                  <TableCell className="text-right tabular-nums">
                    {candidate.confidence}%
                  </TableCell>
                  <TableCell className="text-xs text-muted-foreground">
                    {candidate.file}:{candidate.span.line}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <LimitNote count={candidates.length} />
        </TabsContent>

        <TabsContent value="usages" className="mt-4 space-y-2">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>{t("explorer.key")}</TableHead>
                <TableHead>{t("explorer.call")}</TableHead>
                <TableHead>{t("explorer.status")}</TableHead>
                <TableHead>{t("explorer.file")}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {usages.map((usage) => (
                <TableRow key={`${usage.file}:${usage.span.start}`}>
                  <TableCell className="font-mono text-xs">
                    {usage.key}
                  </TableCell>
                  <TableCell className="text-xs">{usage.call}</TableCell>
                  <TableCell>
                    <Badge
                      variant={
                        usage.status === "resolved" ? "secondary" : "destructive"
                      }
                    >
                      {usage.status === "resolved"
                        ? t("explorer.resolved")
                        : t("explorer.missing")}
                    </Badge>
                  </TableCell>
                  <TableCell className="text-xs text-muted-foreground">
                    {usage.file}:{usage.span.line}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <LimitNote count={usages.length} />
        </TabsContent>

        <TabsContent value="resources" className="mt-4 space-y-2">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>{t("explorer.key")}</TableHead>
                <TableHead>{t("explorer.locale")}</TableHead>
                <TableHead>{t("explorer.value")}</TableHead>
                <TableHead>{t("explorer.file")}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {resources.map((resource) => (
                <TableRow
                  key={`${resource.locale}:${resource.key}:${resource.file}`}
                >
                  <TableCell className="font-mono text-xs">
                    {resource.key}
                  </TableCell>
                  <TableCell>
                    <Badge variant="outline">{resource.locale}</Badge>
                  </TableCell>
                  <TableCell className="max-w-80 truncate text-sm">
                    {resource.value}
                  </TableCell>
                  <TableCell className="text-xs text-muted-foreground">
                    {resource.file}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <LimitNote count={resources.length} />
        </TabsContent>
      </Tabs>
    </div>
  )
}

function LimitNote({ count }: { count: number }) {
  const { t } = useI18n()
  if (count < LIMIT) return null
  return (
    <p className="text-xs text-muted-foreground">
      {t("explorer.limit", { count })}
    </p>
  )
}

function kindLabel(kind: CandidateKind, t: ReturnType<typeof useI18n>["t"]) {
  switch (kind) {
    case "i18n_call":
      return t("explorer.i18nCall")
    case "hardcoded_text":
      return t("explorer.hardcoded")
    case "dynamic_key":
      return t("explorer.dynamicKey")
  }
}

function kindVariant(kind: CandidateKind) {
  switch (kind) {
    case "i18n_call":
      return "secondary" as const
    case "hardcoded_text":
      return "outline" as const
    case "dynamic_key":
      return "destructive" as const
  }
}
