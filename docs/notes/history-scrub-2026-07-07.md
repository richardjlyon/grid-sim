# History scrub — 2026-07-07 (dated record)

On 2026-07-07 the repository history was rewritten with git-filter-repo
to remove private-communication material (a correspondent's identity,
email addresses, message quotes, a private-thread name, and one
unpublished business fact) that had entered committed files and one
commit message between 2026-07-03 and 2026-07-07. This enforces the
CLAUDE.md hard rule adopted the same day: private communications never
enter the repo; the amendment-record discipline protects technical
records only. The rewrite was executed at alpha stage, before any
open-sourcing, precisely so the permanent history is clean.

Consequences, stated for the record:

- **Engine git hashes quoted in artefacts written before this note**
  (run reports, review notes, the ledger, run-output metadata) refer to
  PRE-REWRITE commit ids. Content is unchanged apart from the redaction
  strings, so results remain reproducible from the same trees; an
  old→new commit map is held off-repo for translation.
- The eight `stage-N-validated` tags were carried across the rewrite.
- Anonymous forms now stand in for the removed material: "an industry
  correspondent", "the company (on file)", the citation key **[PC26]**
  (formerly a named personal communication) in
  `data/reference/heating-cop.toml`, "[redacted-email]",
  "[private thread]", "[private remark]". Named attribution may be
  restored later ONLY with the correspondent's written consent.
- No pinned value, digest, or test expectation moved: the rewrite
  touched prose, comments, and string literals only. Verified
  post-rewrite: workspace compiles; the reference-file parse pins pass.
