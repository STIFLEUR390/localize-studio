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
