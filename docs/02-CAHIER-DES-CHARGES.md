# Cahier des charges — Localize Studio

## 1. Périmètre fonctionnel

### 1.1 Gestion de projets
- Ouvrir, créer, fermer et retrouver des projets locaux.
- Détecter les technologies, frameworks, gestionnaires de paquets et conventions i18n.
- Enregistrer la langue source, langues cibles et configuration i18n.
- Définir des chemins de ressources, namespaces et règles de nommage.
- Afficher les informations détectées et permettre de les corriger.

### 1.2 Inventaire et indexation
- Parcourir récursivement le périmètre autorisé.
- Lire `.gitignore` et un fichier propre `.localizeignore`.
- Gérer les exclusions par défaut, personnalisées et les inclusions forcées.
- Exclure les dépendances, artefacts, binaires, caches et secrets selon des règles explicites.
- Indexer les métadonnées, hash de contenu, AST/symboles utiles, chaînes candidates, appels i18n, clés et liens.
- Supporter indexation complète, incrémentale, réindexation ciblée et surveillance optionnelle.
- Expliquer les fichiers non analysés, erreurs de parsing et exclusions.

### 1.3 Compréhension du projet
- Lire les fichiers de contexte explicitement autorisés : README, documentation produit, manifestes, descriptions et conventions.
- Déduire un profil de domaine provisoire : secteur, utilisateurs, fonctionnalités, terminologie, ton, ambiguïtés.
- Présenter les éléments utilisés et leur provenance.
- Permettre à l'utilisateur de confirmer, corriger ou désactiver le profil.
- Construire un glossaire de projet, avec termes, définitions, traduction préférée, interdictions et notes.
- Ne jamais considérer une inférence IA comme vérité sans confirmation.

### 1.4 Extraction
- Détecter les chaînes visibles candidates dans les fichiers pris en charge.
- Détecter les appels et références i18n existants.
- Distinguer texte UI, logs, commentaires, tests, exemples, données et chaînes techniques.
- Conserver fichier, ligne/colonne, composant/fonction, contexte voisin et expression d'origine.
- Éviter de réécrire automatiquement les expressions dynamiques.
- Autoriser exclusion/validation manuelle des candidats.

### 1.5 Ressources
- Importer, lire, éditer et exporter les formats supportés.
- Maintenir clés, namespaces, langues, variantes, commentaires et métadonnées.
- Résoudre les références du code vers les ressources.
- Détecter clés absentes, orphelines, répétitions et collisions.
- Préserver l'ordre, l'indentation et le style des fichiers autant que possible.
- Détecter les modifications externes et éviter d'écraser les changements de l'utilisateur.

### 1.6 Traduction et IA
- Traduction manuelle, suggestion IA et traitement par lots selon l'édition.
- Utiliser contexte projet, écran/composant, description de fonctionnalité, glossaire et mémoire.
- Supporter plusieurs providers configurables via API.
- Supporter les endpoints locaux compatibles OpenAI, notamment LM Studio et LocalAI ; autres providers selon adaptateurs.
- Configurer modèle, endpoint, clé, limites, timeout, paramètres et règles de confidentialité.
- Permettre test de connexion et diagnostic.
- Ne jamais envoyer de fichiers entiers si seuls des extraits contextualisés sont nécessaires.
- Pas de modèle embarqué obligatoire.

### 1.7 QA et validation
- Valider syntaxe des ressources.
- Comparer les ensembles de clés entre langues selon la politique choisie.
- Valider placeholders, variables, ICU, pluriels et balises.
- Détecter clés orphelines, usages non résolus et doublons candidats.
- Vérifier la destination des nouvelles clés selon conventions/namespace.
- Signaler les chaînes non localisées restantes.
- Distinguer erreurs certaines, avertissements et suggestions.

### 1.8 Écriture et intégration Git
- Proposer un plan de changements.
- Afficher diff avant application.
- Appliquer uniquement les changements sélectionnés.
- Créer sauvegarde ou mécanisme de rollback.
- Vérifier les hashes avant écriture pour éviter les modifications concurrentes.
- Ne jamais modifier les dépendances par défaut.
- Respecter les conventions de code et de ressources du projet.
- Intégration Git initiale : statut, diff, branche et rapport ; commit automatisé non requis au MVP.

### 1.9 Desktop
- Tableau de bord projet.
- Navigateur de fichiers/index.
- Explorateur des chaînes et ressources.
- Éditeur de traduction.
- Centre QA.
- Gestion de glossaire et contexte.
- Paramètres IA et règles de projet.
- Prévisualisation des modifications.

### 1.10 CLI et Skill
- CLI utilisable sans interface graphique.
- Sorties humaines et JSON stables.
- Codes de sortie documentés.
- Commandes non interactives pour agents.
- Mode dry-run.
- Skill décrivant workflow, commandes, limites et validation obligatoire.
- MCP ultérieur, réutilisant le même moteur et les mêmes cas d'usage.

## 2. Exigences non fonctionnelles

- Local-first, données de projet conservées localement.
- Fonctionnement sans connexion pour indexation, extraction, édition et QA déterministe.
- Faible consommation mémoire et indexation incrémentale.
- Aucun envoi réseau sans action explicite/configuration utilisateur.
- Journalisation locale sans secrets.
- Résilience aux fichiers malformés et gros dépôts.
- Portabilité Windows, Linux et macOS à confirmer selon framework desktop.
- Accessibilité clavier, navigation claire et interface FR/EN.
- Sauvegarde et récupération des données locales.

## 3. Livrables attendus

- Workspace Rust et moteur de domaine.
- Bibliothèque/index local.
- CLI.
- Application Desktop.
- Formats de configuration documentés.
- Skill agent.
- Corpus de fixtures multi-langages.
- Tests unitaires, intégration et end-to-end.
- Documentation utilisateur et développeur.
- Politique de versionnement/migration de base de données.

## 4. Hors périmètre MVP
- Collaboration temps réel.
- Synchronisation cloud obligatoire.
- Plateforme de traduction humaine.
- Facturation intégrée.
- MCP public.
- Plugin system généraliste.
- Modèle IA intégré.
