# PRD — Localize Studio

## 1. Vision

Localize Studio est un environnement de travail local-first destiné aux développeurs et petites équipes qui doivent internationaliser et maintenir des applications existantes. Il relie le code source, les fichiers de ressources, le contexte fonctionnel du produit, les traductions et les contrôles qualité.

La promesse n'est pas « traduire du code avec l'IA ». La promesse est : **savoir ce qui doit être localisé, où les traductions doivent vivre, pourquoi une formulation est adaptée au produit, et vérifier que le dépôt reste cohérent après chaque changement.**

## 2. Problème

Les assistants de programmation généralistes peuvent repérer et remplacer des chaînes, mais leur travail ponctuel peut :
- ignorer des fichiers en raison d'exclusions, de limites de contexte ou d'une exploration incomplète ;
- créer une clé dans le mauvais fichier/namespace ;
- oublier d'ajouter une traduction dans une ou plusieurs langues ;
- dupliquer des clés ou des valeurs sans comprendre les conventions du dépôt ;
- casser des placeholders, pluriels, échappements ou structures ICU ;
- modifier le code sans maintenir une relation vérifiable entre usages et ressources ;
- choisir une traduction littérale qui ne correspond pas au domaine métier du projet.

Les outils de gestion de traduction classiques sont souvent centrés sur les ressources et les workflows de traduction. Localize Studio met l'accent sur la liaison **source code ↔ ressources ↔ contexte produit ↔ validation**.

## 3. Utilisateurs cibles

### Priorité 1 — Développeurs indépendants et freelances
Développeurs qui ajoutent une ou plusieurs langues à des applications existantes, souvent sans équipe de localisation dédiée.

### Priorité 2 — Petites équipes produit/tech
Équipes qui veulent prévenir les régressions de localisation et faire travailler les agents IA dans un cadre vérifiable.

### Priorité 3 — Agences et développeurs multi-projets
Besoin de conventions réutilisables, glossaires par client/projet, rapports et automatisation.

### Plus tard
Équipes de localisation spécialisées et organisations avec besoins avancés de gouvernance, collaboration, audit et conformité.

## 4. Objectifs produit

1. Construire un inventaire fiable des fichiers pertinents sans laisser l'agent décider seul du périmètre.
2. Indexer le code et les ressources avec des règles d'inclusion/exclusion explicites.
3. Extraire les chaînes candidates à localiser en conservant leur emplacement et leur contexte.
4. Relier les appels de traduction aux clés et fichiers de ressources.
5. Comprendre le domaine et les conventions du projet pour contextualiser les suggestions.
6. Prévenir les clés manquantes, orphelines, doublons suspects et incohérences entre langues.
7. Permettre des changements sûrs, visibles, validables et réversibles.
8. Exposer les mêmes capacités par Desktop et CLI.
9. Permettre aux agents IA d'utiliser le CLI via un Skill clair.
10. Laisser le choix du fournisseur IA à l'utilisateur, sans modèle embarqué obligatoire.

## 5. Non-objectifs initiaux

- Remplacer un IDE ou un assistant de programmation.
- Devenir immédiatement une plateforme SaaS collaborative.
- Héberger les traductions ou imposer un service cloud.
- Embarquer un modèle propriétaire ou télécharger automatiquement des poids.
- Faire de l'IA l'autorité de vérité pour l'analyse syntaxique, l'index ou la QA structurelle.
- Prendre en charge tous les langages et tous les formats dès le MVP.
- Fournir un service de traduction humaine ou une marketplace de traducteurs.
- Introduire MCP dans le premier jalon public ; le contrat CLI doit toutefois le rendre possible ultérieurement.

## 6. Proposition de valeur

- **Exhaustivité contrôlée :** inventaire des fichiers, règles d'ignore, inclusions forcées et rapport de couverture.
- **Compréhension du code :** AST, symboles, références et graphe ciblé sur les besoins de localisation.
- **Contexte métier :** domaine, utilisateurs, terminologie, ton et sens des chaînes.
- **Intégrité :** validation des clés, namespaces, placeholders, pluriels, doublons et ressources.
- **Local-first :** index et données de projet stockés localement ; IA facultative.
- **Agent-ready :** CLI déterministe, sorties JSON et Skill pour Claude Code, Codex et autres agents compatibles.

## 7. Principes de produit

- Le moteur Rust est la source de vérité.
- L'IA propose ; les règles déterministes vérifient.
- Aucun fichier n'est modifié silencieusement.
- Les opérations d'écriture sont transactionnelles autant que possible.
- Le contexte d'un projet ne doit pas contaminer celui d'un autre.
- Les résultats doivent être traçables jusqu'au fichier et à la plage de lignes.
- Les limites d'analyse doivent être visibles : « analysé », « non pris en charge », « ignoré », « erreur », « incertain ».

## 8. Indicateurs de réussite

### Qualité et couverture
- Pourcentage de fichiers pertinents inventoriés.
- Nombre de fichiers ignorés et motifs associés.
- Précision/rappel des extracteurs sur corpus de test.
- Taux de faux positifs de détection des chaînes.
- Pourcentage de références de traduction résolues vers une ressource.
- Nombre de défauts QA détectés avant commit.

### Productivité
- Temps d'indexation initiale et incrémentale.
- Temps nécessaire pour traiter un lot de chaînes.
- Pourcentage de propositions acceptées sans correction.
- Nombre de cycles agent → validation → correction.

### Adoption
- Projets actifs par utilisateur.
- Rétention des développeurs.
- Conversion Community → Pro après validation de la proposition de valeur.

## 9. Distribution et modèle économique

### Community
Une édition gratuite utile et fonctionnelle : projets locaux, indexation, règles d'exclusion, extraction de base, gestion des ressources, éditeur, validation structurelle, CLI de base et providers personnels.

### Pro
Monétiser surtout la productivité avancée : batchs et orchestration IA, règles QA personnalisées, analyses inter-projets, mémoire sémantique, rapports avancés, automatisations et fonctionnalités d'équipe futures.

Ne pas faire payer l'accès aux fichiers, à l'intégrité des ressources ou aux fonctions de base nécessaires pour éviter les régressions.

Les prix précédemment évoqués (9,99 €/mois, 79 €/an, lifetime à tester) sont des hypothèses commerciales, pas des décisions.

## 10. Positionnement

« The localization workspace for modern software teams. Understand your code. Manage your translations. Ship globally. »

Le discours doit insister sur la fiabilité, la traçabilité et le contrôle, pas sur une promesse de traduction IA magique.
