# 04 — Dépannage

## Connexion échouée / `Connection Failed`

- Vérifier que le provider tourne : `curl -s -H "Authorization: Bearer $FREELLMAPI_API_KEY" http://localhost:10100/v1/models`.
- Endpoint doit inclure `/v1` (`http://localhost:10100/v1`), sans slash final.
- `Connexion refusée (os error 111)` : rien n'écoute sur ce port ; lancer le proxy local.

## `503 … model_not_found` à la traduction

Le modèle `auto` n'est pas toujours routé. `Tester` peut réussir (la liste des modèles
répond) alors que la génération échoue.

1. `curl -H "Authorization: Bearer $KEY" http://localhost:10100/v1/models` pour lister les
   identifiants réels (`freellmapi/…`).
2. Mettre un identifiant exact dans le champ **Modèle**, puis **Ajouter / mettre à jour**.

## La clé API n'est pas trouvée

Le provider lit une **variable d'environnement du processus de l'application**, pas un
fichier. Si l'application a été lancée depuis un shell qui ne l'avait pas :

```bash
bash -ic 'source ~/.bashrc; cd localize-studio && bun tauri dev'
```

`Tester` est le moyen le plus rapide de vérifier (l'erreur mentionne l'authentification).

## `aucun fichier de ressources pour <locale> : créez locales/<locale>.json…`

Le remplacement exige des fichiers de ressources existants avec **au moins une clé**. Créer
`locales/fr.json` et `locales/en.json` (voir
[01 — étape 2](01-projet-sans-i18n.md#2-créer-les-fichiers-de-ressources)), puis réindexer.

## `texte introuvable comme nœud de template`

Le remplacement ne traite que les nœuds texte des templates `.vue` : `>texte<`. Ne sont pas
traités :

- les attributs (`placeholder="…"`, `title="…"`, `aria-label="…"`) ;
- le contenu des `<script>` (titres `useHead`, messages d'erreur) ;
- les fichiers sans extension `.vue` (`nuxt.config.ts`, manifeste, README).

Pour un attribut, écrire l'appel à la main : `:placeholder="$t('form.email')"`. La clé peut
être créée avant avec l'Éditeur, puis contrôlée par la QA.

Le texte doit aussi être **encore** en dur : s'il a déjà été remplacé, l'aperçu échoue.

## `le fichier … a changé depuis la lecture`

Un fichier a été modifié après l'aperçu (IDE, formatage, autre agent). Rien n'est écrit.
Relancer **Aperçu du remplacement** puis appliquer.

## `orphan-key` en QA

La clé existe dans les ressources mais aucun appel `$t('…')` ne l'utilise. Soit le texte
reste à migrer, soit la clé est morte : la supprimer du fichier de ressources (Éditeur) ou
la garder si elle sert hors template.

## `missing-key` en QA

Clé appelée dans le code mais définie dans aucune locale. La créer dans **Éditeur** (fichier
de ressources de la locale source + clé + valeur), puis la traduire.

## `missing-locale` en QA

Clé définie dans la source mais absente d'une locale cible. **Traduire le lot** sur
Traduction, puis écrire la valeur avec l'Éditeur.

## `placeholder-missing` / `placeholder-extra`

La traduction ne préserve pas les variables (`{count}`, `%s`, `{{name}}`). Corriger la
valeur dans l'Éditeur ; `Traduire une chaîne` l'aurait signalée avec `À corriger`.

## Pas de branche git créée

- `.git` n'est pas à la racine du projet ouvert (monorepo : ouvrir la racine du dépôt).
- L'aperçu ne contenait aucun changement (fichiers déjà à jour) : rien à commiter.
- `git` absent du `PATH` : le remplacement s'écrit quand même, sans commit (l'interface
  n'affiche alors que le message de sauvegarde).

## Retour arrière d'un remplacement

Voir [03 — Git et rollback](03-git-et-rollback.md#fusionner-ou-revenir-en-arrière) :
`git switch` + `git branch -D`, ou copie depuis `.localize/backups/`.

## Indexation lente ou incomplète

- Les dossiers `node_modules`, `.git`, `.nuxt`, `dist`, `target` sont ignorés par défaut.
- Vérifier `Exclusions` / `Inclusions forcées` dans Paramètres, et `max_file_size`
  (1 Mio par défaut).
- `localize --root . explain-ignore <chemin>` explique pourquoi un fichier est ignoré.
