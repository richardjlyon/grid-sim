#!/usr/bin/env bash
# One-way curated export for the public mirror (github.com/grid-modeller/grid-sim).
#
# Produces a CLEAN SNAPSHOT of a single committed tree — never git history —
# per the 2026-07-09 pre-open-sourcing leak audit. The private gitea repo
# remains the full-history source of truth. Method: `git archive` (so
# untracked/ignored working-tree material can never leak), then path
# exclusions, then in-place redactions, then a hard leak gate that fails the
# export if any banned pattern survives.
#
# Usage: scripts/export-public-snapshot.sh <ref> <output-dir>
# The output dir must not exist. An EXPORT-REPORT.txt is written NEXT TO the
# output dir (not inside it) for review; it is not part of the snapshot.

set -euo pipefail

REF="${1:?usage: export-public-snapshot.sh <ref> <output-dir>}"
OUT="${2:?usage: export-public-snapshot.sh <ref> <output-dir>}"

[ -e "$OUT" ] && { echo "refusing: $OUT already exists" >&2; exit 1; }
REPO_ROOT="$(git rev-parse --show-toplevel)"
COMMIT="$(git -C "$REPO_ROOT" rev-parse --verify "$REF^{commit}")"

# ---------------------------------------------------------------------------
# Exclusions (leak audit 2026-07-09, Richard's ruling: all flagged items out).
# Rationale classes: private session ledger (memory/, CLAUDE.md, .claude/,
# .project.yml), private-communication context notes (d16 family), named
# third parties / unpublished plans (papers files, book-programme review,
# figure work order), internal process artefacts (superpowers, scrub record),
# book-adjacent prototype (grid-game).
# ---------------------------------------------------------------------------
EXCLUDE=(
  # this script itself: private-side tooling; its exclusion list names
  # the private files and its gate patterns would trip the gate.
  "scripts/export-public-snapshot.sh"
  "scripts/check-public-snapshot.sh"
  # the test of those two scripts: it runs them, so it belongs with them
  "grid-cli/tests/export_snapshot.rs"
  "memory"
  "CLAUDE.md"
  ".claude"
  ".project.yml"
  "grid-game"
  "docs/superpowers"
  "docs/notes/academic-papers-plan.md"
  "docs/notes/papers-file-note.md"
  "docs/notes/book-programme-governance-sync-review.md"
  "docs/notes/history-scrub-2026-07-07.md"
  "docs/notes/cfd-merchant-vs-cfd-revenue-figure-work-order.md"
  "docs/notes/d16-geothermal-source-temperature.md"
  "docs/notes/d16-work-order.md"
  "docs/notes/d16-scop-readout-work-order.md"
  "docs/notes/d16-scop-readout-run-report.md"
  "docs/notes/d16-geothermal-engine-run-report.md"
  "docs/notes/d16-geothermal-engine-review.md"
)

mkdir -p "$OUT"
git -C "$REPO_ROOT" archive --format=tar "$COMMIT" | tar -x -C "$OUT"

for path in "${EXCLUDE[@]}"; do
  rm -rf "${OUT:?}/$path"
done

# ---------------------------------------------------------------------------
# Redactions applied to the files that ship (core docs carry inline
# references that must not go public verbatim).
# ---------------------------------------------------------------------------
# Redact the book working title (straight or typographic apostrophe).
grep -rIlE 'User.s Manual' "$OUT" 2>/dev/null | while IFS= read -r f; do
  perl -CSD -pi -e 's{The Grid: A User[\x27\x{2019}]s Manual}{[book programme]}g' "$f"
done
# Redact local absolute paths (reveal username + sibling private repos).
grep -rIl '/Users/rjl' "$OUT" 2>/dev/null | while IFS= read -r f; do
  perl -pi -e 's{/Users/rjl[A-Za-z0-9._/-]*}{[local path]}g' "$f"
done
# Redact residual book-workspace relative paths and the unannounced
# programme name (both inline in core governance docs).
grep -rIl 'book-the-grid' "$OUT" 2>/dev/null | while IFS= read -r f; do
  perl -pi -e 's{[A-Za-z0-9._/-]*book-the-grid[A-Za-z0-9._/-]*}{[book workspace]}g' "$f"
done
grep -rIl 'National Energy Audit' "$OUT" 2>/dev/null | while IFS= read -r f; do
  perl -pi -e 's{National Energy Audit}{[separate programme]}g' "$f"
done

# ---------------------------------------------------------------------------
# Hard leak gate: if any banned pattern survives exclusion+redaction, the
# export FAILS. Extend this list before ever relaxing it.
# ---------------------------------------------------------------------------
FAIL=0
gate() { # description pattern
  local hits
  hits="$(grep -rIn -E -- "$2" "$OUT" | grep -v "noreply@anthropic.com" || true)"
  if [ -n "$hits" ]; then
    echo "LEAK GATE FAILED — $1:" >&2
    echo "$hits" | head -20 >&2
    FAIL=1
  fi
}
gate "email address"            "[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}"
gate "private host"             "kwlan"
gate "local absolute path"      "/Users/rjl"
gate "book working title"       "User.s Manual"
gate "book workspace repo"      "book-grid|book-the-grid"
gate "unannounced programme"    "National Energy Audit"
gate "redaction placeholder"    "redacted-email"
[ "$FAIL" -eq 0 ] || { echo "export aborted; staging left at $OUT for inspection" >&2; exit 1; }

# ---------------------------------------------------------------------------
# A public copy has no Git history, so its build cannot name its own engine
# version (F-36). Write the source commit where the build looks for it.
# ---------------------------------------------------------------------------
printf '%s\n' "$COMMIT" > "$OUT/ENGINE_VERSION"

# ---------------------------------------------------------------------------
# The export checks itself (F-34): the README's relative links resolve, and
# the Clean Power 2030 study's expected files are where its test reads them,
# and no code file names a path the export leaves out.
# ---------------------------------------------------------------------------
bash "$REPO_ROOT/scripts/check-public-snapshot.sh" "$OUT" "${EXCLUDE[@]}" || {
  echo "export aborted: the snapshot is not whole; staging left at $OUT for inspection" >&2
  exit 1
}

# ---------------------------------------------------------------------------
# Report (outside the snapshot).
# ---------------------------------------------------------------------------
REPORT="$(dirname "$OUT")/EXPORT-REPORT.txt"
{
  echo "public snapshot export"
  echo "source commit: $COMMIT ($(git -C "$REPO_ROOT" log -1 --format=%cI "$COMMIT"))"
  echo "exported:      $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "excluded paths:"
  printf '  %s\n' "${EXCLUDE[@]}"
  echo "redactions: book working title; local absolute paths"
  echo "leak gate: PASSED"
  echo "snapshot check (README links, Clean Power 2030 expected files, no code file naming an excluded path): PASSED"
  echo "ENGINE_VERSION: $COMMIT"
  echo "files: $(find "$OUT" -type f | wc -l | tr -d ' ')"
} > "$REPORT"
echo "export OK: $OUT"
echo "report:    $REPORT"
