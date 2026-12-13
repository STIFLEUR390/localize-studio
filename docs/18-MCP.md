# MCP Localize Studio

Serveur MCP local (stdio) au-dessus des mêmes cas d'usage que le CLI et le Desktop. Aucune logique métier dupliquée : le serveur expose `localize-application`.

## 1. Compilation et lancement

```bash
cargo build -p localize-mcp
./target/debug/localize-mcp
```

Le binaire parle JSON-RPC 2.0 sur stdin/stdout (`initialize`, `tools/list`, `tools/call`, `ping`). Aucun port réseau n'est ouvert.

## 2. Configuration d'un client MCP

Exemple OpenCode (`opencode.json`) :

```json
{
  "mcp": {
    "localize": {
      "type": "local",
      "command": ["/chemin/absolu/vers/localize-studio/target/debug/localize-mcp"],
      "enabled": true
    }
  }
}
```

Même principe pour Claude Code, Codex ou tout client MCP stdio : commande = binaire, arguments = aucun.

## 3. Outils

### Lecture / validation (sans écriture)

| Outil | Entrées | Sortie |
|---|---|---|
| `project_status` | `root` | fichiers indexés, graphe, dernière indexation |
| `index_project` | `root`, `full?` | rapport d'index (aucune ressource modifiée) |
| `scan_project` | `root` | couverture, candidats, usages, ressources |
| `find_untranslated_strings` | `root`, `locale?` | clés sans ressource dans la locale cible |
| `get_translation_context` | `root`, `key`, `locale` | texte source/cible, usages, glossaire, profil |
| `validate_project` | `root` | issues, erreurs, avertissements |
| `suggest_translation_destination` | `root`, `locale`, `text`, `key?` | fichier et clé proposés |

### Écriture (plan + approbation)

| Outil | Entrées | Effet |
|---|---|---|
| `preview_change_plan` | `root`, `file`, `key`, `value` | construit le diff et le hash, **n'écrit pas** |
| `apply_change_plan` | `root`, `file`, `key`, `value`, `hash`, `confirm` | écrit seulement si `confirm=true` et hash courant identique |

`apply_change_plan` refuse sans `confirm=true`, refuse un hash obsolète, et le writer vérifie le confinement des chemins, sauvegarde le fichier et permet le rollback.

## 4. Flux agent recommandé

1. `project_status` puis `index_project` si nécessaire.
2. `find_untranslated_strings` / `scan_project`.
3. `get_translation_context` pour la clé visée.
4. `preview_change_plan`, relire le diff et le hash.
5. `apply_change_plan` avec `confirm=true`.
6. `validate_project` puis `index_project`.

## 5. Sécurité

- Aucun appel réseau, aucun provider IA, aucun shell dans le serveur.
- Le code des dépôts analysés n'est jamais exécuté.
- Tous les chemins passent par les cas d'usage et le writer (canonicalisation, confinement, hash, sauvegarde).
- Une écriture exige un aperçu préalable et une confirmation explicite ; pas de mode « auto-apply ».
- Le serveur hérite des droits de l'utilisateur ; ne l'exposer qu'à un client local de confiance.

## 6. Compatibilité et tests

- Protocole MCP `2024-11-05` (le serveur renvoie la version demandée par le client).
- Test d'intégration stdio : [`crates/localize-mcp/tests/protocol.rs`](../crates/localize-mcp/tests/protocol.rs) — initialize, tools/list, index, statut, untranslated, validation, preview, refus sans approbation, application avec hash.
- Testé localement par le test stdio ; la validation avec Claude Code / Codex / OpenCode se fait en ajoutant la configuration ci-dessus et en redémarrant le client.
- Les résultats utilisent `content` texte JSON et `structuredContent` (objet) ; les erreurs d'outil renvoient `isError: true`.

## 7. Limites actuelles

- Pas d'outils de traduction IA ni de gestion des providers via MCP (ils restent dans le Desktop/CLI, avec consentement explicite).
- Pas de multi-projets dans une même session : un `root` par appel.
- Pas de streaming ni de ressources MCP (prompts) — uniquement des outils.
