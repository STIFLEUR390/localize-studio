# AGENTS.md

Tauri 2 desktop app: React 19 + Vite 8 + Tailwind 4 + shadcn (`base-nova` style) frontend, Rust backend in `src-tauri/`.
`README.md` documents the product intent and current state; `package.json` and `src-tauri/tauri.conf.json` remain the source of truth for the stack.

**Toujours répondre en français** dans ce dépôt : explications, plans, messages de commit et commentaires de tâches.

## Commands

Use **bun** (`bun.lock`; `tauri.conf.json` calls `bun run dev|build`). Do not use npm/pnpm and do not regenerate lockfiles.

- `bun run dev` — Vite only on port 3000 (`strictPort`). Runs in a browser but every `invoke` / opener call fails; use for fast UI work.
- `bun tauri dev` — the real app (Rust + webview).
- `bun run typecheck` (`tsc --noEmit`), `bun run lint`, `bun run build` (`tsc -b && vite build`), `bun run format` (Prettier).
- Rust: `cargo check` / `cargo clippy` / `cargo build` inside `src-tauri/`.
- Core Rust + CLI (workspace racine, séparé de `src-tauri/`) : `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `cargo build -p localize-cli` → `target/debug/localize`.
- CLI : `init`, `config`, `index`, `scan`, `status`, `explain-ignore`, `validate`, `resources`, `plan preview|apply`, `codemod preview|apply`, `rollback`, `translate string|batch|jobs`, `memory`, `qa-rules`, `projects`, `report`, `share`, `ci`. Sorties `--json` enveloppées (`schema_version: 1`). Codes : `0` succès, `1` exécution, `2` configuration, `3` QA. Skill : `skills/localize-studio/SKILL.md`.
- Desktop : pages dans `src/pages/` (`dashboard`, `explorer`, `editor`, `translation`, `qa`, `settings`), client typé dans `src/lib/api.ts`, i18n FR/EN dans `src/lib/i18n.tsx`. Toutes les commandes Tauri sont dans `src-tauri/src/commands.rs`.

No test runner is configured for the frontend. Verify with `bun run lint` → `bun run typecheck` → `bun run build`, plus `cargo check` when Rust changed and `cargo test --workspace` when the core changed.

## Suivi des tâches — Kaneo MCP

Le développement est piloté dans Kaneo (serveur MCP `kaneo`), pas dans un fichier TODO.

- Workspace : `GAiYlKA3Nr2yEh3Ea40IY0f0tvK4rjQ0`
- Projet : `yd91xmboc1099ukt423rxaus` (clé `LS`, titres `LS-<numéro>`)
- Colonnes/statuts : `to-do`, `in-progress`, `in-review`, `done`
- Correspondance avec la roadmap : une tâche parente par phase (`docs/05-ROADMAP.md`), une sous-tâche par livrable, relations `subtask` ; les phases sont chaînées par des relations `blocks`.
- Labels de workspace : `v1`, `v1.5`, `v2`, `infra`, `frontend`, `backend`, `docs`.
- Outils utiles : `list_tasks` (pagination, `relatedPage` pour les labels), `get_task_relations`, `create_task`, `create_task_relation`, `update_task_status`, `attach_label_to_task`, `create_task_comment`.

Boucle de travail : prendre la première tâche `to-do` débloquée → `in-progress` → coder → vérifier → commit → `in-review`/`done` + commentaire avec le hash du commit.

## MCP Tauri — inspection de l'app en dev

Serveur `@hypothesi/tauri-mcp-server` (binaire `mcp-server-tauri`, installé globalement), déclaré dans `opencode.json` à la racine sous la clé `mcp.tauri`. Il parle au plugin Rust `tauri-plugin-mcp-bridge` de l'application en cours d'exécution.

- Prérequis : `bun tauri dev` lancé (build debug). Le bridge est enregistré **uniquement** sous `#[cfg(debug_assertions)]` dans `src-tauri/src/lib.rs` et bindé sur `127.0.0.1:9223`.
- Déclaration : dépendance `tauri-plugin-mcp-bridge` dans `src-tauri/Cargo.toml`, permission `mcp-bridge:default` dans `src-tauri/capabilities/default.json`.
- Redémarrer OpenCode après modification de `opencode.json`. Si `mcp-server-tauri` n'est pas dans le `PATH`, mettre le chemin absolu dans `mcp.tauri.command`.
- Workflow : `driver_session` (`start`) → `webview_dom_snapshot` / `webview_screenshot` / `webview_find_element` → `webview_interact` / `webview_keyboard` → `read_logs`, puis `driver_session` (`stop`).
- IPC et backend : `ipc_monitor`, `ipc_get_captured`, `ipc_execute_command`, `ipc_get_backend_state`, `ipc_emit_event`. Fenêtres : `manage_window`. Mobile : `list_devices`.
- Sécurité : WebSocket non authentifié, donc jamais en release ni exposé hors de `127.0.0.1` ; les captures vont dans `/tmp`, pas dans le dépôt.
- Réutiliser cet outil pour vérifier un écran ou un parcours réel plutôt que `bun run dev` (qui n'a ni Rust ni IPC).

## MCP Localize Studio

- Serveur stdio : `crates/localize-mcp`, binaire `localize-mcp` (`cargo build -p localize-mcp`). Il expose les cas d'usage de `localize-application`, sans logique dupliquée.
- Outils lecture/validation : `project_status`, `index_project`, `scan_project`, `find_untranslated_strings`, `get_translation_context`, `validate_project`, `suggest_translation_destination`.
- Écriture : `preview_change_plan` puis `apply_change_plan` avec `hash` **et** `confirm=true`. Ne jamais contourner l'aperçu ni écrire directement.
- Aucun réseau, aucun provider IA, aucun shell ; mêmes règles de confinement que le CLI.
- Documentation et configuration client : `docs/18-MCP.md`.

## Livraison (git)

- Commits sur la branche principale (`main`), **un commit par tâche/sous-tâche Kaneo** terminée, puis `git push origin main`.
- Vérifier les GitHub Actions (`gh run list`, `gh run watch`) quand le push le justifie ; seul le workflow `Release` (tag `v*` ou dispatch) existe aujourd'hui, donc un push simple ne le déclenche pas.
- Message de commit au format `<type>(<scope>): <résumé>`, en français, et référencer `LS-<numéro>` dans le corps.

## Sécurité — code analysé

Les règles complètes sont dans [`docs/13-SECURITE-PRIVACY.md`](docs/13-SECURITE-PRIVACY.md), section « Analyse de code non fiable ». À respecter dans tout le moteur et le CLI :

- **Ne jamais exécuter** le code analysé : pas de `cargo`/`rustc`/`node`/`php`/`python`/`dart`, pas de `build.rs`, script npm, test ou binaire du dépôt.
- Les parseurs sont des bibliothèques in-process ; aucun `std::process::Command` dans les crates d'analyse.
- Lecture seule, taille et profondeur bornées, UTF-8 vérifié ; aucune allocation non bornée.
- Symlinks non suivis, `..` rejeté, chemins canoniques confinés à la racine ; le writer vérifie hash + containment + backup.
- Une copie de travail `.txt` éventuelle est read-only, sans bit exécutable, et **n'est pas une sandbox** : ne jamais renommer l'original ni restaurer une extension à sa place.
- Tauri : capabilities minimales, CSP explicite, validation des entrées IPC, aucun plugin shell, bridge MCP strictement dev/localhost.
- Le CLI n'interpole rien dans un shell et ne journalise aucun secret.

La phase « Phase sécurité — analyse statique et durcissement » (Kaneo) porte les sous-tâches de vérification.

## Non-obvious wiring

- The main window is created `visible: false` and shown from `src-tauri/src/lib.rs` `on_page_load` once the page reports `Finished`. A blank window on launch means that hook didn't run — don't add another `show()` call.
- External links are handled twice on purpose: `external_navigation_plugin` in `lib.rs` (navigation, internal hosts allowlisted there) and `ExternalLinkGuard` (in-app anchor clicks via `plugin-opener`). Add new protocols/hosts in both places.
- Frontend → Rust : `src-tauri/src/commands.rs` expose `localize_status/config/init/update_config/index/scan/validate/preview/apply/rollback`, enregistrées via `invoke_handler` dans `lib.rs`. Toujours les appeler avec `trackedInvoke()` de `@/lib/tauri` (il émet les événements de debug), jamais `invoke` brut.
- Security: `tauri.conf.json` sets `app.security.csp` (prod) and `devCsp` (Vite on `localhost:3000`). Tauri injects its own asset nonces/hashes — never hardcode them. Any `invoke` fails if `connect-src` loses `ipc: http://ipc.localhost`. Do not revert to `"csp": null`: the app renders content coming from untrusted repositories.
- IA : configuration dans `.localize/providers.json`, clé **uniquement** via variable d'environnement, endpoint HTTPS ou localhost. Aucun appel réseau sans action explicite ; `translate_*` ne modifie jamais une ressource (passer par `preview_change`/`apply_change`).
- `DebugPanel` is dev-only (`import.meta.env.DEV`) and listens for the window custom event `ctui:debug` from `src/lib/debug-events.ts`. Rust logging goes to stdout, log dir, and webview (`attachConsole`).
- New Tauri plugin permissions must be declared in `src-tauri/capabilities/default.json` (window label `main`).
- Imports use `@/*` → `src/*` (alias in both `vite.config.ts` and `tsconfig.app.json`).
- `cn` is re-exported from the `cn` package in `src/lib/utils.ts`; don't replace it with clsx/tailwind-merge.
- `src-tauri/` is **excluded** from the root Cargo workspace (`exclude = ["src-tauri"]`) : lancer `cargo check` / `cargo build` depuis `src-tauri/`, et `cargo test --workspace` depuis la racine pour le moteur uniquement.

## Version-specific API (don't code from memory)

- **TanStack Table v9** (`@tanstack/react-table` 9.x): `useTable({ features, data, columns })` with `features = tableFeatures({ ... })` and row-model factories like `createSortedRowModel()`. `useReactTable` / `getCoreRowModel` / `sortingFns` are gone. See `src/components/data-table.tsx`.
- **shadcn v4 on Base UI**: components wrap `@base-ui/react/*`; there is no `asChild` — use `render={<Button />}`.
- **Tailwind 4 CSS-first**: tokens live in `src/index.css` (`@theme inline`, oklch vars); there is no `tailwind.config.js`.
- **Recharts 3**: `Tooltip activeIndex` → `defaultIndex`.
- **Zod 4**: `z.output<T>`, string issue codes.
- `tsconfig.app.json` sets `erasableSyntaxOnly` + `verbatimModuleSyntax`: no `enum`, no parameter properties, use `import type`.

Deeper notes (verified versions, pitfalls, diagnosis table) live in `.ai-memory/index.md` and `.ai-memory/dependencies.md`.

## Conventions and gotchas

- shadcn components live in `src/components/ui/`; add with `bunx shadcn@latest add <name>` — `components.json` drives style/aliases.
- Prettier: no semicolons, double quotes, width 80, Tailwind class sorting. Run `bun run format` before finishing.
- The version is duplicated in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`; keep all three in sync.
- The Rust crate is `tauri-native` / lib `tauri_native_lib`; `main.rs` calls `tauri_native_lib::run()` — renaming means touching both.
- Release: push a `v*` tag or run the `Release` workflow (`.github/workflows/release.yml`) — builds Windows/macOS/Linux with `tauri-action` and creates a draft GitHub release.
- Mise à jour : `tauri-plugin-updater` + `tauri-plugin-process`, endpoint `releases/latest/download/latest.json`, clé publique dans `src-tauri/tauri.conf.json`, clé privée **hors dépôt** (`~/.config/localize-studio/updater.key`) et secret GitHub `TAURI_SIGNING_PRIVATE_KEY`. `bun tauri build` exige `TAURI_SIGNING_PRIVATE_KEY` (ou échoue sur `createUpdaterArtifacts`).
- Instance unique : `tauri-plugin-single-instance` enregistré en premier dans `src-tauri/src/lib.rs` (restaure et focalise la fenêtre existante).
- `src-tauri/gen/` and `src-tauri/target/` are generated; never edit or commit them.
