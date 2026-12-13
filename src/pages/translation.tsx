import { useEffect, useMemo, useState } from "react"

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
  type BatchResult,
  type CodemodPlan,
  type DestinationSuggestion,
  type ExtractionReport,
  type GlossaryTerm,
  type ProjectConfig,
  type ProjectProfile,
  type PromptPreview,
  type ProviderConfig,
  type ProviderTest,
  type TranslationSuggestion,
} from "@/lib/api"

const EMPTY_PROVIDER: ProviderConfig = {
  id: "local",
  name: "Local",
  endpoint: "http://127.0.0.1:31415/v1",
  model: "auto",
  api_key_env: "FREELLMAPI_API_KEY",
  timeout_ms: 60_000,
  max_input_chars: 8_000,
  max_batch_items: 5,
  enabled: true,
}

export function TranslationPage({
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
  const [profile, setProfile] = useState<ProjectProfile | null>(null)
  const [glossary, setGlossary] = useState<GlossaryTerm[]>([])
  const [providers, setProviders] = useState<ProviderConfig[]>([])
  const [providerId, setProviderId] = useState("")
  const [providerForm, setProviderForm] =
    useState<ProviderConfig>(EMPTY_PROVIDER)
  const [providerTest, setProviderTest] = useState<ProviderTest | null>(null)
  const [termSource, setTermSource] = useState("")
  const [termPreferred, setTermPreferred] = useState("")
  const [termForbidden, setTermForbidden] = useState("")
  const [termDefinition, setTermDefinition] = useState("")
  const [target, setTarget] = useState(config?.target_locales[0] ?? "")
  const [key, setKey] = useState("")
  const [text, setText] = useState("")
  const [context, setContext] = useState("")
  const [prompt, setPrompt] = useState<PromptPreview | null>(null)
  const [suggestion, setSuggestion] = useState<TranslationSuggestion | null>(
    null
  )
  const [batch, setBatch] = useState<BatchResult | null>(null)
  const [destination, setDestination] = useState<DestinationSuggestion | null>(
    null
  )
  const [codemodFile, setCodemodFile] = useState("")
  const [codemodKey, setCodemodKey] = useState("")
  const [codemodPlan, setCodemodPlan] = useState<CodemodPlan | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [message, setMessage] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    void (async () => {
      try {
        const [loadedProfile, loadedGlossary, loadedProviders] =
          await Promise.all([
            api.profile(root),
            api.glossary(root),
            api.providers(root),
          ])
        if (cancelled) return
        setProfile(loadedProfile)
        setGlossary(loadedGlossary)
        setProviders(loadedProviders)
        const first = loadedProviders.find((provider) => provider.enabled)
        if (first) {
          setProviderId(first.id)
          setProviderForm(first)
        }
      } catch (caught) {
        if (!cancelled) setError(String(caught))
      }
    })()
    return () => {
      cancelled = true
    }
  }, [root])

  const targets = config?.target_locales ?? []
  const activeTarget = targets.includes(target) ? target : (targets[0] ?? "")
  const codemodReady = Boolean(
    codemodFile.trim() &&
    codemodKey.trim() &&
    text.trim() &&
    suggestion?.suggestion
  )

  const keys = useMemo(() => {
    const unique = new Set(scan?.usages.map((usage) => usage.key) ?? [])
    return [...unique].sort()
  }, [scan])

  const sourceValues = useMemo(() => {
    const values = new Map<string, string>()
    if (!scan || !config) return values
    for (const resource of scan.resources) {
      if (resource.locale === config.source_locale) {
        values.set(resource.key, resource.value)
      }
    }
    return values
  }, [scan, config])

  async function run(action: () => Promise<void>) {
    setBusy(true)
    setError(null)
    try {
      await action()
    } catch (caught) {
      setError(String(caught))
    } finally {
      setBusy(false)
    }
  }

  function updateProfile(field: keyof ProjectProfile, value: string) {
    setProfile((current) =>
      current ? { ...current, [field]: value } : current
    )
  }

  return (
    <div className="space-y-4">
      <div className="grid gap-4 xl:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>{t("translation.profile")}</CardTitle>
            <CardDescription>
              {profile?.confirmed
                ? t("translation.confirmed")
                : t("translation.notConfirmed")}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            {profile ? (
              <>
                {(["summary", "domain", "audience", "tone"] as const).map(
                  (field) => (
                    <div key={field} className="space-y-1">
                      <Label htmlFor={`profile-${field}`}>
                        {t(`translation.${field}`)}
                      </Label>
                      <Input
                        id={`profile-${field}`}
                        value={profile[field]}
                        onChange={(event) =>
                          updateProfile(field, event.target.value)
                        }
                      />
                    </div>
                  )
                )}
                {profile.evidence.length ? (
                  <div className="space-y-1">
                    <Label>{t("translation.evidence")}</Label>
                    <ul className="space-y-1 text-xs text-muted-foreground">
                      {profile.evidence.slice(0, 6).map((evidence, index) => (
                        <li key={index} className="rounded bg-muted px-2 py-1">
                          <span className="font-mono">{evidence.source}</span> —{" "}
                          {evidence.excerpt}
                        </li>
                      ))}
                    </ul>
                  </div>
                ) : null}
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    disabled={busy}
                    onClick={() =>
                      void run(async () =>
                        setProfile(await api.refreshProfile(root))
                      )
                    }
                  >
                    {t("translation.refreshProfile")}
                  </Button>
                  <Button
                    disabled={busy}
                    onClick={() =>
                      void run(async () => {
                        setProfile(await api.saveProfile(root, profile))
                        setMessage(t("settings.saved"))
                      })
                    }
                  >
                    {t("translation.saveProfile")}
                  </Button>
                </div>
              </>
            ) : (
              <p className="text-sm text-muted-foreground">
                {t("common.loading")}
              </p>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>{t("translation.glossary")}</CardTitle>
            <CardDescription>
              {glossary.length} {t("translation.glossary").toLowerCase()}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <div className="grid gap-2 sm:grid-cols-2">
              <Input
                value={termSource}
                onChange={(event) => setTermSource(event.target.value)}
                placeholder={t("translation.sourceTerm")}
              />
              <Input
                value={termPreferred}
                onChange={(event) => setTermPreferred(event.target.value)}
                placeholder={t("translation.preferred")}
              />
              <Input
                value={termForbidden}
                onChange={(event) => setTermForbidden(event.target.value)}
                placeholder={t("translation.forbidden")}
              />
              <Input
                value={termDefinition}
                onChange={(event) => setTermDefinition(event.target.value)}
                placeholder={t("translation.definition")}
              />
            </div>
            <Button
              variant="outline"
              disabled={busy || !termSource.trim() || !termPreferred.trim()}
              onClick={() =>
                void run(async () => {
                  const term: GlossaryTerm = {
                    source_term: termSource,
                    locale: activeTarget,
                    preferred: termPreferred,
                    forbidden: termForbidden
                      .split(",")
                      .map((value) => value.trim())
                      .filter(Boolean),
                    definition: termDefinition,
                    notes: "",
                  }
                  setGlossary(await api.addGlossaryTerm(root, term))
                  setTermSource("")
                  setTermPreferred("")
                  setTermForbidden("")
                  setTermDefinition("")
                })
              }
            >
              {t("translation.addTerm")}
            </Button>
            <ul className="space-y-1 text-sm">
              {glossary.map((term) => (
                <li
                  key={`${term.source_term}:${term.locale}`}
                  className="flex items-center justify-between gap-2 rounded border px-2 py-1"
                >
                  <span>
                    <span className="font-mono">{term.source_term}</span> →{" "}
                    {term.preferred}{" "}
                    <Badge variant="outline">{term.locale}</Badge>
                  </span>
                  <Button
                    variant="ghost"
                    size="sm"
                    disabled={busy}
                    onClick={() =>
                      void run(async () =>
                        setGlossary(
                          await api.removeGlossaryTerm(
                            root,
                            term.source_term,
                            term.locale
                          )
                        )
                      )
                    }
                  >
                    {t("translation.delete")}
                  </Button>
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>{t("translation.providers")}</CardTitle>
          <CardDescription>
            {providers.length
              ? providers.map((provider) => provider.id).join(", ")
              : t("translation.noProviders")}
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="grid gap-2 md:grid-cols-3">
            <Input
              value={providerForm.id}
              onChange={(event) =>
                setProviderForm({ ...providerForm, id: event.target.value })
              }
              placeholder={t("translation.providerId")}
            />
            <Input
              value={providerForm.name}
              onChange={(event) =>
                setProviderForm({ ...providerForm, name: event.target.value })
              }
              placeholder="Nom"
            />
            <Input
              value={providerForm.endpoint}
              onChange={(event) =>
                setProviderForm({
                  ...providerForm,
                  endpoint: event.target.value,
                })
              }
              placeholder={t("translation.endpoint")}
            />
            <Input
              value={providerForm.model}
              onChange={(event) =>
                setProviderForm({ ...providerForm, model: event.target.value })
              }
              placeholder={t("translation.model")}
            />
            <Input
              value={providerForm.api_key_env}
              onChange={(event) =>
                setProviderForm({
                  ...providerForm,
                  api_key_env: event.target.value,
                })
              }
              placeholder={t("translation.keyEnv")}
            />
            <Input
              type="number"
              value={providerForm.timeout_ms}
              onChange={(event) =>
                setProviderForm({
                  ...providerForm,
                  timeout_ms: Number(event.target.value) || 0,
                })
              }
              placeholder={t("translation.timeout")}
            />
            <Input
              type="number"
              value={providerForm.max_input_chars}
              onChange={(event) =>
                setProviderForm({
                  ...providerForm,
                  max_input_chars: Number(event.target.value) || 0,
                })
              }
              placeholder={t("translation.maxInput")}
            />
            <Input
              type="number"
              value={providerForm.max_batch_items}
              onChange={(event) =>
                setProviderForm({
                  ...providerForm,
                  max_batch_items: Number(event.target.value) || 0,
                })
              }
              placeholder={t("translation.maxBatch")}
            />
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              disabled={busy}
              onClick={() =>
                void run(async () => {
                  setProviders(await api.saveProvider(root, providerForm))
                  setProviderId(providerForm.id)
                  setProviderTest(null)
                })
              }
            >
              {t("translation.addProvider")}
            </Button>
            <Select
              value={providerId}
              onValueChange={(value) => {
                if (!value) return
                setProviderId(value)
                const selected = providers.find(
                  (provider) => provider.id === value
                )
                if (selected) setProviderForm(selected)
                setProviderTest(null)
              }}
            >
              <SelectTrigger className="w-56">
                <SelectValue placeholder={t("translation.providers")} />
              </SelectTrigger>
              <SelectContent>
                {providers.map((provider) => (
                  <SelectItem key={provider.id} value={provider.id}>
                    {provider.name} ({provider.id})
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Button
              variant="outline"
              disabled={busy || !providerId}
              onClick={() =>
                void run(async () =>
                  setProviderTest(await api.testProvider(root, providerId))
                )
              }
            >
              {busy ? t("translation.testing") : t("translation.test")}
            </Button>
            {providerTest ? (
              <Badge variant={providerTest.ok ? "secondary" : "destructive"}>
                {providerTest.ok
                  ? t("translation.connected")
                  : t("translation.connectionFailed")}{" "}
                — {providerTest.message}
              </Badge>
            ) : null}
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>{t("translation.translate")}</CardTitle>
          <CardDescription>{t("translation.empty")}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="grid gap-2 md:grid-cols-3">
            <Select
              value={activeTarget}
              onValueChange={(value) => {
                if (value) setTarget(value)
              }}
            >
              <SelectTrigger>
                <SelectValue placeholder={t("translation.target")} />
              </SelectTrigger>
              <SelectContent>
                {targets.map((locale) => (
                  <SelectItem key={locale} value={locale}>
                    {locale}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Select
              value={key}
              onValueChange={(value) => {
                if (!value) return
                setKey(value)
                setText(sourceValues.get(value) ?? "")
                setPrompt(null)
                setSuggestion(null)
              }}
            >
              <SelectTrigger>
                <SelectValue placeholder={t("translation.key")} />
              </SelectTrigger>
              <SelectContent>
                {keys.map((available) => (
                  <SelectItem key={available} value={available}>
                    {available}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Input
              value={context}
              onChange={(event) => setContext(event.target.value)}
              placeholder={t("translation.context")}
            />
          </div>
          <textarea
            value={text}
            onChange={(event) => setText(event.target.value)}
            rows={3}
            placeholder={t("translation.sourceText")}
            className="w-full rounded-lg border border-input bg-transparent px-3 py-2 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
          />
          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              disabled={busy || !text.trim()}
              onClick={() =>
                void run(async () =>
                  setPrompt(
                    await api.translationPrompt(
                      root,
                      activeTarget,
                      key,
                      text,
                      context
                    )
                  )
                )
              }
            >
              {t("translation.previewPrompt")}
            </Button>
            <Button
              disabled={busy || !providerId || !text.trim()}
              onClick={() =>
                void run(async () => {
                  setSuggestion(
                    await api.translate(
                      root,
                      providerId,
                      activeTarget,
                      key,
                      text,
                      context
                    )
                  )
                  setBatch(null)
                })
              }
            >
              {t("translation.translateOne")}
            </Button>
            <Button
              variant="outline"
              disabled={busy || !providerId}
              onClick={() =>
                void run(async () => {
                  const result = await api.translateBatch(
                    root,
                    providerId,
                    activeTarget
                  )
                  setBatch(result)
                  setMessage(
                    t("translation.batchDone", {
                      count: result.suggestions.length,
                    })
                  )
                })
              }
            >
              {t("translation.translateBatch")}
            </Button>
            <Button
              variant="ghost"
              disabled={busy || !text.trim()}
              onClick={() =>
                void run(async () =>
                  setDestination(
                    await api.destination(
                      root,
                      activeTarget,
                      text,
                      key || undefined
                    )
                  )
                )
              }
            >
              {t("translation.suggestDestination")}
            </Button>
          </div>

          {prompt ? (
            <pre className="max-h-52 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap">
              {prompt.system}\n\n{prompt.user}
            </pre>
          ) : null}

          {suggestion ? (
            <div className="space-y-2 rounded-md border p-3">
              <div className="flex items-center gap-2">
                <Badge variant={suggestion.valid ? "secondary" : "destructive"}>
                  {suggestion.valid
                    ? t("translation.valid")
                    : t("translation.invalid")}
                </Badge>
                <span className="text-xs text-muted-foreground">
                  {suggestion.provider_name} · {suggestion.model}
                </span>
              </div>
              <p className="text-sm">{suggestion.suggestion}</p>
              {suggestion.issues.length ? (
                <ul className="text-xs text-destructive">
                  {suggestion.issues.map((issue) => (
                    <li key={issue}>{issue}</li>
                  ))}
                </ul>
              ) : null}
            </div>
          ) : null}

          {batch ? (
            <div className="space-y-1 text-sm">
              <p>
                {batch.suggestions.length} suggestions ·{" "}
                {t("translation.skipped", { count: batch.skipped })}
              </p>
              {batch.errors.slice(0, 10).map((item) => (
                <p key={item} className="text-xs text-destructive">
                  {item}
                </p>
              ))}
            </div>
          ) : null}

          {destination ? (
            <div className="rounded-md border p-3 text-sm">
              <p className="font-medium">{t("translation.destination")}</p>
              <p className="font-mono text-xs">{destination.file}</p>
              <p className="font-mono text-xs">{destination.key}</p>
              <p className="text-xs text-muted-foreground">
                {destination.reason}
              </p>
            </div>
          ) : null}

          {error ? <p className="text-sm text-destructive">{error}</p> : null}
          {message ? (
            <p className="text-sm text-muted-foreground">{message}</p>
          ) : null}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>{t("codemod.title")}</CardTitle>
          <CardDescription>{t("codemod.description")}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="grid gap-2 md:grid-cols-2">
            <Input
              value={codemodFile}
              onChange={(event) => {
                setCodemodFile(event.target.value)
                setCodemodPlan(null)
              }}
              placeholder={`${t("codemod.file")} : app/pages/aide.vue`}
            />
            <Input
              value={codemodKey}
              onChange={(event) => {
                setCodemodKey(event.target.value)
                setCodemodPlan(null)
              }}
              placeholder={`${t("codemod.key")} : common.aide`}
            />
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              disabled={busy || !codemodReady}
              onClick={() =>
                void run(async () => {
                  setCodemodPlan(
                    await api.codemodPreview(
                      root,
                      codemodFile,
                      text,
                      codemodKey,
                      suggestion?.suggestion ?? ""
                    )
                  )
                })
              }
            >
              {t("codemod.preview")}
            </Button>
            <Button
              disabled={busy || !codemodPlan}
              onClick={() =>
                void run(async () => {
                  if (!codemodPlan) return
                  const applied = await api.codemodApply(root, codemodPlan)
                  setCodemodPlan(null)
                  setMessage(
                    [
                      t("codemod.applied", { count: applied.backups.length }),
                      applied.branch && applied.commit
                        ? t("codemod.branch", {
                            branch: applied.branch,
                            commit: applied.commit,
                          })
                        : null,
                    ]
                      .filter(Boolean)
                      .join(" ")
                  )
                  await onChanged()
                })
              }
            >
              {t("codemod.apply")}
            </Button>
            {!codemodReady ? (
              <span className="text-xs text-muted-foreground">
                {t("codemod.missing")}
              </span>
            ) : null}
          </div>
          <pre className="max-h-72 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap">
            {codemodPlan
              ? codemodPlan.edits.map((edit) => edit.diff).join("\n")
              : "—"}
          </pre>
        </CardContent>
      </Card>
    </div>
  )
}
