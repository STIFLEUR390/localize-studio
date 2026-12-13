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

## 6. Analyse de code non fiable

Localize Studio lit des dépôts qui ne sont pas nécessairement de confiance. La règle centrale est : **lire n'est pas exécuter**.

### 6.1 Invariants
- Aucun `cargo`, `rustc`, `node`, `npm`, `php`, `python`, `dart` ou `sh` lancé sur le dépôt analysé.
- Aucun `build.rs`, script npm, tâche composer, test ou binaire du dépôt exécuté.
- Aucune écriture dans le dépôt hors d'un plan accepté (voir §4 et le writer).
- Aucun réseau implicite pendant l'analyse.
- Les parseurs sont des bibliothèques in-process ; une erreur de parseur ne doit jamais conduire à une exécution.

### 6.2 Le cas Rust et les autres langages
Un fichier `.rs` est traité comme du texte : pas de compilation, pas de macro ni de proc-macro, pas de `cargo metadata`, `build`, `test`, `run`. Même principe pour JS/TS (`eval` interdit), Vue (pas de compilation SFC), PHP (pas d'inclusion), Dart, Go. La détection de langage ne sert qu'à choisir le scanner.

### 6.3 Idée « copie en .txt »
- Copie **read-only** dans le cache de l'application (`.localize/cache`), extension neutre, sans bit exécutable, taille bornée.
- Le langage reste porté par les métadonnées : la copie `.txt` ne doit pas faire perdre le scanner d'origine.
- Jamais de renommage de l'original, jamais de restauration d'extension à sa place. Toute modification passe par le writer (plan, diff, hash, sauvegarde, rollback).
- L'extension **n'est pas une frontière de sécurité** : un `.txt` reste lisible par n'importe quel outil. La protection réelle est l'absence d'interpréteur et de subprocess. La copie est une défense en profondeur, pas une garantie.
- Ne pas copier les secrets (§2) ; supprimer le cache à la fermeture du projet si l'option est active.

### 6.4 Chemins et système de fichiers
- Symlinks non suivis, boucles de répertoires refusées, `..` rejeté.
- Canonicaliser puis vérifier la containment ; attention au TOCTOU entre validation et lecture/écriture (préférer des handles ou des API de type `openat2`/`cap-std`).
- Lecture seule, permissions minimales, aucun fichier temporaire exécutable.

### 6.5 Limites de ressources
Borner la taille des fichiers, la profondeur, le nombre d'entrées, la longueur des clés et valeurs, le temps d'analyse ; erreurs explicites ; aucune allocation non bornée.

### 6.6 Tauri
- CSP prod et dev explicites, capabilities minimales, validation de toutes les entrées de commandes (racine, chemins, locales).
- Aucun plugin shell, aucun contenu distant.
- Bridge MCP en développement uniquement, bind `127.0.0.1`, jamais en release.
- Signature des mises à jour, aucun secret dans les logs.

### 6.7 CLI
- Aucune interpolation shell construite depuis une entrée ; chemins confinés au projet ; JSON échappé ; limites d'affichage ; codes de sortie stables ; pas de secrets dans les rapports.
- Comportement identique hors TTY.

### 6.8 Tests
Corpus hostile versionné (symlinks, boucles, gros fichiers, JSON profond, extension trompeuse, Unicode), tests de non-régression, puis revue avec un skill Strix et rejeu après correctifs.

### 6.9 Références externes
- Tauri — Security : <https://v2.tauri.app/security/> et Capabilities : <https://v2.tauri.app/security/capabilities/>
- Rust — CVE-2022-21658 (TOCTOU symlink) : <https://blog.rust-lang.org/2022/01/20/cve-2022-21658.html>
- Analyse statique vs build/test sur du code non fiable : <https://safeguard.sh/resources/blog/static-analysis-or-build-and-test-which-is-safe-for-untrusted-code>
- Gestion sûre des chemins (traversée, symlink, TOCTOU) : <https://docs.rs/strict-path>


### 6.10 État d'implémentation (phase sécurité)

- **Aucune exécution** : test de non-régression `crates/localize-application/tests/no_execution.rs` qui échoue si `std::process::Command` apparaît dans les 10 crates d'analyse (CLI/bench exclus). Le CLI n'exécute que ses propres cas d'usage.
- **Chemins** : le walker ne suit pas les symlinks ; le writer canonicalise, confine à la racine et vérifie le hash. Tests dédiés : symlink vers l'extérieur, `../hors-projet`, chemin absolu hors racine.
- **Limites** : `max_file_size` (1 Mio par défaut), `max_entries` (200 000), `max_depth` (64), profondeur JSON gérée par serde ; le walker échoue explicitement (`LimitExceeded`) au-delà. Tous les seuils sont dans `.localize/config.json`.
- **Copie `.txt`** : non implémentée comme mécanisme de sécurité. Elle n'ajouterait rien puisque la lecture est déjà in-process et read-only ; elle reste une option de défense en profondeur si un jour des outils externes lisent le cache.
- **Tauri** : CSP prod/dev explicite, capabilities minimales, bridge MCP enregistré uniquement en debug et bindé sur `127.0.0.1`, aucune commande shell, validation des entrées via les cas d'usage (racine canonique, writer confiné).
- **CLI** : contrat JSON v1, erreurs JSON, stdin jamais lu, écritures uniquement via `plan apply --hash` ou `--write`, aucun secret dans les sorties.
- **Revue Strix** : exécutée sur le dépôt (budget 3 USD, modèle deepseek-v4-flash via OpenRouter).
  - Premier passage : 1 vulnérabilité MEDIUM (`vuln-0001`) — la clé API pouvait suivre une redirection HTTP lors du test `/models`. Corrigé par `.redirects(0)` et traitement de tout statut non-2xx comme échec, avec test local 302.
  - Le même passage a signalé que les commandes `resources` du CLI joignaient `../` sans confinement. Corrigé : elles passent par le résolveur canonique du writer, avec test de non-régression.
  - Re-test après correctifs : **0 vulnérabilité exploitable**. Coût total ≈ 0,037 USD, très en dessous du plafond.
  - Durcissement supplémentaire : validation de l'endpoint provider par `url::Url` (rejet de `127.0.0.1.evil.com`, des identifiants dans l'URL et du HTTP distant).

### 6.11 Limites de configuration

```json
{
  "max_file_size": 1048576,
  "max_entries": 200000,
  "max_depth": 64
}
```

Ces clés sont optionnelles (valeurs par défaut) et validées : `max_entries > 0`, `1 ≤ max_depth ≤ 256`. Un dépassement renvoie une erreur explicite, jamais une analyse partielle silencieuse.
