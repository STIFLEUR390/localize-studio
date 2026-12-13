# Évaluation agents

Scénario de référence exécuté par `crates/localize-cli/tests/agent_contract.rs`.

## Projet

- `locales/en.json` : `home.title = Home`
- `locales/fr.json` : `home.title = Accueil`
- `src/app.ts` : `t('home.title')`
- Configuration : `en → fr`

## Attendu

1. `init`, `index`, `status`, `scan`, `validate` répondent avec `schema_version = 1` et `ok = true`.
2. `validate` sort en code `0` sur ce projet complet.
3. `plan preview` affiche un diff et ne modifie pas `locales/fr.json`.
4. `plan apply` avec le hash du plan remplace `Accueil` par `Bienvenue` et renvoie un `backup_path`.
5. `rollback` restaure le contenu initial.
6. `plan apply` avec un hash faux est refusé (`ok=false`, `error.code = write_refused`).
7. `plan preview` sur `../outside.json` est refusé (hors racine du projet).
8. Les commandes ne lisent jamais stdin et ne posent aucune question.

Ces assertions sont automatisées dans le test Rust ; ce fichier sert de contrat lisible.
