import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useState,
  type ReactNode,
} from "react"

export const LANGUAGES = ["fr", "en"] as const
export type Language = (typeof LANGUAGES)[number]

const fr = {
  "nav.workspace": "Espace de travail",
  "nav.dashboard": "Tableau de bord",
  "nav.explorer": "Explorateur",
  "nav.editor": "Éditeur",
  "nav.qa": "Qualité",
  "nav.settings": "Paramètres",
  "common.refresh": "Actualiser",
  "common.indexNow": "Indexer",
  "common.indexing": "Indexation…",
  "common.loading": "Chargement…",
  "common.save": "Enregistrer",
  "common.search": "Rechercher",
  "common.none": "Aucun résultat",
  "common.error": "Erreur",
  "common.full": "Réindexation complète",
  "common.open": "Ouvrir",
  "common.initialise": "Initialiser",
  "common.files": "fichiers",
  "common.close": "Fermer",
  "project.none": "Aucun projet ouvert",
  "project.rootPath": "Chemin du projet",
  "project.rootPlaceholder": "/chemin/vers/le/projet",
  "project.sourceLocale": "Locale source",
  "project.targetLocales": "Locales cibles (séparées par des virgules)",
  "dashboard.title": "Tableau de bord",
  "dashboard.welcome":
    "Ouvrez un projet localisé : l'index, l'extraction et la QA restent sur votre machine.",
  "dashboard.filesIndexed": "Fichiers indexés",
  "dashboard.graph": "Graphe",
  "dashboard.hardcoded": "Textes en dur",
  "dashboard.qaIssues": "Problèmes QA",
  "dashboard.coverage": "Couverture par locale",
  "dashboard.lastRun": "Dernière indexation",
  "dashboard.never": "Jamais",
  "dashboard.noScan": "Aucune analyse : lancez une indexation.",
  "dashboard.indexDone": "Indexation terminée",
  "dashboard.indexFailed": "Indexation impossible",
  "explorer.title": "Explorateur",
  "explorer.candidates": "Chaînes",
  "explorer.usages": "Usages",
  "explorer.resources": "Ressources",
  "explorer.kind": "Type",
  "explorer.allKinds": "Tous les types",
  "explorer.text": "Texte",
  "explorer.confidence": "Confiance",
  "explorer.call": "Appel",
  "explorer.key": "Clé",
  "explorer.value": "Valeur",
  "explorer.file": "Fichier",
  "explorer.locale": "Locale",
  "explorer.status": "Statut",
  "explorer.resolved": "Résolue",
  "explorer.missing": "Manquante",
  "explorer.hardcoded": "Texte en dur",
  "explorer.i18nCall": "Appel i18n",
  "explorer.dynamicKey": "Clé dynamique",
  "explorer.limit": "Affichage limité à {count} lignes.",
  "explorer.empty": "Lancez une indexation pour explorer les chaînes.",
  "editor.title": "Éditeur",
  "editor.locale": "Locale",
  "editor.chooseKey": "Choisir une clé",
  "editor.searchKey": "Filtrer les clés…",
  "editor.translation": "Traduction",
  "editor.preview": "Aperçu du diff",
  "editor.apply": "Appliquer",
  "editor.rollback": "Annuler ce changement",
  "editor.noPlan": "Aucun aperçu : prévisualisez le diff avant d'appliquer.",
  "editor.applied": "Changement appliqué. Sauvegarde : {path}",
  "editor.rolledBack": "Changement annulé.",
  "editor.selectKey": "Sélectionnez une clé à modifier.",
  "editor.file": "Fichier",
  "editor.hash": "Hash attendu",
  "editor.noResources": "Aucune ressource pour cette locale.",
  "qa.title": "Qualité",
  "qa.run": "Lancer la QA",
  "qa.all": "Tous",
  "qa.errors": "Erreurs",
  "qa.warnings": "Avertissements",
  "qa.infos": "Infos",
  "qa.rule": "Règle",
  "qa.message": "Message",
  "qa.location": "Emplacement",
  "qa.noIssues": "Aucun problème détecté.",
  "qa.needsIndex": "Lancez une indexation avant la QA.",
  "qa.severity": "Sévérité",
  "settings.title": "Paramètres",
  "settings.uiLanguage": "Langue de l'interface",
  "settings.french": "Français",
  "settings.english": "Anglais",
  "settings.theme": "Thème",
  "settings.light": "Clair",
  "settings.dark": "Sombre",
  "settings.system": "Système",
  "settings.projectConfig": "Configuration du projet",
  "settings.forcedIncludes": "Inclusions forcées (une par ligne)",
  "settings.excludes": "Exclusions (une par ligne)",
  "settings.maxFileSize": "Taille maximale (octets)",
  "settings.saved": "Configuration enregistrée.",
  "settings.reinit": "Réinitialiser la configuration",
  "settings.confirmReinit":
    "Écraser la configuration existante par en → fr ? Cette action ne supprime pas l'index.",
  "settings.noProject": "Ouvrez un projet pour modifier sa configuration.",
  "error.projectMissing": "Configuration absente. Initialisez le projet.",
} as const

export type TranslationKey = keyof typeof fr

