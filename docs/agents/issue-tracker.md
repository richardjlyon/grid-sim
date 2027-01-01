# Issue tracker: OpenSpec changes

Work for this repo is tracked as OpenSpec changes, not as issues on a hosted
tracker. Skills that create, read or update issues (`to-tickets`, `to-spec`,
`code-review` spec axis) use this convention.

## What an issue is

- An issue or ticket is an OpenSpec change: a folder
  `openspec/changes/<kebab-name>/` holding its proposal, design, specs and
  tasks.
- Create one with `/opsx:propose`. Check it with `openspec validate --strict`.
- Revise one with `/opsx:update`; implement with `/opsx:apply`.

## The register

- Read `openspec/changes/REGISTER.md` before opening or acting on any change.
- Every new change gets an entry in the register stating its status.
- A change that passes `openspec validate --strict` is well-formed. That does
  not mean it is ready to build: the register says which changes are.

## Closing

- A completed change is archived with `/opsx:archive`.
- Delta specs are synced to the main specs with `/opsx:sync`.

## Not used

- There are no GitHub or Gitea issues for this repo. Do not call `gh issue`
  or any other hosted-tracker CLI for grid-sim work.

## Private communications

Repeated verbatim from `CLAUDE.md`; applies to every change file:

> **Private communications never enter the repo** (policy: Richard,
> 2026-07-07). No correspondent names in private-communication context,
> no email addresses, no message quotes, no unpublished business facts —
> in ANY committed file or commit message: work orders, run reports,
> reviews, code comments, test strings, the ledger. Refer to people as
> "an industry correspondent (identity on file)"; attribute private-
> communication data with anonymous citation keys (e.g. [PC26]) until
> written consent to name. The repo may be open-sourced; history
> preserves amendments, so redaction-after-commit is not containment.
> The amendment-record discipline protects technical records only.
> Repeat this rule verbatim in every subagent work order.
