# Propositions UX/UI — Localize Studio

## 1. Direction visuelle

Positionnement : outil développeur professionnel, dense mais lisible, sobre, précis et rassurant. Éviter le look « chatbot IA » ou un dashboard SaaS marketing.

- Interface desktop avec navigation latérale stable.
- Hiérarchie claire entre projet, analyse, ressources, traductions et QA.
- Couleurs neutres ; couleurs sémantiques réservées aux statuts.
- Typographie UI sans-serif ; police monospace pour clés, chemins, code et diff.
- Densité réglable si possible.
- Thème clair/sombre.
- Interface française et anglaise dès MVP.
- Accessibilité clavier et focus visibles.

## 2. Navigation principale

```text
┌───────────────────────────────────────────────────────────┐
│ Localize Studio   [Project: ShopApp ▼]    Index: Up to date│
├───────────────┬───────────────────────────────────────────┤
│ Overview      │                                           │
│ Project Index │                 Workspace                 │
│ Strings       │                                           │
│ Resources     │                                           │
│ Translations  │                                           │
│ Quality       │                                           │
│ Glossary      │                                           │
│ AI Providers  │                                           │
│ Settings      │                                           │
└───────────────┴───────────────────────────────────────────┘
```

Navigation recommandée :
- Overview
- Project Index
- Strings
- Resources
- Translations
- Quality
- Glossary & Context
- AI Providers
- Project Settings

## 3. Écrans MVP

### Overview
- état de l'index ;
- fichiers analysés / ignorés / en erreur ;
- chaînes candidates ;
- références non résolues ;
- clés manquantes ;
- problèmes QA ;
- dernière activité ;
- actions « Re-index » et « Run validation ».

### Project Index
Table avec colonnes : chemin, type, taille, statut, dernière analyse, motif d'exclusion.
Filtres : inclus, exclus, erreurs, non pris en charge, modifiés.
Panneau latéral pour modifier les règles et forcer l'inclusion.
L'utilisateur doit comprendre exactement pourquoi un fichier n'est pas analysé.

### Strings
Table virtualisée :
- texte source ;
- catégorie ;
- fichier/ligne ;
- fonctionnalité/module ;
- statut i18n ;
- clé/resource suggérée ;
- confiance.
Détail : extrait source, usages voisins, contexte, suggestions et historique.

### Resources
Arborescence par locale/namespace.
Éditeur structuré avec recherche de clés, validation syntaxique et indication des usages.
Alerte claire en cas de ressource modifiée extérieurement.

### Translation Editor
Vue en colonnes : source, langue cible, statut, contexte, glossaire.
Support des placeholders et du formatage de message.
Ne pas masquer les variables techniques.
Possibilité d'afficher plusieurs langues côte à côte.

### Quality Center
Liste d'issues filtrable par gravité, règle, langue, fichier et statut.
Chaque issue montre preuve, explication et action proposée.
Séparer erreurs certaines, avertissements et suggestions.

### Glossary & Project Context
Profil produit lisible et modifiable :
- résumé du produit ;
- domaine et sous-domaines ;
- publics/utilisateurs ;
- ton ;
- termes métier ;
- ambiguïtés fréquentes ;
- sources qui justifient les hypothèses.
Les hypothèses non confirmées sont clairement identifiées.

### AI Providers
Liste de providers, endpoint, modèle, statut de connexion, capacités, limites et confidentialité.
Les secrets sont masqués.
Aucun provider n'est activé implicitement.

## 4. Workflow d'onboarding

1. Choisir le dossier projet.
2. Détection de la stack et des conventions i18n.
3. Afficher les règles d'exclusion initiales.
4. Permettre de modifier inclusions/exclusions.
5. Lancer l'indexation.
6. Afficher couverture et limites.
7. Confirmer langue source et langues cibles.
8. Générer un profil de contexte facultatif, basé sur les documents sélectionnés.
9. Examiner les premières chaînes et ressources.

Ne pas bloquer l'usage si l'utilisateur refuse l'analyse IA du contexte.

## 5. Patterns d'interaction

- Toute opération longue affiche progression, étapes et possibilité d'annulation sûre.
- Toute suggestion IA porte une étiquette « suggestion » et une provenance.
- Les actions destructrices demandent confirmation.
- Diff avant application.
- Undo/rollback accessible.
- Les erreurs doivent proposer une action de diagnostic, pas seulement un message technique.
- Les raccourcis clavier sont documentés.

## 6. États visuels

- `Indexed`: vert discret.
- `Needs review`: ambre.
- `Error`: rouge.
- `Ignored`: gris, avec raison.
- `Unsupported`: gris/bleu, avec type détecté.
- `AI suggestion`: accent distinct mais jamais confondu avec validation.

## 7. Responsive et ergonomie
Application desktop d'abord. Prévoir des fenêtres redimensionnables, tableaux adaptatifs, panneau de détail et navigation clavier. Ne pas concevoir comme un site mobile transposé.
