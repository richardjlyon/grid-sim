# Domain docs

How the engineering skills should consume this repo's domain documentation.
Single-context layout, but the files are the repo's own, not the skill
defaults (`GLOSSARY.md`, `docs/adr/`).

## Before exploring, read these

- **`docs/03-domain-model.md`**: the scenario schema and core types. This is
  the vocabulary.
- **`docs/02-architecture.md`**: the Architecture Decision Record, ADR-1 to
  ADR-12. Read the ADRs that touch the area you are working in.
- **`docs/08-risks-and-decisions.md`**: open decisions, risks, kill criteria.

## Use the domain model's vocabulary

When your output names a domain concept (an issue title, a refactor proposal,
a hypothesis, a test name), use the term as `docs/03-domain-model.md` defines
it. If your output names a module or concept that is not in
`docs/03-domain-model.md`, propose the term and a one-line definition to
Richard. Add it to `docs/03-domain-model.md` only after his yes.
`docs/02-architecture.md` is never edited.

## The ADR is immutable

- Do not edit `docs/02-architecture.md`.
- Do not create `GLOSSARY.md`, `docs/adr/` or numbered ADR files, even when a
  skill (such as `/domain-modeling`) would by default.
- If your output conflicts with an ADR, say so explicitly:

  > _Contradicts ADR-6 (pluggable storage dispatch) because…_

- Put any proposed amendment in the vault hub note
  (`/vault/brain/Projects/Grid Sim.md`), not in the repo.
