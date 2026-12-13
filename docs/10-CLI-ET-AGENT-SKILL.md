# CLI et Skill pour agents IA

## 1. Objectif
Le CLI est une interface de première classe du moteur. Le Skill apprend aux agents à utiliser les commandes Localize Studio plutôt que d'inventer un processus de localisation.

## 2. Commandes implémentées (phase 5)

```bash
localize [--root <projet>] init [--source-locale en] [--target-locale fr] [--force]
localize [--root <projet>] config [--json] [set <clé> <valeur>]
localize [--root <projet>] index [--full] [--path <sous-chemin>] [--json]
localize [--root <projet>] scan [--json]
localize [--root <projet>] status [--json]
localize [--root <projet>] explain-ignore <chemin> [--json]
localize [--root <projet>] validate [--json]
localize [--root <projet>] resources export <fichier> [--output <fichier>] [--force]
localize [--root <projet>] resources validate <fichier>
localize [--root <projet>] resources set <fichier> <clé> <valeur> [--write]
localize [--root <projet>] plan preview <fichier> <clé> <valeur> [--json]
localize [--root <projet>] plan apply <fichier> <clé> <valeur> --hash <hash> [--json]
localize [--root <projet>] rollback <sauvegarde> <fichier> [--json]
localize [--root <projet>] translate string --provider <id> --locale fr --text "..."
localize [--root <projet>] translate batch --provider <id> --locale fr [--limit N] [--queue]
localize [--root <projet>] translate batch --resume <job-id>
localize [--root <projet>] translate jobs [--json]
localize [--root <projet>] memory list|search <texte> --locale fr|add <source> <cible> --locale fr
localize [--root <projet>] qa-rules list|add-file <règles.json>|remove <id>
localize projects list|add <chemin>|remove <chemin>
localize [--root <projet>] report [--workspace] [--json]
localize [--root <projet>] share export <bundle.json>|import <bundle.json>
localize [--root <projet>] ci [--full] [--json]
```

Toutes les commandes d'analyse sont non interactives (stdin fermé, aucun prompt). Les écritures exigent un aperçu puis `--hash` (ou `--write` pour `resources set`). Les commandes de traduction IA passent par le Desktop ou les cas d'usage applicatifs.

## 3. Contrat agent

Chaque sortie `--json` utilise une enveloppe stable :

```json
{ "schema_version": 1, "command": "index", "ok": true, "data": { } }
```

En erreur : `{"schema_version":1,"command":"index","ok":false,"error":{"code":"invalid_config","message":"..."}}` (sur stdout ; le processus garde un code de sortie non nul).

- Codes de sortie : `0` succès, `1` erreur d'exécution, `2` configuration/entrée invalide, `3` problèmes QA.
- `schema_version` est incrémenté à chaque rupture de contrat ; les agents doivent le vérifier.
- Toute commande d'analyse est non interactive.
- Les commandes d'écriture exigent un plan (`plan preview`) et une précondition de hash ; `plan apply` refuse un hash obsolète.
- `resources set` est un aperçu par défaut ; `--write` applique avec vérification de hash.
- Le Skill livré est [`skills/localize-studio/SKILL.md`](../skills/localize-studio/SKILL.md).
- L'agent relance `validate` et `index` après chaque modification et rapporte les fichiers ignorés.

## 4. Skill — workflow normatif

1. Lire le statut du projet et la configuration.
2. Actualiser l'index si nécessaire.
3. Examiner la couverture et les fichiers ignorés.
4. Interroger les chaînes candidates et usages non résolus.
5. Obtenir le contexte et les conventions de ressources.
6. Proposer les changements via un plan.
7. Prévisualiser le diff.
8. Appliquer uniquement après autorisation explicite du workflow.
9. Relancer validation et scan.
10. Rapporter les fichiers modifiés, problèmes restants et éléments non analysés.

## 5. Exemple de contenu du Skill

```markdown
# Localize Studio Skill

Use Localize Studio as the source of truth for localization tasks.

- Never assume a repository scan is complete until `localize index` reports coverage.
- Never ignore or include files silently; inspect the ignore report.
- Never invent resource paths or namespaces when the project index can resolve them.
- Use `localize scan` to discover untranslated candidates.
- Use `localize context inspect` and glossary information before translating ambiguous strings.
- Use `localize plan preview` before applying changes.
- After edits, run `localize validate` and report all remaining errors/warnings.
- Do not claim completion when unsupported or excluded files remain without disclosure.
- Do not send source files to an external provider unless the configured provider and user policy permit it.
```

## 6. Intégration agents
Distribuer un Skill générique, puis des variantes de packaging si nécessaire (Claude Code, Codex, opencode). Les instructions spécifiques à chaque agent doivent rester minimes et pointer vers le même contrat.

## 7. MCP ultérieur
Les futurs outils MCP doivent être des wrappers des use cases :
`project_status`, `index_project`, `find_untranslated_strings`, `get_translation_context`, `suggest_translation`, `validate_project`, `preview_change_plan`, `apply_change_plan`.
Lecture/validation en premier ; écriture soumise aux mêmes contrôles.


## 8. Démonstration agent → validation → correction

```bash
localize --root . status --json
localize --root . index --json
localize --root . scan --json          # couverture, textes en dur, usages manquants
localize --root . validate --json      # code 3 si problèmes
localize --root . plan preview locales/fr.json home.title "Bienvenue" --json
# relire le diff, conserver data.precondition_hash
localize --root . plan apply locales/fr.json home.title "Bienvenue" --hash <hash> --json
localize --root . validate --json
localize --root . index --json
# en cas d'erreur
localize --root . rollback .localize/backups/<fichier> locales/fr.json
```

Scénario automatisé correspondant : [`crates/localize-cli/tests/agent_contract.rs`](../crates/localize-cli/tests/agent_contract.rs) et [`evals/agent/README.md`](../evals/agent/README.md).


## 9. CI et intégration Git

```bash
localize --root . ci --json
```

`ci` exécute une indexation (incrémentale par défaut), puis la QA complète (règles personnalisées incluses). Il sort en code `3` dès qu'un problème est détecté, `2` sur configuration invalide, `1` sur erreur d'exécution. La sortie JSON contient `data.index.summary`, `data.issues`, `data.errors`, `data.warnings`.

Workflow GitHub Actions livré : [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) (tests Rust, clippy `-D warnings`, lint/typecheck/build frontend).

Pour un dépôt consommateur, ajouter une étape :

```yaml
- name: Localize QA
  run: |
    cargo install --path /chemin/vers/localize-studio/crates/localize-cli
    localize --root . ci --json
```

Les rapports multi-projets se lisent avec `localize report --workspace --json` (registre local `projects.json`, aucun envoi réseau). Les bundles de partage glossaire/mémoire sont explicites : `localize share export` / `share import`, version de schéma vérifiée.


## 10. MCP

Le serveur MCP stdio expose les mêmes cas d'usage avec lecture/validation d'abord et écriture via plan/approbation : [`18-MCP.md`](18-MCP.md).
