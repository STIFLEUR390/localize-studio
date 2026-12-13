# Dépendances — versions installées et pièges d'API

Versions relevées dans `node_modules` (déc. 2026). Les pièges ci-dessous viennent de la doc officielle
(Context7 : `/tauri-apps/tauri-docs`, `/tanstack/table`, `/websites/ui_shadcn`, `/websites/tailwindcss`,
`/recharts/recharts`, `/colinhacks/zod`, `/websites/base-ui_react`, `/vitejs/vite`) — pas de mémoire de modèle.

## Frontend

| Package | Version | Notes utiles |
|---|---|---|
| react / react-dom | 19.3.1 | `StrictMode` actif : les effets se montent deux fois en DEV. |
| vite | 8.4.2 | Bundler **Rolldown** (dépendance `rolldown` incluse). `server.port` 3000 + `strictPort`. |
| typescript | 6.0.3 | `tsconfig.app.json` active `erasableSyntaxOnly` → **interdit** `enum`, `namespace` avec code runtime, propriétés de paramètre, `import = require`, `export =`. Aussi `verbatimModuleSyntax` (imposer `import type`) et `allowImportingTsExtensions`. |
| tailwindcss / @tailwindcss/vite | 4.3.5 | **CSS-first** : `src/index.css` fait `@import "tailwindcss"`, `@theme inline { ... }`, variables oklch dans `:root`. Pas de `tailwind.config.js`. |
| shadcn (CLI) | 4.24.1 | `components.json` : style `base-nova`, `rsc: false`, icônes lucide, aliases `@/components`, `@/lib`, `@/hooks`. Ajouter : `bunx shadcn@latest add <nom>`. `shadcn/tailwind.css` est importé par `index.css`. |
| @base-ui/react | 1.9.0 | Base UI (ex-équipe Radix/Floating UI). Les composants `src/components/ui/*` l'enveloppent. **`asChild` n'existe plus** : utiliser `render={<Button />}`. `className` accepte aussi `(state) => string`. |
| cn | 0.5.2 | Remplacement compilé de `clsx` + `tailwind-merge` (annoncé nov. 2026). `src/lib/utils.ts` fait `export { cn } from "cn"` ; les composants UI importent `cn` directement depuis `"cn"`. Ne pas réintroduire clsx/tailwind-merge. |
| @tanstack/react-table | **9.3.1** | v9 ≠ v8 : `useTable({ features, data, columns })` avec `features = tableFeatures({ columnSortingFeature, sortedRowModel: createSortedRowModel(), ... })`. `useReactTable`, `getCoreRowModel`, `sortingFns` n'existent plus. Les features non déclarées sont tree-shakées. `createColumnHelper<typeof features, Row>()`. |
| recharts | 3.8.0 | v3 : `Tooltip activeIndex` → **`defaultIndex`** ; plus de `ref.current.current` sur `ResponsiveContainer` ; `isFront`/`alwaysShow` supprimés ; ordre de `Legend` modifiable via `itemSorter`. `chart.tsx` réexporte des types (`TooltipValueType`). |
| zod | 4.6.7 | `z.output<T>` remplace `infer`/`TypeOf` ; codes d'issue en chaînes (`"invalid_type"`) ; `z.config` remplace `setErrorMap`. Utilisé pour typer les lignes de la table (`z.infer<typeof schema>`). |
| lucide-react | 1.91.0 | Icônes en composants ; tailles pilotées par `[&_svg:not([class*='size-'])]:size-4` dans les composants UI. |
| sonner / next-themes / cva | 2.0.8 / 0.4.6 / 0.7.1 | `toast()` est importé dans `data-table.tsx` mais `<Toaster />` n'est monté nulle part (et `ui/sonner.tsx` lit `useTheme` de next-themes, alors que le thème vient de `theme-provider.tsx` maison, raccourci `d`, persistance localStorage `theme`). |
| @dnd-kit/* | 6 / 9 / 10 / 3 | Drag & drop des lignes de `data-table.tsx` ; à garder cohérent avec `getRowId`. |

## Desktop / Rust

| Package | Version | Notes utiles |
|---|---|---|
| @tauri-apps/api / @tauri-apps/cli | 2.13.0 | API v2. `withGlobalTauri: true` dans `tauri.conf.json`. |
| tauri (crate) | 2.x | `build.removeUnusedCommands: true` (v2.4+) : les commandes non exposées à l'ACL sont retirées du binaire — une commande appelée uniquement depuis Rust reste valide. |
| tauri-plugin-log | 2 | Cibles configurées dans `lib.rs` : stdout, log dir, webview. **Permission `log:default` obligatoire** dans `capabilities/default.json`, sinon aucune commande du plugin n'est accessible. |
| tauri-plugin-opener | 2 | `opener:default` déclarée ; utilisé côté Rust (`webview.opener().open_url`) et côté front (`@tauri-apps/plugin-opener`). |

## Rappels build / release

- `bun run build` = `tsc -b && vite build` ; un `enum` ou un import inutilisé (`noUnusedLocals`) casse le build.
- Release : tag `v*` ou `workflow_dispatch` → `.github/workflows/release.yml` (tauri-action, draft release, Bun 1.4.4 en CI, `ubuntu-22.04` + libwebkit2gtk-4.1-dev).
- Le crate s'appelle `tauri-native`, lib `tauri_native_lib` ; `main.rs` appelle `tauri_native_lib::run()`.
