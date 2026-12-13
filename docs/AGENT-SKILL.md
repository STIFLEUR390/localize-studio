---
name: localize-studio
description: Use Localize Studio CLI to inspect, extract, translate, validate, and safely update localization resources in a software repository.
---

# Localize Studio Skill

Use Localize Studio as the source of truth for localization operations.

## Mandatory workflow
1. Check project status and configuration.
2. Run or refresh the index.
3. Inspect coverage, exclusions, unsupported files, and parse errors.
4. Use scan results to identify untranslated strings.
5. Inspect project context, resource conventions, and glossary.
6. Build a change plan; do not invent resource paths or namespaces.
7. Preview the diff.
8. Apply only when the user/workflow authorizes the change.
9. Run validation and a final scan.
10. Report modified files, unresolved issues, and analysis limitations.

## Safety rules
- Never claim complete coverage if files are excluded, unsupported, or failed.
- Never silently bypass `.localizeignore` or project rules.
- Never overwrite resources directly when a Localize Studio plan can be used.
- Never merge keys based only on identical text or semantic similarity.
- Preserve placeholders, ICU syntax, markup, and interpolation variables.
- Do not send source content to external APIs unless the configured provider permits it.
- Treat AI output as a proposal; deterministic validation is mandatory.
