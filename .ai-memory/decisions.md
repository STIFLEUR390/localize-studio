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
