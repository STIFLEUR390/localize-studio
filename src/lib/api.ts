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

export type CodemodEdit = {
  file: string
  precondition_hash: string
  new_content: string
  diff: string
}

export type CodemodPlan = {
  schema_version: number
  created_at: number
  key: string
  source_text: string
  target_value: string
  edits: CodemodEdit[]
}

export type CodemodApplied = {
  backups: string[]
  branch: string | null
  commit: string | null
}

export type ApplyResult = {
  backup_path: string
  file_hash: string
}

export type Evidence = {
  source: string
  excerpt: string
}

export type ProjectProfile = {
  summary: string
  domain: string
  audience: string
  tone: string
  evidence: Evidence[]
  confirmed: boolean
  updated_at: number
}

export type GlossaryTerm = {
  source_term: string
  locale: string
  preferred: string
  forbidden: string[]
  definition: string
  notes: string
}

export type ProviderConfig = {
  id: string
  name: string
  endpoint: string
  model: string
  api_key_env: string
  timeout_ms: number
  max_input_chars: number
  max_batch_items: number
  enabled: boolean
}

export type ProviderTest = {
  ok: boolean
  latency_ms: number
  provider_id: string
  model: string
  message: string
}

export type PromptPreview = {
  system: string
  user: string
}

export type TranslationSuggestion = {
  key: string
  locale: string
  source_text: string
  suggestion: string
  provider_id: string
  provider_name: string
  model: string
  prompt: PromptPreview
  valid: boolean
  issues: string[]
  created_at: number
}

export type BatchResult = {
  provider_id: string
  locale: string
  suggestions: TranslationSuggestion[]
  errors: string[]
  skipped: number
}

export type DestinationSuggestion = {
  file: string
  key: string
  reason: string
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
    trackedInvoke<StatusView>("localize_init", {
      root,
      source,
      targets,
      force,
    }),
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
  codemodPreview: (
    root: string,
    file: string,
    text: string,
    key: string,
    value: string
  ) =>
    trackedInvoke<CodemodPlan>("localize_codemod_preview", {
      root,
      file,
      text,
      key,
      value,
    }),
  codemodApply: (root: string, plan: CodemodPlan) =>
    trackedInvoke<CodemodApplied>("localize_codemod_apply", { root, plan }),
  rollback: (root: string, backup: string, file: string) =>
    trackedInvoke<void>("localize_rollback", { root, backup, file }),
  profile: (root: string) =>
    trackedInvoke<ProjectProfile>("localize_profile", { root }),
  refreshProfile: (root: string) =>
    trackedInvoke<ProjectProfile>("localize_profile_refresh", { root }),
  saveProfile: (root: string, profile: ProjectProfile) =>
    trackedInvoke<ProjectProfile>("localize_profile_save", { root, profile }),
  glossary: (root: string) =>
    trackedInvoke<GlossaryTerm[]>("localize_glossary", { root }),
  addGlossaryTerm: (root: string, term: GlossaryTerm) =>
    trackedInvoke<GlossaryTerm[]>("localize_glossary_add", { root, term }),
  removeGlossaryTerm: (root: string, term: string, locale: string) =>
    trackedInvoke<GlossaryTerm[]>("localize_glossary_remove", {
      root,
      term,
      locale,
    }),
  providers: (root: string) =>
    trackedInvoke<ProviderConfig[]>("localize_providers", { root }),
  saveProvider: (root: string, provider: ProviderConfig) =>
    trackedInvoke<ProviderConfig[]>("localize_provider_save", {
      root,
      provider,
    }),
  deleteProvider: (root: string, id: string) =>
    trackedInvoke<ProviderConfig[]>("localize_provider_delete", { root, id }),
  testProvider: (root: string, id: string) =>
    trackedInvoke<ProviderTest>("localize_provider_test", { root, id }),
  translationPrompt: (
    root: string,
    target: string,
    key: string,
    text: string,
    context: string
  ) =>
    trackedInvoke<PromptPreview>("localize_translation_prompt", {
      root,
      target,
      key,
      text,
      context,
    }),
  translate: (
    root: string,
    provider: string,
    target: string,
    key: string,
    text: string,
    context: string
  ) =>
    trackedInvoke<TranslationSuggestion>("localize_translate", {
      root,
      provider,
      target,
      key,
      text,
      context,
    }),
  translateBatch: (
    root: string,
    provider: string,
    target: string,
    limit?: number
  ) =>
    trackedInvoke<BatchResult>("localize_translate_batch", {
      root,
      provider,
      target,
      limit,
    }),
  destination: (root: string, target: string, text: string, key?: string) =>
    trackedInvoke<DestinationSuggestion>("localize_destination", {
      root,
      target,
      text,
      key,
    }),
}
