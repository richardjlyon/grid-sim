#!/usr/bin/env bash
# Check that an exported public snapshot is whole (F-34). Run by
# scripts/export-public-snapshot.sh on every export; also usable alone.
#
# Usage: scripts/check-public-snapshot.sh <snapshot-dir> [excluded-path ...]
# (the export passes the paths it leaves out; with none given, check 3 is skipped)
#
# Fails (exit 1, reasons on stderr) if
#   1. a relative link in the snapshot's README.md does not resolve inside it, or
#   2. a file the Clean Power 2030 study's test reads (the "investigations/..."
#      csv paths written in grid-adequacy/tests/acceptance_cp2030_constraint.rs)
#      is not in the snapshot at that path, or
#   3. a code file in the snapshot (*.rs, *.sh, *.py, Cargo.toml) names a path
#      the export leaves out. The rule: a line that is not a comment (does not
#      start, after spaces, with // or #) holds the excluded path as a whole
#      word, so a test that runs or reads it would break in the public copy.
#      Prose (*.md, *.typ) and comments are not dependencies and are not read.

set -uo pipefail

DIR="${1:?usage: check-public-snapshot.sh <snapshot-dir> [excluded-path ...]}"
shift
[ -d "$DIR" ] || { echo "no such folder: $DIR" >&2; exit 1; }
FAIL=0

# 1. Relative links in the README: [text](path) or [text](path#anchor).
if [ -f "$DIR/README.md" ]; then
  while IFS= read -r target; do
    path="${target%%#*}"
    [ -z "$path" ] && continue
    case "$path" in http://*|https://*|mailto:*) continue ;; esac
    if [ ! -e "$DIR/$path" ]; then
      echo "SNAPSHOT CHECK FAILED: README.md links to $path, which is not in the snapshot" >&2
      FAIL=1
    fi
  done < <(grep -oE '\]\([^)]+\)' "$DIR/README.md" | sed -E 's/^\]\(//; s/\)$//')
else
  echo "SNAPSHOT CHECK FAILED: the snapshot has no README.md" >&2
  FAIL=1
fi

# 2. The Clean Power 2030 study's expected files, where its test reads them.
TEST="$DIR/grid-adequacy/tests/acceptance_cp2030_constraint.rs"
if [ -f "$TEST" ]; then
  FOUND=0
  while IFS= read -r file; do
    FOUND=$((FOUND + 1))
    if [ ! -e "$DIR/$file" ]; then
      echo "SNAPSHOT CHECK FAILED: the Clean Power 2030 study's test reads $file, which is not in the snapshot" >&2
      FAIL=1
    fi
  done < <(grep -oE '"investigations/[^"]+\.csv"' "$TEST" | tr -d '"' | sort -u)
  if [ "$FOUND" -eq 0 ]; then
    echo "SNAPSHOT CHECK FAILED: found no investigations/*.csv path in $TEST to check" >&2
    FAIL=1
  fi
else
  echo "SNAPSHOT CHECK FAILED: the Clean Power 2030 study's test is not in the snapshot" >&2
  FAIL=1
fi


# 3. No code file depends on a path the export leaves out.
#    "Names" means the path opens a quoted string ("grid-game/src",
#    "scripts/x.sh/..."), or in a *.sh file also follows a space (bash scripts/x.sh).
#    A path inside a longer sentence or message is prose, not a dependency.
#    Allowance 1: a line carrying the words "snapshot-check: allow" (with a reason
#    beside it) is skipped; the code there must itself cope with the path being absent.
#    Allowance 2: a Cargo.toml line starting "exclude" says the folder is NOT part of
#    the build, which is the opposite of a dependency.
for excluded in "$@"; do
  esc="$(printf '%s' "$excluded" | sed -E 's/[].[\\^$*+?(){}|]/\\&/g')"
  end='(/|["'"'"']|[[:space:]]|$)'
  while IFS= read -r hit; do
    echo "SNAPSHOT CHECK FAILED: $hit: names $excluded, which the export leaves out" >&2
    FAIL=1
  done < <(
    {
      find "$DIR" \( -name '*.rs' -o -name '*.sh' -o -name '*.py' -o -name Cargo.toml \) -type f -not -path '*/target/*' -print0 |
        xargs -0 grep -nE -- "[\"']$esc$end" 2>/dev/null
      find "$DIR" -name '*.sh' -type f -not -path '*/target/*' -print0 |
        xargs -0 grep -nE -- "[[:space:]]$esc$end" 2>/dev/null
    } |
      grep -vE '^[^:]+:[0-9]+:[[:space:]]*(//|#)' |
      grep -v 'snapshot-check: allow' |
      grep -vE '^[^:]+/Cargo\.toml:[0-9]+:[[:space:]]*exclude' |
      sed -E "s#^$DIR/##; s#^([^:]+):([0-9]+):.*#\\1:\\2#" | sort -u
  )
done

exit "$FAIL"
