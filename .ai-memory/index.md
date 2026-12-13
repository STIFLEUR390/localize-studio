# localize-studio — mémoire projet

Application desktop **Tauri 2** (Rust) + frontend **React 19 / Vite 8 / Tailwind 4 / shadcn v4 (style `base-nova`, Base UI)**.
Les composants UI sont générés par shadcn v4 sur **Base UI**, pas sur Radix.

## Liens

- `docs/` — pack documentaire produit/technique (PRD, architecture, règles métier, roadmap, ADR). Lire `docs/README.md` d'abord, puis `01-PRD.md`, `03-ARCHITECTURE.md`, `07-REGLES-METIER.md`, `14-DECISIONS-OUVERTES.md`.
- `AGENTS.md` (racine) — commandes, câblage non évident, conventions.
- `dependencies.md` — versions installées et pièges d'API par version (vérifiés via Context7 / docs officielles, déc. 2026).
- `decisions.md` — journal des décisions d'implémentation (stack React, CSP, suppression du scaffolding).
- `AGENTS.md` (racine) — commandes, câblage non évident, conventions.

## Commandes

```bash
bun install            # jamais npm/pnpm, ne pas régénérer bun.lock
bun run dev            # Vite seul, http://localhost:3000 (strictPort) — invoke/opener KO
bun tauri dev          # app réelle (Rust + webview)
bun run lint && bun run typecheck && bun run build
cd src-tauri && cargo check    # ou cargo clippy
```

Pas de runner de test configuré.

## Architecture en une minute

- `src-tauri/src/lib.rs` : plugin `external-navigation` (liens externes → navigateur système), plugin log, `on_page_load` qui affiche la fenêtre. Aucune commande enregistrée (`greet` supprimé).
- `src-tauri/tauri.conf.json` : `visible: false`, `devUrl` 3000, `beforeDev/BuildCommand` en bun, `removeUnusedCommands: true`.
- `src/main.tsx` : ThemeProvider → ExternalLinkGuard → DebugPanel (DEV seulement) → App.
- `src/App.tsx` : dashboard shadcn (sidebar, cards, chart, table) — démo, à remplacer par les écrans de `06-UX-UI.md`.
- `src/lib/tauri.ts` : `trackedInvoke` / `trackedEmit` + `isTauri` ; `src/lib/debug-events.ts` : bus `ctui:debug`.
- `src/components/data-table.tsx` : TanStack Table **v9**.

## Règles à ne pas casser

- Tout appel Rust passe par `trackedInvoke` (sinon le DebugPanel devient aveugle).
- Toute nouvelle permission/plugin se déclare dans `src-tauri/capabilities/default.json` (fenêtre `main`).
- La version est dupliquée dans `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` : les trois à synchroniser.
- Ne pas éditer `src-tauri/gen/` ni `src-tauri/target/` (générés).
- Prettier : pas de point-virgule, guillemets doubles, 80 colonnes, classes Tailwind triées → `bun run format`.

## Pièges fréquents

| Symptôme | Cause / solution |
|---|---|
| Fenêtre blanche au lancement | `visible: false` + `show()` dans `on_page_load` ; ne pas ajouter un autre `show()`. |
| `invoke` échoue en `bun run dev` | Normal hors webview Tauri : `isTauri()` est faux, l'utiliser pour dégrader. |
| Rien dans le DebugPanel | Panneau monté uniquement en DEV, et seulement pour les appels via `trackedInvoke`/`trackedEmit`. |
| Lien externe mort | Deux couches à mettre à jour : `external_navigation_plugin` (hosts/protocoles) et `ExternalLinkGuard`. |
| `useReactTable is not exported` | Table v9 : `useTable` + `tableFeatures({...})` (voir `dependencies.md`). |
| `<X asChild>` sans effet | Base UI remplace `asChild` par `render={<X />}`. |
| `enum` refusé par tsc | `erasableSyntaxOnly: true` dans `tsconfig.app.json`. |
| `toast()` sans effet | `<Toaster />` n'est monté nulle part ; `ui/sonner.tsx` utilise `next-themes`, alors que l'app fournit son propre `ThemeProvider`. Monter `<Toaster />` dans `main.tsx` et brancher `useTheme` sur `@/components/theme-provider` si besoin. |
| `invoke` casse après ajout de la CSP | `app.security.csp` = prod, `devCsp` = dev ; il faut `connect-src: ipc: http://ipc.localhost` (+ `ws://localhost:3000` en dev). Tauri injecte lui-même les nonces/hashes des assets. |
| Classes Tailwind sans style | Tailwind 4 CSS-first : tout est dans `src/index.css` (`@theme inline`), pas de `tailwind.config.js`. |
