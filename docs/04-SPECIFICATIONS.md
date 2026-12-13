# Spécifications fonctionnelles détaillées

## 1. Configuration projet

Fichier proposé : `.localize/config.toml` (format à confirmer).

```toml
schema_version = 1
project_name = "Example App"
source_locale = "en"
target_locales = ["fr", "de"]

[scan]
respect_gitignore = true
ignore_file = ".localizeignore"
follow_symlinks = false
max_file_size_kb = 2048

[resources]
root = "locales"
layout = "{locale}/{namespace}.json"
default_namespace = "common"

[context]
readme_files = ["README.md", "docs/product.md"]
require_user_confirmation = true
```

Les règles d'exclusion et d'inclusion peuvent être configurées dans `.localizeignore` avec une syntaxe documentée de type gitignore, plus des inclusions forcées. La priorité entre règles doit être explicite et testée.

## 2. États des fichiers

`discovered → filtered → queued → indexed | unsupported | parse_error | skipped | failed`

Chaque état expose une raison. « Ignoré » n'est jamais silencieux.

## 3. Types de chaînes candidates

- `ui_literal`
- `attribute_literal`
- `accessibility_text`
- `notification`
- `email_template`
- `validation_message`
- `server_message`
- `log_or_debug`
- `test_fixture`
- `comment_or_documentation`
- `unknown`

Les extracteurs attribuent une catégorie initiale ; les règles et l'utilisateur peuvent la corriger.

## 4. Résolution code ↔ ressources

Pour chaque usage i18n, conserver :
- expression d'appel ;
- nom de fonction/API détectée ;
- clé littérale ou expression dynamique ;
- locale/namespace résolu si déterminable ;
- fichier de ressource candidat ;
- statut `resolved`, `missing_key`, `dynamic_unresolved`, `ambiguous`, `unsupported`.

Les clés dynamiques ne doivent pas être déclarées manquantes si l'analyse statique ne peut pas les évaluer. Elles sont signalées séparément.

## 5. Profil de contexte projet

Structure logique :
- `product_summary`
- `domain`
- `subdomains`
- `audience`
- `user_roles`
- `tone`
- `terminology`
- `ambiguous_terms`
- `evidence[]`
- `confidence`
- `confirmed_by_user`
- `updated_at`

Chaque affirmation importante doit pointer vers une preuve (README, code, documentation, glossaire ou confirmation humaine). L'IA peut proposer un profil, mais l'utilisateur peut le modifier et le figer.

## 6. Suggestions de destination

Le système combine :
1. règles explicites de namespace ;
2. structure du dossier/composant ;
3. usages voisins et clés existantes ;
4. graphe code et module/feature ;
5. profil et glossaire ;
6. suggestion IA si activée.

La suggestion retourne fichier cible, namespace, clé proposée, justification, alternatives et confiance. Les règles explicites priment sur l'IA.

## 7. Détection de doublons

Catégories :
- clé identique dans un même espace ;
- clé identique dans plusieurs fichiers ;
- valeur exacte identique ;
- texte normalisé identique ;
- similarité sémantique éventuelle.

Une valeur identique n'est pas nécessairement un doublon : « OK », « Save » ou « Cancel » peuvent être réutilisés. Ne jamais fusionner automatiquement sur la seule similarité.

## 8. Validation

Sévérités :
- `error`: violation certaine (JSON invalide, clé référencée absente dans un contexte statiquement résolu, placeholder perdu).
- `warning`: risque ou incohérence (clé orpheline, traduction manquante selon politique).
- `suggestion`: amélioration possible (terme non conforme, doublon probable, style).

Chaque issue doit inclure règle, preuve, emplacement, langues concernées et action possible.

## 9. Formats de sortie CLI

- `table` pour humains.
- `json` pour agents et intégrations.
- `sarif` éventuellement pour CI ultérieure.

Schéma JSON versionné, stable et documenté. Les messages destinés aux humains ne doivent pas être le seul contrat machine.

## 10. Gestion des changements externes

- Comparer les hashes avant écriture.
- Si le contenu diffère, invalider le plan.
- Ne jamais écraser un changement externe sans nouveau diff.
- Préserver les commentaires et styles de sérialisation autant que possible.
- En cas d'échec partiel, restaurer les fichiers déjà modifiés ou signaler précisément l'état et proposer rollback.
