#!/usr/bin/env python3
"""Refuse to publish a page that quotes a superseded engine figure.

THE FAILURE MODE THIS EXISTS TO CATCH. When a data repair or an engine
change moves a result, the acceptance pins are updated with it and the
suite goes green again. The published prose does not move, because
nothing tests prose. So a study can sit on the site quoting numbers the
engine stopped producing months ago, with every test passing.

That is exactly what happened to `net-zero-hydrogen-backup`: the
2026-07 wind-trace repoint moved the CCC 2050 deep-backup generation
from 92.0 to 79.1 TWh, curtailment from 59.0 to 86.3, and unserved from
5.25 to 4.08 — and the page went on quoting the first of each for weeks
while its own cited tests passed.

HOW IT WORKS. Every re-pin in this repo leaves a `// was N` comment
beside the new value (the amendment-record discipline). Those comments
are therefore a machine-readable list of every number that USED to be
true and no longer is. This walks them, renders each in the forms a page
might quote it in (raw GWh, TWh to one decimal, TWh rounded), and
searches the published pages for a match.

Draft pages are skipped: a draft is allowed to be wrong, which is what
the draft flag is for.

Exit codes: 0 clean, 1 stale values found, 2 the site repo is missing.

    python3 scripts/check-stale-figures.py [path-to-site-repo]
"""

from __future__ import annotations

import glob
import pathlib
import re
import sys

# Below this, values collide with page numbers, years and percentages.
MINIMUM_VALUE = 100.0
# Below this many characters a match is coincidence, not a quotation.
MINIMUM_LENGTH = 4

DEFAULT_SITE = pathlib.Path.home() / "Code" / "grid-sim-site"


def superseded_values(repo: pathlib.Path) -> dict[str, set[float]]:
    """Every `// was N` in the test suite, in the forms prose might use."""
    forms: dict[str, set[float]] = {}
    for path in glob.glob(str(repo / "grid-*" / "tests" / "*.rs")):
        text = pathlib.Path(path).read_text()
        for match in re.finditer(r"//\s*was\s+([0-9_]+\.?[0-9_]*)", text):
            value = float(match.group(1).replace("_", ""))
            if value <= MINIMUM_VALUE:
                continue
            for form in {f"{value:,.0f}", f"{value/1000:.1f}", f"{value/1000:.0f}"}:
                if len(form) >= MINIMUM_LENGTH:
                    forms.setdefault(form, set()).add(value)
    return forms


def is_draft(text: str) -> bool:
    header = text.split("---", 2)[1] if text.startswith("---") else ""
    return re.search(r"^draft:\s*true\s*$", header, re.MULTILINE) is not None


def main() -> int:
    repo = pathlib.Path(__file__).resolve().parents[1]
    site = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SITE
    if not site.is_dir():
        print(f"site repo not found at {site}", file=sys.stderr)
        return 2

    forms = superseded_values(repo)
    if not forms:
        print("no `// was N` re-pin comments found — nothing to check against")
        return 0

    failures: list[tuple[str, list[str]]] = []
    checked = 0
    for page in sorted(glob.glob(str(site / "notebook" / "*" / "index.qmd"))):
        text = pathlib.Path(page).read_text()
        name = pathlib.Path(page).parent.name
        if is_draft(text):
            print(f"  {name:34s} skipped (draft)")
            continue
        checked += 1
        hits = [
            form
            for form in forms
            # Bounded so 79.1 does not match inside 179.13.
            if re.search(r"(?<![\d.])" + re.escape(form) + r"(?![\d])", text)
        ]
        if hits:
            failures.append((name, sorted(hits)))
        else:
            print(f"  {name:34s} clean")

    if failures:
        print(f"\n{len(failures)} published page(s) quote superseded values:\n")
        for name, hits in failures:
            print(f"  {name}")
            for hit in hits:
                sources = ", ".join(f"{v:,.1f}" for v in sorted(forms[hit]))
                print(f"    {hit:>12}  (re-pinned away from {sources})")
        print(
            "\nEither re-derive the page against the current engine, or mark it\n"
            "`draft: true` until it can be. A passing test suite does not make\n"
            "published prose true."
        )
        return 1

    print(f"\n{checked} published page(s) checked, none quoting a superseded value.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
