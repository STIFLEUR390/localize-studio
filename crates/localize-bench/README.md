# Benchmarks phase 0

Mesures reproductibles sur les fixtures, sans exécuter leur code.

```bash
cargo run -p localize-bench -- tree-sitter   # Tree-sitter vs scanner JS/TS
cargo run -p localize-bench -- graph         # SQLite/arêtes/FTS5 vs petgraph
cargo run -p localize-bench -- walker        # inventaire sur 5 000 fichiers
```

## Tree-sitter vs scanner

Le benchmark parse les fichiers JS/TS des fixtures avec Tree-sitter et exécute le scanner d'extraction sur les mêmes fichiers. Tree-sitter produit un AST ; le scanner produit des candidats et usages. Le parse seul ne fait pas l'extraction.

Mesure indicative (Fedora, 2 fichiers, 356 octets, 20 itérations) :

| Implémentation | Temps / itération | Débit |
|---|---:|---:|
| Tree-sitter (parse) | 0,27 ms | 1,3 Mo/s |
| Scanner (extraction) | 0,11 ms | 3,1 Mo/s |

Décision : garder le scanner déterministe pour le MVP (rapide, zéro dépendance de grammaire). Introduire Tree-sitter lorsque la précision AST sera nécessaire (extracteurs phase 6), avec des grammaires ciblées et un budget de maintenance vérifié. Le corpus est petit : relancer sur de vrais dépôts avant toute conclusion de performance.

## SQLite + arêtes + FTS5 vs graphe dédié

Mesure indicative (5 000 fichiers, 20 recherches, machine Fedora) :

| Opération | Total | Par opération |
|---|---:|---:|
| SQLite arêtes (construction) | 672 ms | 672 ms |
| SQLite arêtes (5 000 voisins) | 3 803 ms | 19 ms |
| FTS5 (construction) | 36 ms | 36 ms |
| FTS5 (recherche) | 7,7 ms | 0,039 ms |
| petgraph (construction) | 0,9 ms | 0,9 ms |
| petgraph (BFS complet) | 114 ms | 0,57 ms |

Lecture : la construction SQLite est linéaire mais coûteuse en requêtes par nœud ; les voisins d'un projet à 5 000 fichiers sont une lecture volontairement large (le vrai usage filtre et pagine), tandis que petgraph gagne en mémoire mais doit être reconstruit à chaque démarrage. FTS5 reste très rapide pour la recherche de chemins. Décision : conserver SQLite + arêtes + FTS5 au MVP ; optimiser les insertions par lot si un dépôt dépasse ~10 000 fichiers ; ne pas ajouter de base graphe externe sans requête mesurée qui l'exige.

## Walker `.gitignore` / `.localizeignore`

Arborescence générée : 5 000 sources, 100 logs, un fichier vendor ignoré mais forcé, un répertoire `generated/` ignoré et un lien symbolique bouclé vers la racine.

| Mesure | Valeur |
|---|---:|
| Fichiers inclus | 5 005 |
| Chemins ignorés avec raison | 101 |
| Inclusions forcées | 1 |
| Durée | 125 ms |
| Débit | ~40 000 fichiers/s |

Vérifié : le symlink n'est pas suivi (pas de boucle), `vendor/` n'est parcouru que pour l'inclusion forcée, et chaque exclusion porte sa raison.


