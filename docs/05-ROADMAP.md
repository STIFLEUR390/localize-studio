# Roadmap — Localize Studio

La roadmap est organisée par validation de risques. Les phases ne sont pas des dates garanties.

## Phase 0 — Discovery et prototypes techniques
- Définir le corpus de projets fixtures : Vue/Nuxt, React, Laravel, Rust, Go, Flutter.
- Mesurer Tree-sitter et parseurs natifs sur extraction de chaînes.
- Comparer SQLite + FTS5 + tables d'arêtes avec une solution graphe dédiée.
- Prototype de walker `.gitignore` / `.localizeignore`, inclusion forcée, symlinks et gros dépôts.
- Étudier CodeGraph Rust et le dépôt CodeGraph de colbymchenry : licence, dépendances, couverture, persistance, coût de maintenance et réutilisabilité.
- Vertical slice Desktop (Tauri 2 + React 19, déjà en place) : table virtualisée sur de vraies données d'index, vue diff et éditeur.

**Sortie :** décisions techniques documentées, benchmarks reproductibles, risques connus.

## Phase 1 — Core et index fiable
- Workspace Rust.
- Gestion projet/configuration.
- Inventaire des fichiers et rapport d'exclusions.
- Hashing et index incrémental.
- Stockage SQLite.
- Première version du graphe de localisation.
- CLI `init`, `index`, `status`, `config`.

**Sortie :** le CLI sait expliquer quels fichiers ont été considérés et pourquoi.

## Phase 2 — Ressources et extraction MVP
- JSON comme premier format de ressource.
- JavaScript/TypeScript et Vue comme premiers extracteurs.
- Détection des chaînes et appels i18n.
- Résolution clés ↔ ressources.
- Import/export et édition simple.
- Rapport de couverture.

**Sortie :** un projet Vue/TS peut être indexé, extrait et audité sans IA.

## Phase 3 — Desktop MVP + QA
- Dashboard, explorateur, éditeur, QA et paramètres.
- Validation syntaxique et clés.
- Placeholder checks.
- Clés manquantes/orphelines.
- Détection doublons exacts et candidats.
- Diff, dry-run, application et rollback.
- UI française et anglaise.

**Sortie :** flux complet manuel sur un petit projet réel.

## Phase 4 — Contexte produit et providers IA
- Profil de projet fondé sur preuves.
- Glossaire et terminologie.
- API providers configurable.
- Prompt/context builder.
- Traduction unitaire puis batch.
- Suggestions de namespace/fichier et de clé.
- Tests de provider et limites d'envoi.

**Sortie :** traduction contextuelle mesurable, avec contrôle humain et validation déterministe.

## Phase 5 — CLI agent-ready et Skill
- Commandes non interactives.
- JSON contract versionné.
- `plan`, `preview`, `apply`, `validate`.
- Skill pour agents.
- Fixtures d'évaluation Claude Code/Codex/agents compatibles.
- Démonstrations de workflows agent → validation → correction.

**Sortie :** un agent peut utiliser Localize Studio sans inventer ses propres règles de localisation.

## Phase 6 — Extension des formats et langages
Ordre indicatif :
1. React/JS/TS et Vue/Nuxt approfondis.
2. PHP/Laravel.
3. YAML, PO/POT, ARB, ICU selon demande.
4. Rust et Go.
5. Flutter/Dart.
6. Svelte/Astro et autres formats selon retours.

**Sortie :** matrice de compatibilité claire avec niveaux de couverture.

## Phase 7 — Pro et automatisation
- Workflows batch avancés.
- QA personnalisée.
- Mémoire de traduction avancée.
- Rapports et profils multi-projets.
- CI et intégration Git avancées.
- Partage volontaire glossaire/mémoire entre projets.

## Phase 8 — MCP et écosystème
- Adapter MCP au-dessus des mêmes use cases.
- Outils de lecture et de validation d'abord.
- Écriture uniquement via plan/diff/approval.
- Documentation et tests de compatibilité agents.

## Critères de priorité
Prioriser ce qui renforce : couverture d'analyse, intégrité, traçabilité, confiance utilisateur, fonctionnement local et qualité du workflow agent.
Ne pas ajouter embeddings, base graphe externe ou automatisation IA complexe avant d'avoir prouvé un besoin.
