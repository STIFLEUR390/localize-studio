# Qualité, tests et critères d'acceptation

## 1. Corpus de test
Maintenir des dépôts fixtures minimalistes et réalistes :
- Vue + vue-i18n ;
- Nuxt ;
- React + i18next ;
- Laravel/PHP ;
- Rust ;
- Go ;
- Flutter/Dart + ARB.
Inclure chaînes simples, templates, pluriels, placeholders, clés dynamiques, namespaces, doublons et erreurs.

## 2. Tests indexation
- `.gitignore` respecté selon configuration.
- `.localizeignore` et inclusions forcées déterministes.
- Dépendances et dossiers build exclus par défaut.
- `explain-ignore` retourne une règle et une raison.
- Pas de sortie du projet via symlink par défaut.
- Fichier modifié réindexé ; fichier inchangé non reparsé.
- Couverture et erreurs rapportées.

## 3. Tests extraction
- Localisation exacte des lignes.
- Catégorisation des chaînes.
- Détection appels i18n.
- Résolution clé/namespace.
- Gestion des clés dynamiques comme ambiguës.
- Pas de chaînes générées considérées comme code utilisateur.

## 4. Tests QA
- Ressource invalide détectée.
- Clé manquante et orpheline détectées.
- Placeholder manquant détecté.
- ICU invalide détecté.
- Doublons candidats sans fusion automatique.
- Différences de clés selon politique de locale.
- Traduction identique mais autorisée non bloquée arbitrairement.

## 5. Tests écriture
- Diff exact.
- Refus si hash périmé.
- Écriture atomique autant que possible.
- Rollback en cas d'échec.
- Commentaires et formatage préservés sur les cas supportés.
- Aucun fichier exclu modifié par défaut.

## 6. Tests IA
- Provider indisponible n'empêche pas le scan/QA.
- Réponse malformée rejetée proprement.
- Contexte de projet transmis correctement.
- Glossaire respecté ou violation signalée.
- Aucun secret transmis.
- Pas d'envoi réseau sans activation.

## 7. Tests UX
- L'utilisateur peut comprendre pourquoi un fichier est exclu.
- Il peut forcer une inclusion.
- Il peut corriger le profil de domaine.
- Il peut comparer source et traduction.
- Il peut examiner un diff avant application.
- Il peut retrouver la provenance d'une issue.

## 8. Gate de sortie MVP
- Un projet réel Vue/TypeScript est indexé sans IA.
- Les fichiers considérés/exclus sont expliqués.
- Les chaînes et références principales sont extraites.
- Les ressources JSON sont éditables.
- Les validations structurelles fonctionnent hors ligne.
- Le CLI JSON est utilisable par un script.
- Desktop présente les mêmes données que le CLI.
- Les modifications sont prévisualisées et réversibles.
