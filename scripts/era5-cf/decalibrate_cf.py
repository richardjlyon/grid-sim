#!/usr/bin/env python3
"""Build the PHYSICAL capacity-factor trace families by removing the
delivery calibration from the committed calibrated ones.

# Why two families exist

`derive_cf.py` applies one multiplicative factor per technology so that
2024 annual energy matches what GB actually *delivered* (see
`docs/notes/era5-cf-2024-report.md`, "Calibration"). That is exactly
right for the 2024 validation scenario, whose whole purpose is to
reproduce observed output.

It is wrong for a future-fleet scenario. The report states why the
offshore factor is below 1: "the raw curve has no curtailment (GB
curtails offshore-heavy wind)". So observed curtailment is baked into
the input trace — and the adequacy engine then curtails again on top of
it. The same energy is discarded twice. A model that throws energy away
twice is wrong in a way no declaration can rescue.

Hence the rule this script exists to serve: **a trace calibrated to
delivered output is used only where reproducing that output is the
purpose, and never in a scenario whose engine will itself compute
curtailment.**

# Why division rather than a rebuild

Physical traces were never kept as artefacts — `derive_cf.py` applies the
factor before writing. Recovering them is a choice between rebuilding
from the ERA5 cutouts with the calibration step omitted, and dividing the
factor back out of the finished product. This script does the latter,
and it is EXACT rather than approximate, for two reasons that were
checked rather than assumed:

1. **The factor is available at full precision.** `derive_cf.py` records
   it to 4 dp only, but the zonal build (`derive_cf_gb2zone.py`) writes
   `calibration_factors_applied` into `data/packs/cf-gb2/gb2_cf_report.json`
   at full float32 precision — the same pinned 2024 GB factors, and the
   same values that were actually applied. Those are what this script
   reads; it does not hard-code them.
2. **The calibration never clipped.** `derive_cf.py` clips to [0, 1]
   after applying the factor, and clipping would be irreversible. It did
   not occur: `era5_cf_report_2024.json` records
   `clipped_periods_at_1 = 0` for all three technologies, and it cannot
   occur by construction — the raw wind ceiling is PMAX x LOSSES = 0.855,
   and 0.855 x 1.0395 = 0.889 < 1 for the only factor above one.

So `physical = calibrated / factor` recovers the pre-calibration trace to
the precision at which it was stored.

# What this does NOT fix

The 2050 fleet is different plant — taller turbines, better sites, a
different power curve — and these traces still model it with 2024
hardware. That gap is roughly 97 TWh at CCC 2050 capacities, stays
adequacy-ADVERSE, and is `turbine-spec`'s work. Every scenario repointed
at a physical family declares it.

# Output

Sibling packs, same file names and schema as their calibrated originals:

    data/packs/cf/          -> data/packs/cf-physical/
    data/packs/cf-gb2/      -> data/packs/cf-gb2-physical/

The 2024 single-year traces in `data/packs/2024/processed/` are
value-identical to the `cf` family's 2024 entries (verified), so
single-year future-fleet scenarios point at `cf-physical` too rather than
needing a third family.

Usage:
    python decalibrate_cf.py <repo-root>
    python decalibrate_cf.py <repo-root> --check   # verify, write nothing
"""

import argparse
import json
import sys
from pathlib import Path

import pandas as pd

# Which technology each trace file belongs to, by the token in its name.
TECHNOLOGIES = ("offshore", "onshore", "solar")

# Families to de-calibrate: (source pack, destination pack).
FAMILIES = (
    ("cf", "cf-physical"),
    ("cf-gb2", "cf-gb2-physical"),
)

# Where the full-precision factors live (see the module docstring).
FACTORS_REPORT = Path("data/packs/cf-gb2/gb2_cf_report.json")

# Where the clipping evidence lives.
CLIP_REPORT = Path("data/packs/2024/processed/era5_cf_report_2024.json")


def load_factors(root: Path) -> dict[str, float]:
    """The calibration factors as actually applied, at full precision."""
    path = root / FACTORS_REPORT
    if not path.exists():
        sys.exit(f"missing {path} — the full-precision factors live there")
    report = json.loads(path.read_text())
    factors = report["calibration_factors_applied"]
    missing = [t for t in TECHNOLOGIES if t not in factors]
    if missing:
        sys.exit(f"{path} has no factor for: {', '.join(missing)}")
    return {t: float(factors[t]) for t in TECHNOLOGIES}


def assert_no_clipping(root: Path) -> None:
    """Refuse to run if the calibration clipped — that is irreversible."""
    path = root / CLIP_REPORT
    if not path.exists():
        sys.exit(f"missing {path} — cannot confirm the calibration never clipped")
    report = json.loads(path.read_text())
    for tech, entry in report["technologies"].items():
        clipped = entry.get("clipped_periods_at_1")
        if clipped is None:
            sys.exit(f"{path}: {tech} does not record clipped_periods_at_1")
        if clipped != 0:
            sys.exit(
                f"{path}: {tech} clipped in {clipped} periods — the calibration is "
                "NOT invertible for this pack and the traces must be rebuilt from "
                "the ERA5 cutouts with the calibration step omitted"
            )


def technology_of(name: str) -> str | None:
    for tech in TECHNOLOGIES:
        if f"_{tech}_" in name:
            return tech
    return None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("repo_root", type=Path)
    ap.add_argument(
        "--check",
        action="store_true",
        help="verify inputs and report what would be written, then stop",
    )
    args = ap.parse_args()
    root = args.repo_root.resolve()

    assert_no_clipping(root)
    factors = load_factors(root)
    print("calibration factors, as applied (full precision):")
    for tech, factor in factors.items():
        print(f"  {tech:<9} {factor!r}")

    total = 0
    for source_name, destination_name in FAMILIES:
        source = root / "data" / "packs" / source_name
        destination = root / "data" / "packs" / destination_name
        if not source.exists():
            print(f"  SKIP {source_name}: not present")
            continue
        traces = sorted(source.glob("*.parquet"))
        if not args.check:
            destination.mkdir(parents=True, exist_ok=True)
        written = 0
        for path in traces:
            tech = technology_of(path.name)
            if tech is None:
                print(f"  SKIP {path.name}: no technology in the name")
                continue
            if args.check:
                written += 1
                continue
            frame = pd.read_parquet(path)
            column = frame["cf"]
            # The inverse of the calibration multiply, in the column's own
            # dtype so the physical family stores exactly as its source does.
            frame["cf"] = (column / factors[tech]).astype(column.dtype)
            frame.to_parquet(destination / path.name)
            written += 1
        print(f"  {source_name} -> {destination_name}: {written} traces")
        total += written

    if args.check:
        print(f"check only — {total} traces would be written")
    else:
        print(f"wrote {total} physical traces")


if __name__ == "__main__":
    main()
