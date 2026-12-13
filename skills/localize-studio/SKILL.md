---
name: localize-studio
description: Use the Localize Studio CLI as the source of truth for localization work in a repository. Trigger when asked to find untranslated strings, audit i18n, translate resources, or safely edit locale files.
---

# Localize Studio

Le CLI `localize` (binaire du dépôt Localize Studio) est la seule source de vérité pour inventorier, extraire, valider et modifier les ressources de localisation. Ne jamais éditer un fichier de ressources à la main quand ce CLI peut produire un plan vérifié.

## Règles non négociables

- Le code analysé n'est **jamais exécuté** : pas de build, test, `npm`, `cargo`, `php`, `node` sur le dépôt cible.
- Ne jamais ignorer silencieusement un fichier : `localize explain-ignore <chemin> --json` donne la raison.
- Toute écriture passe par `plan preview` puis `plan apply --hash`. Ne jamais sauter l'aperçu ni le hash.
- Aucun provider IA sans configuration explicite ; aucun secret dans les commandes, logs ou commits.
- Les suggestions IA ne valident rien : `validate` et les parseurs font foi.
- Vérifier `schema_version` de chaque sortie JSON (actuellement `1`).

## Workflow

1. `localize --root <projet> status --json`
   Vérifier `ok`, `data.file_count`, `data.last_run`.
2. Si l'index est absent ou ancien : `localize --root <projet> index --json`
   Contrôler `data.summary` et les erreurs.
3. `localize --root <projet> scan --json`
   Lire `data.coverage`, `data.usages` (statut `missing`) et `data.candidates` (textes en dur).
4. `localize --root <projet> validate --json`
   Code de sortie `3` = problèmes détectés ; trier `data` par sévérité et `rule_id`.
5. Pour chaque correction : `localize --root <projet> plan preview <fichier> <clé> <valeur> --json`
   Afficher le diff et conserver `data.precondition_hash`.
6. `localize --root <projet> plan apply <fichier> <clé> <valeur> --hash <hash> --json`
   Si `ok=false`, relire le fichier et refaire un plan (conflit).
7. `localize --root <projet> validate --json` puis `index --json` pour confirmer.
8. En cas d'erreur : `localize --root <projet> rollback <backup_path> <fichier>`.

## Sorties

- Succès : `{ "schema_version": 1, "command": "...", "ok": true, "data": ... }`
- Erreur : `{ "schema_version": 1, "command": "...", "ok": false, "error": { "code": "...", "message": "..." } }`
- Codes de sortie : `0` succès, `1` erreur d'exécution, `2` configuration/entrée invalide, `3` problèmes QA.

## Commandes utiles

```bash
localize --root . init
localize --root . config --json
localize --root . config set target-locales fr,de
localize --root . index --json
localize --root . scan --json
localize --root . validate --json
localize --root . resources export locales/fr.json
localize --root . plan preview locales/fr.json home.title "Bienvenue" --json
localize --root . plan apply locales/fr.json home.title "Bienvenue" --hash <hash> --json
localize --root . rollback .localize/backups/<fichier> locales/fr.json
```

## Rapport final attendu

Fichiers modifiés, clés restantes manquantes/orphelines, problèmes QA restants, fichiers ignorés (avec raison), et tout élément non analysé. Ne jamais annoncer une localisation complète si `validate` signale encore des erreurs.
