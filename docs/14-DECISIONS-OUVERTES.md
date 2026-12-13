# Décisions ouvertes, risques et ADR provisoires

## ADR-001 — Core Rust indépendant
**Décision provisoire :** oui.  
Motif : réutilisation Desktop/CLI/MCP, performances et séparation métier/UI.

## ADR-002 — Desktop
**Décision (2026-12-13) :** Tauri 2 + React 19 + TypeScript + Vite, Tailwind 4, shadcn/ui (base-ui), TanStack Table, Recharts.
**Motif :** le dépôt `localize-studio` contient déjà ce squelette (sidebar, header, table, thème, CSP, plugin de liens externes). Le pack proposait Tauri 2 + Vue 3 comme candidat ; réécrire le frontend pour suivre un document aurait été du travail perdu sur la partie la moins différenciante du produit.
**Conséquence :** la décision UI ne doit pas influencer le core. L'éditeur de code et la vue diff restent à trancher séparément (CodeMirror vs Monaco).

## ADR-003 — Stockage
**Candidat MVP :** SQLite + FTS5 + graphe relationnel ciblé.  
**À mesurer :** volume, traversées, recherche et index incrémental.

## ADR-004 — CodeGraph
**Décision :** étude et prototype, pas dépendance immédiate.  
Audit de code, licence, dépendances, architecture et couverture avant réutilisation.

## ADR-005 — IA
**Décision :** providers API uniquement, aucun modèle embarqué.  
L'architecture doit permettre providers locaux et cloud sans dépendance à un fournisseur.

## ADR-006 — Distribution initiale
**Décision :** Desktop + CLI. Skill agent dès la première version agent-ready. MCP après validation du contrat CLI.

## Risques principaux
1. Scope trop large en langages/frameworks.
2. Faux positifs de chaînes UI.
3. Résolution incorrecte des clés dynamiques.
4. Mauvaise interprétation du domaine produit.
5. Dépendance à un moteur graphe trop lourd.
6. Préservation imparfaite des fichiers lors de l'écriture.
7. Coût et confidentialité des appels IA.
8. Complexité d'un éditeur desktop de qualité.

## Questions à trancher par prototype
- Tree-sitter seul ou parseurs complémentaires pour Vue/JSX/PHP/Dart ?
- SQLite suffit-il pour le graphe de localisation ?
- Quels fichiers de contexte lire automatiquement, lesquels demander à l'utilisateur ?
- Quelle stratégie de préservation du format JSON/YAML/PO ?
- Quel composant d'éditeur/diff (CodeMirror vs Monaco) sur les ressources et les patchs ?
- Quelles capacités IA sont indispensables au premier lancement ?
- Quelle licence Community/Pro et quel mode de licence offline ?

## Risque produit à surveiller
Le produit ne doit pas devenir un « code graph généraliste + chatbot ». Sa spécialité doit rester la localisation : chaînes, ressources, contexte métier, qualité, intégrité et workflow de publication.
