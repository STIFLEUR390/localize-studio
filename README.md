# Localize Studio

Workspace local-first pour comprendre, gérer, contrôler et maintenir la localisation d'une application : liaison **code source ↔ ressources ↔ contexte produit ↔ validation**.

Le cadrage produit et technique complet vit hors du dépôt :
`/home/herold/Musique/localize-studio-documentation-v1/localize-studio-documentation`
(lire `README.md` puis `01-PRD.md`, `03-ARCHITECTURE.md`, `07-REGLES-METIER.md`).

## Stack retenue

| Couche | Choix |
|---|---|
| Desktop | Tauri 2 |
| Frontend | React 19 + TypeScript + Vite |
| UI | Tailwind 4, shadcn/ui (base-ui), TanStack Table, Recharts, Sonner, lucide |
| Formatage / lint | Prettier + ESLint |
| Gestionnaire de paquets | bun |
| Core métier | Rust (à extraire en crates quand les frontières seront stables) |

La décision React remplace le candidat Vue 3 du pack documentaire (voir `14-DECISIONS-OUVERTES.md`, ADR-002).

## Commandes

```bash
bun install
bun run dev        # frontend seul, http://localhost:3000
bun run tauri dev  # application desktop
bun run build      # typecheck + build frontend
bun run typecheck
bun run lint
bun run format
```

## État du dépôt

Squelette de travail, pas encore un produit :

- `src/App.tsx` + `src/components/*` = **dashboard de démonstration** shadcn (cartes, graphique, table, sidebar). À remplacer écran par écran par les vues de `06-UX-UI.md` (Overview, Project Index, Strings, Resources…).
- `src/app/dashboard/data.json` = données fictives de la démo.
- `src/lib/tauri.ts`, `src/lib/debug-events.ts`, `src/components/debug-panel.tsx` = outillage de dev (invoke tracé, liens externes), conservé.
- Aucun cas d'usage métier Rust n'est encore implémenté (pas de scan, pas d'index, pas de ressources).

## Règles non négociables (extraites du cadrage)

- Le moteur Rust est la source de vérité ; l'IA propose, les règles déterministes vérifient.
- Aucune écriture sans plan + diff + précondition de hash + rollback.
- Aucun envoi réseau implicite ; provider IA désactivé par défaut.
- « Ignoré » n'est jamais silencieux : tout fichier non analysé expose sa raison.
- Le contexte d'un projet ne contamine jamais celui d'un autre.
