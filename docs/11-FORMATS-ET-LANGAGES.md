# Formats et langages — stratégie de support

## 1. Principe
Afficher une matrice honnête par fonctionnalité. « Langage supporté » ne veut pas dire que chaque framework, syntaxe dynamique ou mode d'extraction est parfaitement couvert.

## 2. Priorité de démarrage

### Tier 1 — MVP
- JavaScript / TypeScript.
- Vue SFC et conventions Vue i18n.
- JSON ressources.

### Tier 2 — extension proche
- React/JSX/TSX.
- PHP et Laravel.
- YAML.
- ICU MessageFormat et pluriels selon bibliothèque/format.

### Tier 3
- Rust.
- Go.
- Flutter/Dart et ARB.
- PO/POT.
- Svelte/Astro et autres frameworks selon demande.

## 3. Familles d'extracteurs
- AST du langage pour les chaînes et appels.
- Parseur de template pour les attributs et textes de vue.
- Adaptateur framework pour APIs i18n connues.
- Parseur de ressources avec préservation du format.
- Heuristiques de secours étiquetées comme telles.

## 4. Couverture à documenter
Pour chaque combinaison langage/framework :
- chaînes littérales UI ;
- attributs accessibles ;
- JSX/template ;
- appels i18n ;
- clés statiques ;
- clés dynamiques ;
- pluriels ;
- ICU ;
- commentaires de contexte ;
- transformations et limitations.

## 5. Politique
- Pas de remplacement aveugle de chaînes.
- Pas de réécriture d'expressions dynamiques sans preuve.
- Les extracteurs inconnus doivent produire une limite explicite.
- Les versions de parseurs et règles font partie des métadonnées d'index.
