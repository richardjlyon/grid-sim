#!/usr/bin/env python3
"""Limits for Clean Power 2030's planned wires that carry 2024's outages.

    build.py <repo-root>

"Today's wires" runs on the limits NESO set on boundaries B4 and B6 in 2024,
outages included (pack `tiled-2024`). "Planned wires" ran at the 2030 planning
capability in every half-hour, so the comparison credited the new wires with
the removal of every outage (second hostile review, F-19).

This writes, for each boundary and year, today's limit times the ratio of the
planning capabilities:

    B4   7.313 GW (ETYS 2025, 2030)  over  4.0 GW (ETYS, 2024)
    B6  15.354 GW (ETYS 2025, 2030)  over  6.7 GW (ETYS, 2024)

Rows with no limit stay empty, and the scenario fills them. NESO's "no
constraint recorded" value (9999 MW and above) is written as 999999 MW,
because a scaled B6 limit can itself pass 9999 MW; the scenario declares
`sentinel_high_mw = 999999.0`.

Output: data/packs/planned-2030-limits/{b4,b6}_limits_<year>.parquet, and
data/packs/planned-2030-limits.sha256.
"""
import hashlib
import sys
from pathlib import Path

import pandas as pd

YEARS = range(1985, 2025)
RATIO = {"b4": 7.313 / 4.0, "b6": 15.354 / 6.7}
SENTINEL_MW = 9999.0
SENTINEL_OUT_MW = 999999.0


def main() -> None:
    repo = Path(sys.argv[1])
    packs = repo / "data/packs"
    out = packs / "planned-2030-limits"
    out.mkdir(parents=True, exist_ok=True)
    lines = []
    for name, ratio in RATIO.items():
        for year in YEARS:
            df = pd.read_parquet(packs / f"tiled-2024/{name}_limits_{year}.parquet")
            df["limit_mw"] = df["limit_mw"].astype("float64")
            none_recorded = df["limit_mw"] >= SENTINEL_MW
            df.loc[~none_recorded, "limit_mw"] = df.loc[~none_recorded, "limit_mw"] * ratio
            df.loc[none_recorded, "limit_mw"] = SENTINEL_OUT_MW
            target = out / f"{name}_limits_{year}.parquet"
            df.to_parquet(target)
            lines.append(f"{hashlib.sha256(target.read_bytes()).hexdigest()}  {target.relative_to(packs)}")
        print(f"{name}: x {ratio:.6f}, {len(YEARS)} files")
    (packs / "planned-2030-limits.sha256").write_text("\n".join(lines) + "\n")
    print(f"wrote {packs / 'planned-2030-limits.sha256'} ({len(lines)} entries)")


if __name__ == "__main__":
    main()