const en: Record<TranslationKey, string> = {
  "nav.workspace": "Workspace",
  "nav.dashboard": "Dashboard",
  "nav.explorer": "Explorer",
  "nav.editor": "Editor",
  "nav.qa": "Quality",
  "nav.settings": "Settings",
  "common.refresh": "Refresh",
  "common.indexNow": "Index",
  "common.indexing": "Indexing…",
  "common.loading": "Loading…",
  "common.save": "Save",
  "common.search": "Search",
  "common.none": "No results",
  "common.error": "Error",
  "common.full": "Full reindex",
  "common.open": "Open",
  "common.initialise": "Initialize",
  "common.files": "files",
  "common.close": "Close",
  "project.none": "No project open",
  "project.rootPath": "Project path",
  "project.rootPlaceholder": "/path/to/project",
  "project.sourceLocale": "Source locale",
  "project.targetLocales": "Target locales (comma separated)",
  "dashboard.title": "Dashboard",
  "dashboard.welcome":
    "Open a localized project: indexing, extraction and QA stay on your machine.",
  "dashboard.filesIndexed": "Indexed files",
  "dashboard.graph": "Graph",
  "dashboard.hardcoded": "Hardcoded strings",
  "dashboard.qaIssues": "QA issues",
  "dashboard.coverage": "Coverage by locale",
  "dashboard.lastRun": "Last index run",
  "dashboard.never": "Never",
  "dashboard.noScan": "No analysis yet: run an index.",
  "dashboard.indexDone": "Indexing finished",
  "dashboard.indexFailed": "Indexing failed",
  "explorer.title": "Explorer",
  "explorer.candidates": "Strings",
  "explorer.usages": "Usages",
  "explorer.resources": "Resources",
  "explorer.kind": "Kind",
  "explorer.allKinds": "All kinds",
  "explorer.text": "Text",
  "explorer.confidence": "Confidence",
  "explorer.call": "Call",
  "explorer.key": "Key",
  "explorer.value": "Value",
  "explorer.file": "File",
  "explorer.locale": "Locale",
  "explorer.status": "Status",
  "explorer.resolved": "Resolved",
  "explorer.missing": "Missing",
  "explorer.hardcoded": "Hardcoded text",
  "explorer.i18nCall": "i18n call",
  "explorer.dynamicKey": "Dynamic key",
  "explorer.limit": "Showing the first {count} rows.",
  "explorer.empty": "Run an index to explore strings.",
  "editor.title": "Editor",
  "editor.locale": "Locale",
  "editor.chooseKey": "Choose a key",
  "editor.searchKey": "Filter keys…",
  "editor.translation": "Translation",
  "editor.preview": "Preview diff",
  "editor.apply": "Apply",
  "editor.rollback": "Revert this change",
  "editor.noPlan": "No preview: check the diff before applying.",
  "editor.applied": "Change applied. Backup: {path}",
  "editor.rolledBack": "Change reverted.",
  "editor.selectKey": "Select a key to edit.",
  "editor.file": "File",
  "editor.hash": "Expected hash",
  "editor.noResources": "No resources for this locale.",
  "qa.title": "Quality",
  "qa.run": "Run QA",
  "qa.all": "All",
  "qa.errors": "Errors",
  "qa.warnings": "Warnings",
  "qa.infos": "Info",
  "qa.rule": "Rule",
  "qa.message": "Message",
  "qa.location": "Location",
  "qa.noIssues": "No issues found.",
  "qa.needsIndex": "Run an index before QA.",
  "qa.severity": "Severity",
  "settings.title": "Settings",
  "settings.uiLanguage": "Interface language",
  "settings.french": "French",
  "settings.english": "English",
  "settings.theme": "Theme",
  "settings.light": "Light",
  "settings.dark": "Dark",
  "settings.system": "System",
  "settings.projectConfig": "Project configuration",
  "settings.forcedIncludes": "Forced includes (one per line)",
  "settings.excludes": "Excludes (one per line)",
  "settings.maxFileSize": "Maximum size (bytes)",
  "settings.saved": "Configuration saved.",
  "settings.reinit": "Reset configuration",
  "settings.confirmReinit":
    "Overwrite the existing configuration with en → fr? This does not delete the index.",
  "settings.noProject": "Open a project to edit its configuration.",
  "error.projectMissing": "Configuration missing. Initialize the project.",
}

const dictionaries: Record<Language, Record<TranslationKey, string>> = {
  fr,
  en,
}

const STORAGE_KEY = "localize.language"

type I18nValue = {
  language: Language
  setLanguage: (language: Language) => void
  t: (
    key: TranslationKey,
    variables?: Record<string, string | number>
  ) => string
}

const I18nContext = createContext<I18nValue | undefined>(undefined)

function format(template: string, variables?: Record<string, string | number>) {
  if (!variables) return template
  return template.replace(/\{(\w+)\}/g, (_, name: string) =>
    name in variables ? String(variables[name]) : `{${name}}`
  )
}

export function I18nProvider({ children }: { children: ReactNode }) {
  const [language, setLanguage] = useState<Language>(() => {
    const stored = window.localStorage.getItem(STORAGE_KEY)
    return stored === "en" ? "en" : "fr"
  })

  useEffect(() => {
    window.localStorage.setItem(STORAGE_KEY, language)
    document.documentElement.lang = language
  }, [language])

  const t = useCallback<I18nValue["t"]>(
    (key, variables) => format(dictionaries[language][key] ?? key, variables),
    [language]
  )

  return (
    <I18nContext.Provider value={{ language, setLanguage, t }}>
      {children}
    </I18nContext.Provider>
  )
}

export function useI18n() {
  const value = useContext(I18nContext)
  if (!value) {
    throw new Error("useI18n must be used within an I18nProvider")
  }
  return value
}
