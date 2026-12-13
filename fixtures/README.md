# Corpus de fixtures

Ces projets miniatures servent aux tests et benchmarks de Localize Studio. Ils sont **lus uniquement** : aucun script, build ou test de ces dossiers n'est exécuté par le moteur.

| Fixture | Cas couverts |
|---|---|
| `vue-nuxt` | SFC Vue, `$t` dans template, JSON par locale |
| `react` | TSX, `t()` et texte en dur, JSON par locale |
| `laravel` | PHP `__()`, fichiers `lang/*.php` (extracteur phase 6) |
| `rust` | Rust, chaînes et JSON de locale (extracteur phase 6) |
| `go` | Go, `golang.org/x/text` (extracteur phase 6) |
| `flutter` | Dart, ARB EN/FR (extracteur phase 6) |

Les formats non encore supportés sont volontairement présents : ils documentent l'écart de couverture et évitent de fausser les mesures.
