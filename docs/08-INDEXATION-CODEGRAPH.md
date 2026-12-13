# Indexation, graphe de code et CodeGraph

## 1. Pourquoi un graphe ?

Un index de fichiers seul répond à « quels fichiers existent ? ». Localize Studio doit aussi répondre à :
- où une chaîne est-elle utilisée ?
- quelle clé est référencée par quel composant ?
- quel module/fonctionnalité contient cet usage ?
- quel fichier de ressources est associé à ce module ?
- quels appels i18n sont non résolus ?
- quelles modifications peuvent rendre une clé orpheline ?
- quel contexte produit explique le sens de la chaîne ?

Un graphe ciblé permet de relier fichiers, symboles, composants, chaînes, clés, ressources, locales, fonctionnalités et termes du glossaire.

## 2. CodeGraph comme référence

Deux dépôts ont été proposés :

### `Jakedismo/codegraph-rust`
Projet Rust orienté code graph/RAG, AST + analyse complémentaire, stockage SurrealDB, outils agent/MCP. La documentation décrit l'indexation récursive, la sélection de langages, les exclusions/inclusions, le respect de `.gitignore` et des filtres de secrets. C'est une référence pertinente pour étudier l'architecture Rust, les stratégies d'indexation et les graphes de code.

### `colbymchenry/codegraph`
Projet de graphe de connaissance de code local et synchronisé, avec large couverture de langages et intégration agents. Sa documentation annonce notamment la prise en charge de Vue, PHP, Dart, Go, Rust, JS/TS et d'autres langages. C'est une référence utile pour l'expérience d'indexation, les langages et les workflows agent.

**Décision :** ne pas dépendre directement d'un de ces outils avant audit. Les licences visibles sont permissives (MIT annoncée pour les dépôts cités), mais cela ne suffit pas : auditer les dépendances transitives, notices, architecture, compatibilité de versions, persistance, performances, maturité et coût de fork/maintenance.

## 3. Réutiliser ou s'inspirer ?

Trois stratégies :

### A. Réutiliser une bibliothèque/composant
À choisir seulement si le code est modulaire, réutilisable comme bibliothèque, sans serveur/base externe obligatoire, et si les abstractions peuvent être intégrées sans importer un agent IA complet.

### B. Fork ciblé
À considérer si l'outil fournit déjà un moteur d'indexation robuste et si un fork limité peut être maintenu. Risque : divergence et dette de synchronisation amont.

### C. S'inspirer et implémenter un index de localisation
Option probablement la plus sûre pour le domaine métier. Réutiliser les concepts et parseurs appropriés, mais concevoir un graphe adapté aux relations de localisation.

Prototype comparatif obligatoire avant choix.

## 4. Modèle de graphe proposé

Nœuds :
- `Project`
- `File`
- `Module`
- `Feature`
- `Symbol`
- `UIComponent`
- `StringCandidate`
- `TranslationCall`
- `TranslationKey`
- `ResourceFile`
- `Locale`
- `GlossaryTerm`
- `ProjectContextEvidence`

Relations :
- `CONTAINS`
- `DECLARES`
- `CALLS`
- `RENDERS`
- `REFERENCES_KEY`
- `DEFINED_IN`
- `BELONGS_TO_FEATURE`
- `USES_TERM`
- `DOCUMENTED_BY`
- `HAS_TRANSLATION`
- `SIMILAR_TO` (suggestion seulement)

Le graphe doit être reconstruit par fichier et conserver les références de source/ligne.

## 5. Analyse de domaine du projet

L'analyse doit combiner :
- README et documentation explicitement sélectionnés ;
- nom et description des modules ;
- routes, contrôleurs, composants et modèles ;
- terminologie récurrente ;
- fichiers de configuration et manifestes ;
- glossaire utilisateur ;
- descriptions fonctionnelles ajoutées manuellement.

Le résultat est un profil structuré, avec preuves et niveau de confiance. Une API IA peut synthétiser les éléments, mais l'application doit montrer les sources qui ont influencé le profil.

### Exemple : une phrase, plusieurs sens
`Order` peut être :
- commande commerciale ;
- ordre de traitement ;
- ordre hiérarchique ;
- commande informatique.

Le contexte `Checkout`, `Cart`, `Payment` oriente vers le sens commercial. Dans un module `Queue`, `Execution` ou `Scheduler`, le sens peut être technique.

Ne pas traduire un mot isolé hors de son contexte.

## 6. Recherche et résolution
- Recherche exacte et normalisée d'abord.
- AST et résolution symbolique ensuite.
- Relations inter-fichiers et appels i18n.
- Recherche sémantique/embeddings uniquement si un cas d'usage le justifie.
- Les résultats incertains doivent rester `ambiguous`, jamais être artificiellement résolus.

## 7. Stockage du graphe
MVP : SQLite, tables `nodes`/`edges` spécialisées ou relationnelles normalisées + FTS5.
Ne pas introduire SurrealDB ou RocksDB uniquement parce qu'un outil de référence les utilise.
Mesurer les requêtes : parcours usages→clé→ressource, module→chaînes, impact d'une suppression, recherche de doublons.

## 8. Critères d'audit CodeGraph
- Couverture des langages réellement prioritaires.
- Exactitude des plages de lignes.
- Qualité des relations d'appel et import.
- Indexation incrémentale et invalidation.
- Respect exclusions et secrets.
- Dépendances natives et taille binaire.
- Fonctionnement offline.
- Licence et notices.
- API embarquable versus service séparé.
- Possibilité de désactiver embeddings/LLM/MCP.
