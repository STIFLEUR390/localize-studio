# Localize Studio — Documentation Pack

**Version documentaire :** 1.1 — 13 décembre 2026  
**Statut :** cadrage produit et technique — à valider par prototypes  

**Journal des versions**
- **1.1 (2026-12-13)** — Desktop tranché : Tauri 2 + React 19 (ADR-002 clos). Roadmap phase 0, architecture et décisions structurantes alignées sur le dépôt `localize-studio`.
- **1.0 (2026-12-12)** — Version initiale.
**Positionnement :** workspace local-first de compréhension, gestion, contrôle et maintenance de la localisation logicielle.

## Contenu

| Fichier | Objet |
|---|---|
| `01-PRD.md` | Product Requirements Document |
| `02-CAHIER-DES-CHARGES.md` | Cahier des charges fonctionnel et non fonctionnel |
| `03-ARCHITECTURE.md` | Architecture logique et technique |
| `04-SPECIFICATIONS.md` | Spécifications fonctionnelles détaillées |
| `05-ROADMAP.md` | Phases, livrables et critères de sortie |
| `06-UX-UI.md` | Principes UX/UI, navigation et écrans |
| `07-REGLES-METIER.md` | Règles métier, invariants et politique de sécurité |
| `08-INDEXATION-CODEGRAPH.md` | Indexation, graphe de code et contexte projet |
| `09-IA-ET-PROVIDERS.md` | Architecture IA exclusivement par API/providers |
| `10-CLI-ET-AGENT-SKILL.md` | Contrat CLI et Skill des agents |
| `11-FORMATS-ET-LANGAGES.md` | Formats, frameworks et stratégie de support |
| `12-QUALITE-TESTS-ACCEPTATION.md` | QA, tests et critères d'acceptation |
| `13-SECURITE-PRIVACY.md` | Confidentialité, permissions et sécurité |
| `14-DECISIONS-OUVERTES.md` | ADR provisoires, risques et décisions à valider |
| `REFERENCES.md` | Références externes consultées |

## Décisions structurantes retenues

- Application **Desktop + CLI** dès la première version exploitable.
- Desktop : **Tauri 2 + React 19 + TypeScript + Vite** (décision du 2026-12-13, alignée sur le dépôt `localize-studio`).
- Un seul moteur métier Rust partagé par toutes les interfaces.
- Un **Skill d'agent** documenté et livré avec le CLI ; MCP est reporté à une phase ultérieure.
- Aucun modèle IA embarqué ou imposé. Les capacités IA passent par des providers/API configurables, y compris les serveurs locaux compatibles OpenAI.
- L'indexation du projet, les règles de localisation et les validations structurelles fonctionnent sans IA.
- Index local par projet ; partage inter-projets du glossaire et de la mémoire envisagé ensuite, de façon explicite.
- CodeGraph est une source d'inspiration et un candidat de prototype, pas une dépendance adoptée sans audit.
- La compréhension du domaine du projet sert à fournir du contexte aux traductions, sans autoriser l'IA à inventer ou imposer une interprétation.
- Toute modification de fichiers doit être prévisualisable, validée et réversible.

## Statut des informations

Ce pack consolide les décisions et hypothèses de cadrage connues à cette date. Les technologies précises, performances, compatibilités et prix ne sont pas considérés comme acquis tant qu'un prototype ou une validation utilisateur ne les a pas confirmés.
