# Guide Localize Studio

Localize Studio traduit un projet existant (Nuxt, Vue, Laravel, Astro…) sans l'exécuter :
il indexe les fichiers, repère les textes en dur et les appels i18n, propose des
traductions via un provider local, puis **remplace le texte en dur par un appel i18n**
et met à jour les fichiers de ressources.

Ce guide suit deux situations :

| Situation | Guide |
|---|---|
| Le projet n'a encore aucun système i18n | [01 — Projet sans i18n](01-projet-sans-i18n.md) |
| Le projet utilise déjà `$t()` / `t()` | [02 — Projet déjà internationalisé](02-projet-deja-internationalise.md) |
| Branche git, sauvegardes, retour arrière | [03 — Git et rollback](03-git-et-rollback.md) |
| Messages d'erreur fréquents | [04 — Dépannage](04-depannage.md) |

## Prérequis

- L'application Localize Studio (`bun tauri dev` en développement).
- Un provider compatible OpenAI (`/v1/models`, `/v1/chat/completions`) : local
  (`http://localhost:10100/v1`) ou distant en HTTPS.
- La variable d'environnement qui porte la clé, par exemple `FREELLMAPI_API_KEY`,
  disponible dans le processus de l'application.

## Le parcours en six étapes

### 1. Ouvrir le projet

Tableau de bord → champ **Chemin du projet** → **Ouvrir**.

![Tableau de bord](images/01-tableau-de-bord.png)

### 2. Configurer les langues

Paramètres → **Locale source** (langue actuelle du code) et **Locales cibles**, puis
**Enregistrer**. Exemple : un projet français → source `fr`, cible `en`.

![Configuration du projet](images/04-parametres-config.png)

### 3. Indexer

Bouton **Indexer** dans l'en-tête. L'indexation lit le projet sans l'exécuter et
construit le graphe : fichiers, textes en dur, appels i18n, ressources.

### 4. Choisir un provider et le tester

Traduction → **Providers IA** → Endpoint, Modèle, Variable de clé API →
**Ajouter / mettre à jour** → **Tester**. Attendu : `Connexion OK` et le nombre de
modèles disponibles.

![Provider testé](images/05-provider-teste.png)

### 5. Traduire et valider

Toujours sur **Traduction** : locale cible, texte source, puis **Traduire une chaîne**.
Le résultat affiche `Contrôles OK` (ou `À corriger` avec la liste des problèmes de
placeholders). C'est cette valeur validée qui sera écrite dans les ressources.

![Suggestion validée](images/06-suggestion.png)

### 6. Remplacer dans le code

Bloc **Remplacer le texte en dur** : chemin du fichier source (`app/pages/aide.vue`),
clé (`common.aide`), puis **Aperçu du remplacement**. L'aperçu montre le diff de tous
les fichiers touchés. **Appliquer le remplacement** écrit les fichiers, sauvegarde les
originaux et réindexe le projet.

![Aperçu du remplacement](images/07-apercu-remplacement.png)

![Remplacement appliqué](images/08-remplacement-applique.png)

### Vérifier

Explorateur → onglet **Usages** : la clé apparaît désormais. Qualité → **Lancer la QA** :
plus d'erreur `missing-locale`, et les `orphan-key` restants signalent les clés qui ne
servent nulle part.

![Qualité](images/09-qualite.png)

## Ce que l'application ne fait pas (encore)

- Installer le runtime i18n : c'est une décision de projet (voir le guide 01).
- Créer le tout premier fichier de ressources : le remplacement exige des fichiers
  `locales/<locale>.json` contenant au moins une clé.
- Remplacer un texte dans un attribut HTML, un `<script>` ou un fichier de config :
  seuls les nœuds texte des templates `.vue` sont traités.
- Exécuter le projet, lancer `npm`/`cargo`, ou appeler un shell quelconque.

## Ligne de commande et MCP

Les mêmes cas d'usage existent en CLI (`localize`) et en MCP (`localize-mcp`), avec les
sorties `--json` enveloppées (`schema_version: 1`). Voir `docs/18-MCP.md` et
`skills/localize-studio/SKILL.md` du dépôt.

## Publier ce guide sur le wiki GitHub

Le wiki du dépôt existe déjà (fonction activée). GitHub ne crée le dépôt git du wiki
qu'après la **première page** : ouvrir `https://github.com/STIFLEUR390/localize-studio/wiki`
et enregistrer une page `Home` (contenu libre), puis :

```bash
git clone https://github.com/STIFLEUR390/localize-studio.wiki.git
cp docs/guide/*.md localize-studio.wiki/ && cp -r docs/guide/images localize-studio.wiki/
cd localize-studio.wiki && git add -A && git commit -m "docs: guide d'utilisation" && git push
```

Le fichier `Home.md` peut alors reprendre le contenu de ce `README.md`, et les autres
pages deviennent des liens wiki.
