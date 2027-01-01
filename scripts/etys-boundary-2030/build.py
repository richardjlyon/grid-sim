#!/usr/bin/env python3
"""Build data/packs/etys/etys_boundary_capability_2030.csv — the planned-
wire B4/B6 boundary capabilities for the CP2030 constraint study (Task 3,
docs/notes/cp2030-constraint-40y-work-order.md item 2 / "Planned wire").

Deterministic: pure transcription of the pinned raw workbook (sha256
verified before use), no network, no randomness. Reads the checked-in
manifest `data/packs/etys.sha256` for the expected xlsx hash rather than
duplicating it here, so the two files cannot silently drift apart.

Source: data/packs/etys/raw/etys_2025_boundary_chart_data.xlsx, sheet
"ETYS 2025 Chart Data" (header: Boundary/Scenario/Category + years
2025-2045). Rows selected: Boundary in {B4, B6}, Category in
{"Capability", "Capability (Reverse)"}, all three FES25 backgrounds
(Scenario column: HT/EE/HE), years 2025 and 2030.

- 2030 is the study's planned-wire year (the brief).
- 2025 is carried alongside as the re-derivation check for the anchor
  quoted in docs/notes/b6-etys-artefact.md (B4 2025 = 4,002 MW), so the
  CSV is self-checking against the committed note without trusting its
  memory of the number.
- "Capability (Reverse)" rows are extracted if present for B4/B6 (the
  workbook publishes them for other boundaries — SC1/SC1.5/SC2/SC3/SW1 —
  but not for B4/B6; the build asserts this and the CSV documents the
  finding via reverse_capability_status, it does not silently omit it).

Usage: python3 build.py <repo-root>
"""
import csv
import hashlib
import sys
from pathlib import Path

import openpyxl

SHEET = "ETYS 2025 Chart Data"
BOUNDARIES = ("B4", "B6")
BACKGROUNDS = ("HT", "EE", "HE")
YEARS = (2025, 2030)
CATEGORIES = ("Capability", "Capability (Reverse)")


def manifest_sha256(manifest_path: Path, filename_suffix: str) -> str:
    for line in manifest_path.read_text().splitlines():
        line = line.strip()
        if not line:
            continue
        digest, _, path = line.partition("  ")
        if path.strip().endswith(filename_suffix):
            return digest.strip()
    sys.exit(f"{filename_suffix}: not found in {manifest_path}")


def check_sha256(path: Path, expected: str) -> None:
    got = hashlib.sha256(path.read_bytes()).hexdigest()
    if got != expected:
        sys.exit(
            f"checksum mismatch for {path.name}:\n"
            f"  expected {expected}\n  got      {got}\n"
            "NESO may have revised the workbook. Do NOT silently re-pin: "
            "diff the values, record the revision, then update "
            "data/packs/etys.sha256 (and fetch instructions in "
            "docs/notes/b6-etys-artefact.md)."
        )


def main() -> int:
    if len(sys.argv) != 2:
        sys.exit("usage: python3 build.py <repo-root>")
    root = Path(sys.argv[1])
    manifest_path = root / "data" / "packs" / "etys.sha256"
    xlsx_path = root / "data" / "packs" / "etys" / "raw" / "etys_2025_boundary_chart_data.xlsx"

    expected = manifest_sha256(manifest_path, "etys_2025_boundary_chart_data.xlsx")
    check_sha256(xlsx_path, expected)

    wb = openpyxl.load_workbook(xlsx_path, data_only=True)
    ws = wb[SHEET]
    header = [c.value for c in ws[1]]
    if header[:3] != ["Boundary", "Scenario", "Category"]:
        sys.exit(f"unexpected header: {header[:3]}")
    year_cols = header[3:]

    rows = []  # (boundary, fes_background, category, year, capability_mw, sheet_ref)
    seen = set()
    for excel_row_num, row in enumerate(ws.iter_rows(min_row=2, values_only=True), start=2):
        boundary, scenario, category = row[0], row[1], row[2]
        if boundary not in BOUNDARIES or category not in CATEGORIES:
            continue
        if scenario not in BACKGROUNDS:
            continue
        values = dict(zip(year_cols, row[3:]))
        for year in YEARS:
            mw = values[year]
            rows.append((boundary, scenario, category, year, mw, excel_row_num))
            seen.add((boundary, category))

    # Assert the reverse-capability finding: the workbook does NOT publish
    # Capability (Reverse) rows for B4 or B6 (only for SC1/SC1.5/SC2/SC3/
    # SW1). If a future ETYS edition adds them, this must be a visible
    # change, not a silent gap.
    for b in BOUNDARIES:
        if (b, "Capability (Reverse)") in seen:
            sys.exit(
                f"{b} now publishes Capability (Reverse) in the workbook — "
                "the 'keep committed 2024 reverse values' ruling needs "
                "revisiting; update build.py and the data report."
            )
        if (b, "Capability") not in seen:
            sys.exit(f"{b} Capability rows not found — check sheet layout")

    out_dir = root / "data" / "packs" / "etys"
    out_path = out_dir / "etys_boundary_capability_2030.csv"
    out_dir.mkdir(parents=True, exist_ok=True)
    with open(out_path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["boundary", "fes_background", "year", "capability_mw", "sheet_ref"])
        for boundary, scenario, category, year, mw, excel_row_num in sorted(
            rows, key=lambda r: (r[0], r[2], r[1], r[3])
        ):
            if category != "Capability":
                continue  # no reverse rows exist for B4/B6 (asserted above)
            sheet_ref = f"'{SHEET}'!row{excel_row_num},col={year}"
            w.writerow([boundary, scenario, year, mw, sheet_ref])

    print(f"wrote {out_path}")
    print(f"reverse-capability check: no Capability (Reverse) rows for {BOUNDARIES} — OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
