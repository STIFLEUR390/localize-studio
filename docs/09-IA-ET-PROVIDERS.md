# IA et providers — stratégie sans modèle embarqué

## 1. Décision
Aucun modèle de décision ou de traduction n'est inclus dans l'application. Les fonctions IA utilisent des APIs/providers configurables par l'utilisateur. Un endpoint peut être local (LM Studio, LocalAI ou autre serveur compatible) ou distant.

## 2. Capacités IA
- synthèse du domaine et du produit ;
- classification de chaînes ambiguës ;
- proposition de traduction ;
- adaptation du ton ;
- suggestion de namespace et de clé ;
- rapprochement sémantique de chaînes ;
- explication d'anomalies ;
- proposition de corrections.

Les contrôles déterministes restent dans le moteur Rust.

## 3. Provider abstraction
Contrat logique :
- `list_models` si supporté ;
- `test_connection` ;
- `complete_structured` ;
- `translate_batch` ;
- `estimate_usage` si disponible ;
- `capabilities` ;
- `rate_limits` ;
- `privacy_metadata`.

Ne pas supposer que tous les providers offrent JSON schema, batch, streaming ou embeddings. Déclarer les capacités et fournir des fallbacks.

## 4. Providers ciblés
- OpenAI-compatible API générique.
- LM Studio local.
- LocalAI.
- Ollama via endpoint compatible selon configuration/version.
- OpenAI et fournisseurs cloud additionnels via adaptateurs.
- OpenRouter ou agrégateurs si l'utilisateur les configure.

La compatibilité doit être testée, pas déduite uniquement du nom du fournisseur.

## 5. Context builder
Assembler un contexte minimal et pertinent :
- phrase source ;
- contexte de composant/fonction ;
- feature/module détecté ;
- description produit confirmée ;
- locale cible ;
- glossaire ;
- règles de style ;
- placeholders ;
- exemples de traductions approuvées.

Préférer quelques extraits ciblés plutôt qu'un envoi du dépôt entier.

## 6. Contrats de sortie
Demander des sorties structurées et valider le JSON côté Rust.
Exemple conceptuel :

```json
{
  "translation": "Mot ou expression proposée",
  "alternatives": [],
  "notes": "Sens retenu selon le contexte de paiement",
  "glossary_violations": [],
  "confidence": 0.91
}
```

Le score de confiance d'un modèle n'est pas une probabilité calibrée. L'interface doit le présenter comme un indicateur de suggestion.

## 7. Décisions assistées
Une suggestion de ressource peut renvoyer :
- fichier cible ;
- namespace ;
- clé ;
- justification ;
- alternatives ;
- preuves ;
- niveau de confiance.
Les règles explicites et décisions confirmées priment toujours.

## 8. Confidentialité et coût
- Provider désactivé par défaut.
- Consentement/configuration explicite avant tout appel réseau.
- Afficher les données qui seront envoyées.
- Masquer les secrets.
- Limites de taille, débit et coût configurables.
- Cache des réponses si autorisé.
- Aucun appel IA requis pour ouvrir le projet, indexer, éditer ou valider structurellement.
