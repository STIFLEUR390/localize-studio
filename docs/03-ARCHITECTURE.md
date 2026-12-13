# Architecture technique — Localize Studio

## 1. Principes

1. **Rust core-first :** logique métier indépendante de l'interface.
2. **Ports & adapters :** fichiers, bases, parseurs, providers IA et interfaces derrière des contrats.
3. **Index local par projet :** isolation par défaut.
4. **AST d'abord :** Tree-sitter ou parseurs natifs selon le langage ; heuristiques uniquement comme complément.
5. **Graphe ciblé :** stocker les relations utiles à la localisation, pas répliquer toute la connaissance du dépôt sans nécessité.
6. **IA optionnelle :** aucune validation structurelle ne dépend d'un LLM.
7. **Write-safe :** plan, diff, validation, application atomique et rollback.

## 2. Vue logique

```text
┌──────────────────────────────────────────────────────────┐
│ Interfaces                                                │
│ Desktop UI                         CLI                    │
│ (Tauri 2 + React 19)               (Rust binary)          │
└───────────────────────┬──────────────────────────────────┘
                        │ Application API / Use cases
┌───────────────────────▼──────────────────────────────────┐
│ Localize Core — Rust                                      │
│ Project · Config · Index · Extraction · Resources         │
│ Context · Glossary · Translation · QA · Change Plan       │
└──────────────┬──────────────────────────────┬──────────────┘
               │                              │
┌──────────────▼─────────────┐  ┌─────────────▼─────────────┐
│ Analysis adapters          │  │ External providers        │
│ File walker · Tree-sitter  │  │ OpenAI-compatible APIs    │
│ Format parsers · Watcher   │  │ Cloud APIs / local server │
└──────────────┬─────────────┘  └───────────────────────────┘
               │
┌──────────────▼───────────────────────────────────────────┐
│ Local persistence                                          │
│ SQLite metadata + FTS / graph tables / resource snapshots  │
│ Project config · cache · audit/change history              │
└──────────────────────────────────────────────────────────┘

Future: MCP adapter calls the same Application API.
```

## 3. Workspace Rust proposé

```text
crates/
  localize-domain/       # entities, value objects, invariants
  localize-application/  # use cases and ports
  localize-indexer/      # walker, filters, hashes, incremental index
  localize-graph/        # nodes, edges, queries, graph persistence
  localize-parsers/      # Tree-sitter and language adapters
  localize-extractors/   # hard-coded text and i18n call extraction
  localize-resources/    # JSON/YAML/PO/ARB/ICU adapters
  localize-context/      # project profile and evidence model
  localize-translation/  # translation workflow and prompt assembly
  localize-providers/    # HTTP clients and provider registry
  localize-qa/           # deterministic validators
  localize-writer/       # safe edits, diff, atomic apply, rollback
  localize-storage/      # SQLite migrations and repositories
  localize-cli/          # CLI binary
  localize-desktop/      # desktop bridge, if shared crate needed
```

Éviter de créer toutes les crates immédiatement si elles sont trop petites : commencer par modules internes, extraire en crates lorsque les frontières sont stables.

## 4. Data model conceptuel

- `Project`: id, root_path, source_locale, target_locales, profile_id, config_version.
- `ProjectFile`: path, kind, language, size, content_hash, status, last_indexed_at.
- `Symbol`: file_id, symbol_kind, name, qualified_name, range.
- `StringCandidate`: id, source_text, normalized_text, source_location, candidate_kind, status, confidence, context_ref.
- `TranslationKey`: id, namespace, key, resource_file, locale, value, message_format.
- `UsageReference`: candidate/key, source_location, call_expression, resolution_status.
- `GraphNode/GraphEdge`: relations code, feature, string, key, resource, locale, glossary term.
- `ProjectProfile`: domain hypotheses, product summary, audience, tone, evidence refs, confirmation state.
- `GlossaryTerm`: source_term, target_locale, preferred_translation, forbidden_forms, definition, notes.
- `ProviderConfig`: provider_id, endpoint, model, secret_ref, capabilities, limits.
- `ChangePlan`: file preconditions, edits, validation results, approval state.
- `Issue`: severity, rule_id, location, evidence, suggested_fix.

## 5. Index et stockage

SQLite est le candidat initial recommandé :
- tables relationnelles pour projet, fichiers, clés, références, issues et historique ;
- FTS5 pour recherche textuelle ;
- tables d'arêtes pour le graphe de localisation ;
- éventuellement extension/stockage vectoriel ultérieur si un besoin mesuré existe.

Ne pas choisir une base graphe externe ou une base vectorielle au MVP. Évaluer d'abord les requêtes nécessaires et les performances réelles.

Le contenu complet des fichiers n'a pas besoin d'être dupliqué dans la base : conserver hash, positions, extraits limités et snapshots de changement selon le besoin. Ne jamais indexer ni envoyer secrets et binaires.

## 6. Indexation incrémentale

1. Résoudre les règles d'inclusion/exclusion.
2. Énumérer les chemins et expliquer le statut de chacun.
3. Calculer taille, type et hash.
4. Comparer avec l'index existant.
5. Parser uniquement les fichiers nouveaux ou modifiés.
6. Remplacer les nœuds/relations issus d'un fichier modifié.
7. Résoudre à nouveau les références affectées.
8. Marquer les relations dépendantes comme à recalculer si nécessaire.
9. Enregistrer le rapport d'indexation.

Les changements de configuration, règles d'exclusion ou versions de parseurs peuvent invalider une partie de l'index.

## 7. Architecture Desktop

**Décision (2026-12-13) : Tauri 2 + React 19 + TypeScript + Vite**, avec Tailwind 4, shadcn/ui (base-ui), TanStack Table et Recharts. Le squelette existe déjà dans le dépôt `localize-studio` ; le choix a été aligné sur lui plutôt que de réécrire le frontend.

C'est une application dense : tables virtualisées, navigation latérale stable, éditeur de traduction multi-colonnes, diff et rollback. Le frontend appelle des commandes/use cases Rust et ne réimplémente jamais les règles métier.

Contraintes qui découlent de ce choix :
- CSP explicite obligatoire (`app.security.csp` et `app.security.devCsp`) : l'application affiche du contenu issu de dépôts non fiables.
- Éditeur de code et diff à évaluer séparément (CodeMirror/Monaco) ; TanStack Table couvre la table, pas l'éditeur.
- `withGlobalTauri` reste désactivé ; les API passent par `@tauri-apps/api`.

## 8. API applicative interne

Les interfaces utilisent des cas d'usage stables :
- `OpenProject`
- `ConfigureProject`
- `RunIndex`
- `GetIndexCoverage`
- `FindStringCandidates`
- `ResolveTranslationReferences`
- `GetProjectContext`
- `SuggestResourceDestination`
- `ValidateProject`
- `BuildChangePlan`
- `PreviewChangePlan`
- `ApplyChangePlan`

Le CLI, Desktop et futur MCP sont des adaptateurs de ces cas d'usage.

## 9. Sécurité d'écriture

Chaque plan contient :
- chemins ciblés ;
- hash attendu avant modification ;
- patch/diff ;
- raisons et règles ;
- validations avant/après ;
- approbation utilisateur ou mode explicite autorisé ;
- sauvegarde/rollback.

Si un fichier a changé depuis la création du plan, l'application doit refuser et demander une nouvelle analyse.
