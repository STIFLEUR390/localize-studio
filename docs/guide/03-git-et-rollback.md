# 03 — Git et rollback

Un remplacement i18n touche plusieurs fichiers à la fois. Pour ne pas mélanger avec le
travail en cours, l'application isole chaque remplacement quand le projet est un dépôt git.

## Ce qui se passe lors d'**Appliquer le remplacement**

1. `.git` est présent à la racine du projet → une branche est créée et activée :
   `localize/i18n-<horodatage>`.
2. Le remplacement est écrit (template + fichiers de ressources), avec sauvegardes dans
   `.localize/backups/`.
3. Seuls **les fichiers du remplacement** sont ajoutés et commités :

```
i18n: remplacer « Nettoyeur de numéros » par $t('common.cleaner')
```

4. Le message affiché dans l'interface donne la branche et le hash court :
   `Remplacement appliqué (3 fichiers sauvegardés). Commité sur la branche localize/i18n-1797180757 (ec5e8ec).`

![Remplacement appliqué](images/08-remplacement-applique.png)

Vérification en ligne de commande :

```bash
git branch --show-current          # localize/i18n-1797180757
git log --oneline -2
# ec5e8ec i18n: remplacer « Nettoyeur de numéros » par $t('common.cleaner')
# 9448f14 init
git show --stat HEAD | tail -5
# app/pages/index.vue | 2 +-
# locales/en.json     | 3 ++-
# locales/fr.json     | 3 ++-
```

## Ce qui n'est jamais commité

- `.localize/` (base d'index, sauvegardes) : il reste non suivi. À ajouter au
  `.gitignore` si l'équipe ne veut pas le versionner.
- Les autres modifications en cours : elles restent dans la copie de travail, intactes.

Si `.localize/` est déjà versionné dans le dépôt, le commit n'inclut pas ses fichiers
modifiés : le `git add`/`git commit` est limité aux chemins du remplacement.

## Fusionner ou revenir en arrière

**Garder le remplacement :**

```bash
git switch main
git merge localize/i18n-1797180757
```

**Abandonner le remplacement :**

```bash
git switch main                       # les fichiers de la branche restent sur la branche
git branch -D localize/i18n-1797180757
```

**Restaurer un seul fichier** depuis la sauvegarde locale de l'application :

```bash
ls .localize/backups/                 # <horodatage>-<n>-<fichier>
cp .localize/backups/1797180757-0-app_pages_index.vue app/pages/index.vue
```

Ou, par l'API de l'application (CLI), pour un fichier de ressources :

```bash
localize --root . rollback .localize/backups/<fichier> locales/fr.json
```

## Projet sans git

Sans `.git`, le remplacement écrit simplement les fichiers et s'appuie sur
`.localize/backups/` pour revenir en arrière. Aucune branche n'est créée et le message
n'affiche pas de commit.

## Dépôt non détecté

La branche n'est créée que si `.git` est **à la racine du projet ouvert**. Si le projet est
un sous-dossier d'un monorepo versionné plus haut, ouvrir la racine du dépôt (ou déplacer
le projet) pour bénéficier de l'isolation.

## Échec en cours d'écriture

Si un fichier a changé entre l'aperçu et l'application (`le fichier X a changé depuis la
lecture`), rien n'est écrit : la branche de travail est supprimée et la branche d'origine
est restaurée. Relancer l'aperçu, puis appliquer.
