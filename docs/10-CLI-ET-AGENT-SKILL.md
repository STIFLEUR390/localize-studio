# CLI et Skill pour agents IA

## 1. Objectif
Le CLI est une interface de première classe du moteur. Le Skill apprend aux agents à utiliser les commandes Localize Studio plutôt que d'inventer un processus de localisation.

## 2. Commandes candidates

```bash
localize init
localize project status
localize index
localize index --full
localize index --path src/
localize index explain-ignore vendor/package/file.php

localize scan
localize scan --format json
localize strings list --status untranslated
localize strings show <id>

localize resources list
localize resources validate
localize glossary show

localize context inspect
localize context refresh --provider <name>

localize translate suggest --string <id> --locale fr
localize translate batch --filter untranslated --locale fr

localize validate
localize validate --format json
localize plan create --from-scan
localize plan preview <plan-id>
localize plan apply <plan-id>
localize report --format json
```

Les commandes exactes seront figées après le prototype CLI. Éviter de promettre une syntaxe avant validation.

## 3. Contrat agent
- Toute commande d'analyse doit être non interactive en mode `--format json`.
- Codes de sortie stables : succès, issues détectées, erreur d'exécution, configuration invalide.
- Les erreurs incluent un code machine et une explication.
- Les commandes d'écriture exigent un plan et une précondition de hash.
- `--dry-run` est disponible.
- L'agent doit vérifier les résultats après toute modification.
- Les agents ne doivent pas éditer directement les ressources si le CLI peut générer et valider le plan.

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
