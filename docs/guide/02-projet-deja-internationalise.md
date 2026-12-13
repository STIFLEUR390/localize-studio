# 02 — Projet déjà internationalisé

Cas : le projet utilise déjà `$t()` / `t()` et possède des fichiers de ressources. Le
travail consiste à voir ce qui est propre, ce qui manque, puis à finir la migration des
textes restés en dur.

Aucune étape d'installation : le runtime et les fichiers existent.

## 1. Ouvrir, configurer, indexer

1. Tableau de bord → **Ouvrir** avec le chemin du projet.
2. Paramètres → **Locale source** / **Locales cibles** doivent refléter la réalité du
   projet (c'est la langue du code, pas celle de l'interface).
3. **Indexer**.

![Configuration du projet](images/04-parametres-config.png)

## 2. Lire l'existant

Explorateur :

| Onglet | Ce qu'on y cherche |
|---|---|
| **Usages** | les appels `t('clé')` / `$t('clé')`, avec fichier et statut `Résolue` / `Manquante` |
| **Ressources** | les clés réellement définies par locale |
| **Chaînes** | les textes en dur restants, candidats au remplacement |

Un usage **Manquant** est une clé appelée dans le code mais absente des ressources : c'est
le premier écart à corriger.

![Usages résolus](images/10-usages.png)

![Ressources par locale](images/03-explorateur-ressources.png)

## 3. Combler les clés manquantes

Deux chemins, selon le point de départ :

- La clé existe déjà dans la locale source, mais pas dans la cible : paramétrer le provider
  puis **Traduire le lot** sur Traduction, et écrire les valeurs avec l'**Éditeur**
  (aperçu → appliquer → sauvegarde automatique).
- La clé n'existe nulle part : la créer dans **Éditeur** (fichier de ressources + clé +
  valeur), dans la locale source d'abord.

L'Éditeur ne touche qu'au fichier de ressources choisi, avec hash de précondition,
sauvegarde et **Retour arrière** immédiat.

## 4. Finir les textes en dur

Pour chaque candidat de l'onglet **Chaînes** :

1. Traduction → texte source + clé + **Traduire une chaîne** → `Contrôles OK` ;
2. **Remplacer le texte en dur** avec le fichier et la même clé ;
3. vérifier le diff (le fichier de ressources est souvent déjà à jour : seule la ligne du
   template change) ;
4. **Appliquer le remplacement**.

![Aperçu du remplacement](images/07-apercu-remplacement.png)

Comme la clé existe déjà dans les deux locales, le diff ne contient que le template :
c'est normal, l'application n'écrit pas une valeur identique.

## 5. Contrôler

Qualité → **Lancer la QA** :

| Règle | Signification | Action |
|---|---|---|
| `missing-key` (erreur) | clé utilisée dans le code mais définie nulle part | créer la clé (Éditeur) puis traduire |
| `missing-locale` (erreur) | clé définie dans la source, absente d'une locale cible | **Traduire le lot** puis écrire la valeur |
| `orphan-key` (avertissement) | clé définie mais jamais utilisée | migrer le texte, ou supprimer la clé |
| `placeholder-missing` / `placeholder-extra` | placeholder perdu ou ajouté dans la traduction | corriger la valeur |

![Contrôle qualité](images/09-qualite.png)

## 6. Cas particuliers

- **Clé utilisée dans `nuxt.config.ts`, PWA, manifeste** : restera `orphan-key`. Ces
  fichiers ne sont pas des templates : garder la clé pour la documentation, ou
  l'ignorer.
- **Interpolation** : `t('hello', { name })` est détecté comme usage ; le remplacement
  n'écrit que des nœuds texte, donc les textes avec variables se font à la main.
- **Plusieurs fichiers de ressources par locale** : le remplacement écrit dans le fichier
  qui contient le plus de clés pour cette locale, et le montre dans l'aperçu.
