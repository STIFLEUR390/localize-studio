# Localize Studio

> Local-first desktop workspace for software localization: source code ↔ translation resources ↔ product context ↔ deterministic QA.

Localize Studio sert à **savoir ce qui doit être localisé, où les traductions doivent vivre, pourquoi une formulation est adaptée au produit, et vérifier que le dépôt reste cohérent** après chaque changement.

Ce n'est pas un chatbot de traduction. Les parseurs et les règles déterministes font foi ; l'IA propose, elle ne valide pas.

## Statut

**Phases 0–8 livrées.** Le moteur, le CLI, le Desktop, les providers IA, les workflows pro et le serveur MCP stdio sont en place. Le MCP expose lecture/validation et écriture uniquement via `preview_change_plan` + `apply_change_plan` (hash et confirmation). Voir [`docs/18-MCP.md`](docs/18-MCP.md).

Prochaines étapes : packaging et signature de release, extension des formats en écriture (YAML/PO/PHP), durcissement continu et retours utilisateurs.

## Le problème visé

Les assistants de programmation savent repérer et remplacer des chaînes. Ils ignorent des fichiers sans le dire, créent des clés dans le mauvais namespace, oublient une langue, cassent un placeholder ICU, ou choisissent une traduction littérale hors du domaine métier. Les plateformes de traduction, elles, partent des ressources et non du code.

Localize Studio relie les deux extrémités, avec une trace jusqu'au fichier et à la plage de lignes :

- **Inventaire contrôlé** — `.gitignore` + `.localizeignore` + inclusions forcées, et une raison explicite pour chaque fichier non analysé.
- **Compréhension du code** — AST, symboles, appels i18n, résolution code ↔ ressources.
- **Contexte produit** — domaine, glossaire, ton, avec les preuves qui justifient chaque hypothèse.
- **Intégrité** — clés manquantes ou orphelines, placeholders, pluriels, ICU, doublons candidats.
- **Écriture sûre** — plan, diff, précondition de hash, application sélective, rollback.
- **Agent-ready** — CLI déterministe, sorties JSON stables, Skill livré avec le CLI.

## Stack

| Couche | Choix |
|---|---|
| Desktop | Tauri 2 |
| Frontend | React 19, TypeScript, Vite |
| UI | Tailwind 4, shadcn/ui (Base UI), TanStack Table, Recharts |
| Core métier | Rust (moteur partagé CLI + Desktop) |
| Stockage (prévu) | SQLite + FTS5 + graphe relationnel ciblé |
| Outillage | bun, ESLint, Prettier |

## Démarrage

```bash
bun install

bun run dev        # frontend seul, http://localhost:3000 (invoke Tauri indisponible)
bun run tauri dev  # application desktop complète

bun run typecheck
bun run lint
bun run build
cd src-tauri && cargo check

# moteur Rust + CLI
cargo build -p localize-cli
./target/debug/localize init --source-locale en --target-locale fr
./target/debug/localize index
./target/debug/localize scan
./target/debug/localize status
./target/debug/localize explain-ignore vendor/package/file.php
./target/debug/localize resources export locales/fr.json
```

Le frontend seul suffit pour travailler l'UI ; la CSP et les appels Rust ne se valident qu'avec `bun run tauri dev`. Le moteur `crates/` est un workspace Cargo distinct de l'application Tauri.

## Documentation

Le cadrage produit et technique complet est versionné dans [`docs/`](docs/) (v1.1).

| Document | Objet |
|---|---|
| [`docs/01-PRD.md`](docs/01-PRD.md) | Vision, problème, utilisateurs, modèle économique |
| [`docs/02-CAHIER-DES-CHARGES.md`](docs/02-CAHIER-DES-CHARGES.md) | Périmètre fonctionnel et non fonctionnel |
| [`docs/03-ARCHITECTURE.md`](docs/03-ARCHITECTURE.md) | Architecture logique, crates, stockage, API applicative |
| [`docs/04-SPECIFICATIONS.md`](docs/04-SPECIFICATIONS.md) | Configuration, états, catégories, résolution, validation |
| [`docs/05-ROADMAP.md`](docs/05-ROADMAP.md) | Phases et critères de sortie |
| [`docs/06-UX-UI.md`](docs/06-UX-UI.md) | Navigation, écrans, états visuels |
| [`docs/07-REGLES-METIER.md`](docs/07-REGLES-METIER.md) | Invariants et politique de sécurité |
| [`docs/08-INDEXATION-CODEGRAPH.md`](docs/08-INDEXATION-CODEGRAPH.md) | Indexation, graphe de localisation, analyse de domaine |
| [`docs/09-IA-ET-PROVIDERS.md`](docs/09-IA-ET-PROVIDERS.md) | IA par providers, aucun modèle embarqué |
| [`docs/10-CLI-ET-AGENT-SKILL.md`](docs/10-CLI-ET-AGENT-SKILL.md) | Contrat CLI et Skill d'agent |
| [`docs/11-FORMATS-ET-LANGAGES.md`](docs/11-FORMATS-ET-LANGAGES.md) | Matrice de support par tiers |
| [`docs/12-QUALITE-TESTS-ACCEPTATION.md`](docs/12-QUALITE-TESTS-ACCEPTATION.md) | Corpus de test et gate MVP |
| [`docs/13-SECURITE-PRIVACY.md`](docs/13-SECURITE-PRIVACY.md) | Confidentialité et durcissement |
| [`docs/14-DECISIONS-OUVERTES.md`](docs/14-DECISIONS-OUVERTES.md) | ADR, risques, décisions à trancher |
| [`docs/guide/`](docs/guide/) | Guide d'utilisation illustré : projet sans i18n, projet déjà internationalisé, git et rollback, dépannage — aussi sur le [wiki](https://github.com/STIFLEUR390/localize-studio/wiki) |

Les décisions d'implémentation prises dans le dépôt sont tracées dans [`.ai-memory/decisions.md`](.ai-memory/decisions.md) ; les conventions de code dans [`AGENTS.md`](AGENTS.md).

## Principes non négociables

- Le moteur Rust est la source de vérité. L'IA propose ; les règles déterministes vérifient.
- Aucune écriture de fichier sans plan, diff, précondition de hash et rollback.
- Aucun envoi réseau implicite ; aucun provider IA activé par défaut.
- « Ignoré » n'est jamais silencieux : chaque fichier non analysé expose sa raison.
- L'index et le contexte d'un projet ne contaminent jamais ceux d'un autre.

## Licence

Aucune licence n'est accordée pour l'instant. Le code et la documentation sont publiés à titre de vitrine ; tous droits réservés.
