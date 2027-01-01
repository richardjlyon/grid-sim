#!/bin/bash
# Rewrite data/packs/reference.sha256 from the files now in data/reference/.
#
# Run this after changing a reference file ON PURPOSE (R3-M11). A run that reads
# a reference file checks it against that manifest and refuses it if it has
# changed, so the manifest must move in the same commit as the file, and the
# change to the file needs its reason in the commit message.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/data/reference"
out="$root/data/packs/reference.sha256"
tmp="$(mktemp)"
for f in $(LC_ALL=C ls | LC_ALL=C sort); do
  hash="$(shasum -a 256 -- "$f" | cut -d' ' -f1)"
  printf '%s  ../reference/%s\n' "$hash" "$f" >> "$tmp"
done
mv "$tmp" "$out"
echo "wrote $out"
