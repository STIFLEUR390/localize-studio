import { trackedInvoke } from "@/lib/tauri"

export type Locale = string

export type Project = {
  id: string
  root_path: string
  config_version: number
  created_at: number
  updated_at: number
}

export type IndexSummary = {
  files_seen: number
  files_indexed: number
  files_unchanged: number
  files_removed: number
  files_ignored: number
  files_forced: number
}

export type IndexRun = {
  id: number
  project_id: string
  started_at: number
  finished_at: number
  duration_ms: number
  full: boolean
  scope: string[]
  summary: IndexSummary
  config_fingerprint: string
}

export type StatusView = {
  project: Project
  source_locale: Locale
  target_locales: Locale[]
  file_count: number
  graph_nodes: number
  graph_edges: number
  last_run: IndexRun | null
}

export type InventoryEntry = {
  path: string
  is_dir: boolean
  status: "included" | "forced_include" | "ignored"
  reason: { kind: string; [key: string]: unknown } | null
}

export type IndexReport = {
  project_id: string
  started_at: number
  finished_at: number
  duration_ms: number
  full: boolean
  scope: string[]
  summary: IndexSummary
  ignored: InventoryEntry[]
}

export type ProjectConfig = {
  version: number
  source_locale: Locale
  target_locales: Locale[]
  forced_includes: string[]
  excludes: string[]
  max_file_size: number
}

export type SourceSpan = {
  line: number
  column: number
  start: number
  end: number
}

export type CandidateKind = "i18n_call" | "hardcoded_text" | "dynamic_key"

export type StringCandidate = {
  file: string
  text: string
  kind: CandidateKind
  confidence: number
  span: SourceSpan
}

export type UsageStatus = "resolved" | "missing"

export type ResolvedUsage = {
  key: string
  call: string
  file: string
  span: SourceSpan
  status: UsageStatus
}

export type ResourceKey = {
  key: string
  locale: Locale
  value: string
  file: string
}

export type LocaleCoverage = {
  locale: Locale
  keys: number
}

export type CoverageStats = {
  files_analyzed: number
  files_skipped: number
  hardcoded: number
  i18n_calls: number
  resolved_usages: number
  missing_usages: number
  keys_used: number
  orphan_keys: number
  resource_keys: number
  locales: LocaleCoverage[]
}

export type ExtractionReport = {
  generated_at: number
  candidates: StringCandidate[]
  usages: ResolvedUsage[]
  resources: ResourceKey[]
  coverage: CoverageStats
  errors: string[]
}

export type Severity = "error" | "warning" | "info"

export type Issue = {
  rule_id: string
  severity: Severity
  message: string
  file: string | null
  line: number | null
  key: string | null
  locale: Locale | null
  evidence: string | null
  suggested_fix: string | null
}

export type ChangePlan = {
  file: string
  key: string
  old_value: string | null
  new_value: string
  precondition_hash: string
  diff: string
  created_at: number
}

export type ApplyResult = {
  backup_path: string
  file_hash: string
}

export type ConfigPatch = Partial<
  Pick<
    ProjectConfig,
    | "source_locale"
    | "target_locales"
    | "forced_includes"
    | "excludes"
    | "max_file_size"
  >
>

export const api = {
  status: (root: string) =>
    trackedInvoke<StatusView>("localize_status", { root }),
  config: (root: string) =>
    trackedInvoke<ProjectConfig>("localize_config", { root }),
  init: (root: string, source: string, targets: string[], force = false) =>
    trackedInvoke<StatusView>("localize_init", { root, source, targets, force }),
  updateConfig: (root: string, patch: ConfigPatch) =>
    trackedInvoke<ProjectConfig>("localize_update_config", { root, patch }),
  index: (root: string, full: boolean) =>
    trackedInvoke<IndexReport>("localize_index", { root, full }),
  scan: (root: string) =>
    trackedInvoke<ExtractionReport | null>("localize_scan", { root }),
  validate: (root: string) =>
    trackedInvoke<Issue[]>("localize_validate", { root }),
  preview: (root: string, file: string, key: string, value: string) =>
    trackedInvoke<ChangePlan>("localize_preview", { root, file, key, value }),
  apply: (
    root: string,
    file: string,
    key: string,
    value: string,
    hash: string
  ) =>
    trackedInvoke<ApplyResult>("localize_apply", {
      root,
      file,
      key,
      value,
      hash,
    }),
  rollback: (root: string, backup: string, file: string) =>
    trackedInvoke<void>("localize_rollback", { root, backup, file }),
}
