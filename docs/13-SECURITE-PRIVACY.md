# Sécurité et confidentialité

## 1. Modèle local-first
Les projets, index, glossaires et historiques restent sur la machine par défaut. Aucune synchronisation cloud implicite.

## 2. Données exclues
- secrets, tokens, clés privées, certificats ;
- fichiers binaires ;
- dépendances vendored selon politique ;
- artefacts générés ;
- fichiers explicitement exclus.

La liste de protection doit être visible, configurable et testée.

## 3. Appels IA
- Provider configuré explicitement.
- Afficher fournisseur, endpoint et modèle.
- Afficher ou documenter les catégories de données envoyées.
- Réduire les extraits au strict nécessaire.
- Secrets stockés dans le coffre du système si disponible ; sinon stockage chiffré ou mécanisme documenté.
- Ne jamais écrire les clés API dans les logs.
- Timeout, limites et annulation.

## 4. Fichiers et écriture
- Ne pas suivre les symlinks par défaut.
- Confiner les chemins au répertoire projet sauf autorisation.
- Vérifier les chemins canoniques.
- Vérifier hash avant écriture.
- Ne pas exécuter le code du projet.
- Ne pas lancer de scripts de build/test sans action explicite.
- Prévenir les traversées de chemin et les archives malicieuses.

## 5. Journaux
Journaliser les opérations, erreurs, versions et changements ; ne pas journaliser les contenus sensibles ni secrets.
