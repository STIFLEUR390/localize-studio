# Règles métier et invariants

## 1. Autorité et confiance
- Les règles déterministes et parseurs font foi pour les faits structurels.
- Les suggestions IA ne sont jamais des preuves.
- Toute inférence de domaine doit être accompagnée de ses sources.
- L'utilisateur peut corriger ou verrouiller une décision.

## 2. Périmètre de scan
Ordre de résolution recommandé :
1. exclusions de sécurité intégrées ;
2. configuration du projet ;
3. `.gitignore` si activé ;
4. `.localizeignore` ;
5. inclusions forcées explicites, sauf exclusions de sécurité non contournables.
Les règles doivent avoir une priorité documentée et une commande `explain-ignore <path>`.

Ne pas suivre les liens symboliques par défaut. Éviter les boucles et sorties du répertoire racine.

## 3. Secrets et données sensibles
Ne jamais indexer le contenu des fichiers secrets connus (`.env`, clés privées, certificats, credentials, tokens) comme contexte IA. Les noms de fichiers et exclusions doivent être configurables, avec une liste de protection par défaut.

## 4. Extraction
- Une chaîne détectée est un candidat, pas automatiquement une traduction.
- Les chaînes de logs, tests, commentaires et fixtures sont classées séparément.
- Les chaînes dynamiques sont signalées comme non résolues.
- Conserver le texte original et l'emplacement exact.
- Les extracteurs doivent fournir une version et un niveau de couverture.

## 5. Clés et namespaces
- Respecter les conventions détectées et confirmées.
- Les règles explicites du projet priment sur les suggestions.
- Une nouvelle clé ne doit pas être créée si une clé existante est équivalente sans examen.
- La similarité sémantique ne justifie jamais une fusion automatique.
- Les clés communes et spécifiques à une feature doivent rester distinctes si leur sens diffère.

## 6. Traduction contextuelle
Le sens dépend du domaine, de l'écran, du rôle utilisateur et de l'action.
Exemple : `Charge` peut être « frais », « charge », « charger » ou « responsabilité » selon contexte.
Le système doit transmettre à l'API :
- texte source ;
- langue cible ;
- description de produit confirmée ;
- feature/module ;
- contexte d'usage ;
- glossaire ;
- contraintes de ton ;
- placeholders et format ;
- exemples pertinents si autorisés.

Ne pas transmettre de contexte non pertinent ou confidentiel.

## 7. Validation des messages
- Placeholders préservés exactement selon le format.
- ICU/pluriels parsés, pas vérifiés par simple comparaison de chaînes.
- Balises et échappements préservés.
- Cohérence des clés contrôlée selon la politique du projet.
- Traductions vides signalées.
- Chaînes identiques entre langues peuvent être valides pour noms propres, marques ou termes techniques.

## 8. Écriture
- Aucun changement sans plan.
- Dry-run disponible.
- Vérifier hash attendu avant écriture.
- Diff affiché.
- Appliquer seulement les modifications approuvées.
- Sauvegarde/rollback.
- Ne pas réécrire un fichier entier si un patch local suffit.
- Préserver formatage et commentaires autant que possible.

## 9. Détection de doublons
Classer séparément doublon exact, répétition de valeur, similarité normalisée et similarité sémantique. Ne jamais fusionner automatiquement des clés sur la base d'une valeur identique ou d'un score de similarité.

## 10. Projet et mémoire
Index, contexte, historique et configuration sont isolés par projet.
Les données partagées entre projets (glossaire, mémoire) nécessitent une action explicite et une portée clairement affichée.
