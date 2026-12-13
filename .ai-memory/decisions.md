# Décisions techniques

Les décisions produit/architecture vivent dans le pack documentaire (`14-DECISIONS-OUVERTES.md`). Ce fichier trace les choix d'implémentation faits dans le dépôt.

## 2026-12-13 — Stack desktop : Tauri 2 + React 19

Le pack documentaire proposait Tauri 2 + Vue 3 comme candidat (ADR-002). Le dépôt contenait déjà un squelette React 19 + shadcn/ui + TanStack Table + Tailwind 4 + Recharts.

**Décidé :** garder React et clore ADR-002. Motif : réécrire le frontend pour suivre un document est du travail perdu sur la partie la moins différenciante du produit ; l'écosystème table/éditeur/thème est déjà en place.

**Conséquence :** le core Rust reste indépendant du frontend, comme prévu. Spécifique à React : `withGlobalTauri: false`, API via `@tauri-apps/api`.

## 2026-12-13 — CSP stricte activée

`app.security.csp` était `null`. Une application qui affiche du contenu issu de dépôts non fiables ne peut pas tourner sans CSP.

- `csp` (prod) : `default-src 'self'`, `script-src 'self'`, `connect-src ipc: http://ipc.localhost`, pas de `object-src`.
- `devCsp` : ajoute `'unsafe-inline' 'unsafe-eval'` pour les scripts (Vite/HMR) et `ws://localhost:3000`.
- Tauri injecte lui-même les nonces et hashes des assets bundlés : ne pas les déclarer.

## 2026-12-13 — Suppression du scaffolding de démo `greet`

Commande Rust `greet`, composant `Greet`, rendu dans le dashboard : supprimés. Ils n'ont aucun rôle produit et seront remplacés par les vrais use cases (phase 1 : `project_status`, `index`).

## À trancher (repris du pack)

- Éditeur de code / vue diff : CodeMirror vs Monaco.
- Verrou projet : `localize index` en CLI pendant que le Desktop a SQLite ouvert.
- Préservation de format des ressources (patch textuel vs re-sérialisation), notamment PHP array de Laravel.

## 2026-12-13 — CodeGraph Rust / colbymchenry : étude sans embarquement

Deux projets étudiés pour la phase 0 :

- **colbymchenry/codegraph** (MIT, ~80 k étoiles) : noyau Rust + couche TypeScript, SQLite, tree-sitter, 20+ langages, 100 % local, CLI et serveur MCP, auto-sync par watcher. Produit complet et très actif (~2 100 commits), mais ce n'est pas une bibliothèque intégrable : l'adopter voudrait dire dépendre de son binaire, de son schéma et de son rythme de release.
- **sunerpy/codegraph-rust** (MIT, ~28 étoiles) : tree-sitter + SQLite/FTS5, CLI + MCP + viewer, sorties golden déterministes, non publié sur crates.io, workspace Rust lourd.

**Décidé :** ne pas embarquer CodeGraph. Réutiliser les idées qui nous servent (SQLite + tables d'arêtes + FTS5, contrats déterministes, MCP au-dessus des cas d'usage), garder le moteur centré sur la localisation, et laisser un CodeGraph externe disponible comme MCP d'exploration du code pour les agents — sans dépendance runtime.

**Conséquence :** pas de duplication de l'index complet du dépôt ni de résolution de call graph généraliste. Notre graphe reste ciblé code ↔ chaînes ↔ clés ↔ ressources. À revoir si un besoin de résolution cross-fichier généraliste devient mesurable.

## 2026-12-13 — Vertical slice Desktop livré (phase 0, LS-7)

Le slice vertical demandé par la phase 0 est livré avec la phase 3 : dashboard, explorateur et éditeur branchés sur le vrai index (SQLite + extraction), vue de diff avec précondition de hash et rollback. Aucune donnée de démonstration ne subsiste.

**Réserve documentée :** les tables de l'explorateur sont plafonnées à 300 lignes et ne sont pas encore virtualisées. Le volume actuel des fixtures et des petits projets ne le justifie pas ; passer à TanStack Virtual quand un dépôt réel dépasse quelques milliers de lignes affichées.
