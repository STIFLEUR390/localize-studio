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

## 6. Matrice réelle (phase 6)

Légende : ✔ supporté et testé, ◐ partiel/avec limites, ✘ non supporté.

| Langage / framework | Appels i18n | Textes en dur | Ressources lues | Ressources écrites | Limites connues |
|---|---|---|---|---|---|
| JS / TS / TSX | ✔ `t`, `$t`, `i18n.t`, `i18n.global.t`, `translate` | ✔ littéraux statiques | JSON, YAML, PO, ARB | JSON, ARB | JSX textuel non extrait ; clés dynamiques signalées |
| React / Next | ✔ mêmes appels | ✔ littéraux statiques | JSON, YAML, PO, ARB | JSON, ARB | texte JSX non extrait |
| Vue / Nuxt | ✔ script + template + interpolations | ✔ texte et attributs traduisibles | JSON, YAML | JSON | `>` dans un attribut corrigé ; templates très dynamiques partiels |
| Svelte | ✔ script + markup `$t` | ✘ | JSON, YAML | JSON | texte de template non extrait |
| Astro | ✔ frontmatter + markup `$t` | ✘ | JSON, YAML | JSON | texte de template non extrait |
| PHP / Laravel / Blade | ✔ `__`, `trans`, `@lang`, `Lang::get`, `gettext`, `_e` | ✘ | PHP `lang/**` (préfixe fichier), JSON | JSON | pas de réécriture des tableaux PHP |
| Rust | ✔ `t!`, `tr!`, `i18n!`, `translate!`, `gettext` | ✘ | JSON, YAML | JSON | raw strings ignorées ; macros personnalisées non reconnues |
| Go | ✔ `i18n.T`, `T`, `MessageID`, `gettext.Get` | ✘ | JSON, YAML | JSON | appels via wrappers non reconnus |
| Dart / Flutter | ✔ `AppLocalizations.of(context).x`, `S.of`, `context.l10n`, `tr`, `.tr()` | ✘ | ARB (JSON) | ARB (JSON) | getters générés uniquement ; pas de parser Dart complet |

### Ressources

| Format | Lecture | Écriture | QA |
|---|---|---|---|
| JSON | ✔ | ✔ (writer + CLI) | clés, placeholders, ICU |
| ARB | ✔ (métadonnées `@` ignorées) | ✔ via JSON | idem JSON |
| YAML | ✔ (mapping aplati) | ✘ (export JSON seulement) | idem JSON |
| PO / POT | ✔ (msgid/msgstr, multi-lignes, échappements) | ✘ | idem JSON ; POT traité comme locale source |
| PHP Laravel | ✔ (tableaux imbriqués, préfixe fichier) | ✘ | idem JSON |
| ICU | ◐ placeholders + accolades équilibrées | — | pas de parseur ICU complet (pluriels/select non validés sémantiquement) |

### Limites transverses

- Les clés construites dynamiquement (`t(\`user.${id}\`)`) sont classées `dynamic_key`, jamais résolues.
- Les textes en dur ne sont extraits que pour JS/TS/TSX et Vue ; les autres langages se concentrent sur les appels i18n.
- Aucun code analysé n'est exécuté ; les parseurs sont des bibliothèques in-process.
- Les formats en lecture seule restent couverts par l'index, la couverture et la QA ; leur écriture attend un adapter dédié.
