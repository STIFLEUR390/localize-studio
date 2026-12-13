# 01 — Projet sans i18n

Cas : le projet contient du texte en dur et **aucun runtime i18n**. Objectif : poser un
socle propre (runtime + fichiers de ressources), puis laisser l'application remplacer les
textes un par un.

> L'application ne modifie pas `package.json` et n'installe rien : ajouter le runtime i18n
> reste une décision de projet, faite une fois. Les étapes 1 et 2 se font donc dans
> l'éditeur de code, une seule fois ; tout le reste se fait dans l'interface.

## 1. Ajouter le runtime i18n

Exemple Nuxt 4 avec `@nuxtjs/i18n` (les principes sont les mêmes avec `vue-i18n`,
`next-intl`, `laravel-lang`… : il faut un runtime qui résout `t('clé')` / `$t('clé')`).

```bash
bun add @nuxtjs/i18n
```

```ts
// nuxt.config.ts
modules: ["shadcn-nuxt", "@vite-pwa/nuxt", "@nuxtjs/i18n"],
i18n: {
  restructureDir: ".",          // les locales vivent à la racine du projet
  langDir: "locales",
  defaultLocale: "fr",
  strategy: "no_prefix",
  lazy: true,
  detectBrowserLanguage: false,
  locales: [
    { code: "fr", language: "fr-FR", file: "fr.json", name: "Français" },
    { code: "en", language: "en-US", file: "en.json", name: "English" },
  ],
},
```

## 2. Créer les fichiers de ressources

Le remplacement écrit dans les fichiers de ressources, il ne les crée pas. Il faut donc
au minimum **une clé par locale** :

```json
// locales/fr.json
{
  "common": {
    "title": "Accueil"
  }
}
```

```json
// locales/en.json
{
  "common": {
    "title": "Home"
  }
}
```

## 3. Ouvrir le projet

Tableau de bord → **Chemin du projet** → **Ouvrir**. Si le projet n'a pas encore de
configuration, le formulaire d'initialisation s'affiche : renseigner la locale source
(langue actuelle du code) et les locales cibles, puis **Initialiser**.

- Un projet français → source `fr`, cible `en`.
- L'initialisation crée `.localize/config.json` (versionné ou non, au choix).

Puis **Indexer** dans l'en-tête. Attendu : fichiers indexés > 0, « Textes en dur » > 0.

![Tableau de bord](images/01-tableau-de-bord.png)

## 4. Lire l'état des lieux

Explorateur :

- onglet **Chaînes** : le texte en dur, son type et sa confiance (le fichier et la ligne
  sont affichés) ;
- onglet **Usages** : les appels i18n existants (vide au départ) ;
- onglet **Ressources** : les clés déjà présentes, par locale.

![Chaînes détectées](images/02-explorateur-chaines.png)

![Ressources existantes](images/03-explorateur-ressources.png)

## 5. Traduire et valider

Traduction → **Providers IA** → **Tester** (`Connexion OK` attendu), puis saisir le texte
source, la clé visée et **Traduire une chaîne**.

La suggestion est contrôlée automatiquement : `Contrôles OK` signifie que les placeholders
(`{count}`, `%s`, `{{name}}`) sont préservés. `À corriger` liste les problèmes : ne pas
remplacer tant que ce n'est pas vert.

![Suggestion validée](images/06-suggestion.png)

## 6. Remplacer dans le code

Bloc **Remplacer le texte en dur** : fichier source (`app/pages/index.vue`), clé
(`common.cleaner`) → **Aperçu du remplacement**. Le diff montre **tous** les fichiers
touchés : le template et chaque fichier de ressources.

![Aperçu multi-fichiers](images/07-apercu-remplacement.png)

**Appliquer le remplacement** :

- les originaux sont copiés dans `.localize/backups/` ;
- le template reçoit `{{ $t('common.cleaner') }}` ;
- la valeur source et la traduction sont écrites dans les fichiers de ressources ;
- si le projet est un dépôt git, tout part sur une branche dédiée (voir
  [03 — Git et rollback](03-git-et-rollback.md)) ;
- le projet est réindexé automatiquement.

![Remplacement appliqué](images/08-remplacement-applique.png)

## 7. Vérifier

Explorateur → **Usages** : la clé apparaît avec le statut `Résolue`. Qualité → **Lancer la
QA** : `0 erreur`. Les `orphan-key` restants sont des clés sans appel i18n — utile pour
repérer ce qu'il reste à migrer.

![Usages détectés](images/10-usages.png)

![Contrôle qualité](images/09-qualite.png)

## 8. Répéter

Une chaîne = une clé = un remplacement. Pour aller plus vite :

- **Traduire le lot** traduit d'un coup les clés utilisées qui manquent dans la locale
  cible (plafonné par « Lot max » du provider) ;
- **Éditeur** permet de corriger une valeur existante avec aperçu / application /
  retour arrière sur le fichier de ressources seul.

Les cas non traités automatiquement (attribut HTML, texte dans `<script>`, fichier de
configuration) restent à faire à la main ; voir
[04 — Dépannage](04-depannage.md#texte-introuvable-comme-nœud-de-template).
