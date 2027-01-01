#!/usr/bin/env python3
"""Tile the observed-2024 generation-by-fuel and B4/B6 day-ahead limit
traces across 1985-2024, for the CP2030 constraint study's 3-zone family
(40 weather years, fixed 2024 fleet/wires — task 4 of the CP2030 work
order, docs/notes/work-order-cp2030-constraint-40y.md).

Convention (D9, the same rule already committed for
`data/packs/demand-tiled/`, `scripts/era5-cf/tile_demand.py`): for weather
year Y, trace(Y, month, day, half-hour) = trace(2024, month, day,
half-hour). Feb 29: non-leap target years OMIT it; leap target years
(1988, 1992, ..., 2020, 2024) keep 2024's Feb 29. 2024's own output is the
REAL 2024 data, byte-identical to the source on the columns carried
forward (asserted below), so the per-year file family is uniform.

Two trace families, two tiling shapes:

1. genfuel_<YEAR>.{parquet,csv} — DENSE. The exact column union read from
   generation_by_fuel_2024.parquet by the [[zones.exogenous_supply]]
   blocks in scenarios/gb-2024-3zone.toml: the ten `int*` interconnector
   columns (intelec, intew, intfr, intgrnl, intifa2, intirl, intned,
   intnem, intnsl, intvkl), `ps` (pumped-storage net), and `other`
   (residual FUELHH categories) — plus `utc_start`. Source is a complete
   17,568-period leap-year series with no missing rows, so every target
   year's calendar date has a source row to copy; target row counts are
   therefore exactly the demand-tiled row counts (17,568 leap / 17,520
   non-leap).

2. b4_limits_<YEAR>.{parquet,csv}, b6_limits_<YEAR>.{parquet,csv} — SPARSE.
   Column `limit_mw` only, from data/packs/b6/processed/{b4,b6}_da_flows_
   limits.parquet (a rolling multi-year NESO fetch; only the 2024 calendar
   subset is used here). That subset itself has gaps — whole missing days
   in the raw feed (b4: 8 distinct dates / 288 rows; b6: 9 distinct dates
   / 354 rows, 2024 subset) plus a handful of present-but-null rows (3
   each). Per the brief: preserve sparsity exactly — a tiled row exists
   for target year Y's calendar date D only if the 2024 source has a row
   for D (whether or not that row's value is null); missing 2024 dates
   produce NO row in any target year, never a filled/interpolated one.
   Consequently b4/b6 per-year row counts do NOT match demand-tiled's
   (they are demand-tiled's count minus 48 Feb-29 rows for non-leap
   targets, minus the ~300 gap rows throughout the year — see the
   assertions below for exact figures).

Output convention: UTC half-hourly `utc_start`, `timestamp[us, tz=UTC]`
(docs/03-domain-model.md, docs/06-conventions.md; grid-core/src/trace.rs
TIME_COLUMN). genfuel keeps utc_start as a plain column (mirroring the
source's own layout); b4/b6 keep utc_start as the pandas index (mirroring
the source's own layout) — both are physically the same Arrow column,
which is all the grid-core loader inspects.

Fetch-and-build: outputs are gitignored (data/** rule, docs/05-validation.
md); only this script and data/packs/tiled-2024.sha256 are committed.

Usage: python3 build.py <repo-root>
"""

import calendar
import hashlib
import sys
from pathlib import Path

import pandas as pd

YEARS = range(1985, 2025)

GENFUEL_COLUMNS = [
    "intelec", "intew", "intfr", "intgrnl", "intifa2", "intirl",
    "intned", "intnem", "intnsl", "intvkl", "other", "ps",
]
EXPECTED_DENSE_PERIODS = {False: 17_520, True: 17_568}  # keyed by is_leap


def build_genfuel(repo: Path, out_dir: Path) -> None:
    src_path = repo / "data/packs/2024/processed/generation_by_fuel_2024.parquet"
    src = pd.read_parquet(src_path)[["utc_start"] + GENFUEL_COLUMNS]
    if len(src) != 17_568:
        sys.exit(f"{src_path}: expected 17,568 periods, got {len(src)}")
    if src[GENFUEL_COLUMNS].isna().any().any():
        sys.exit(f"{src_path}: unexpected nulls in {GENFUEL_COLUMNS}")

    lookup = src.set_index(src["utc_start"].dt.strftime("%m-%dT%H:%M"))[GENFUEL_COLUMNS]

    for year in YEARS:
        is_leap = calendar.isleap(year)
        full_index = pd.date_range(
            f"{year}-01-01 00:00", f"{year}-12-31 23:30", freq="30min", tz="UTC"
        )
        expected = EXPECTED_DENSE_PERIODS[is_leap]
        if len(full_index) != expected:
            sys.exit(f"genfuel {year}: date_range gave {len(full_index)}, expected {expected}")

        if year == 2024:
            df = src.copy()
        else:
            keys = full_index.strftime("%m-%dT%H:%M")
            vals = lookup.loc[keys].reset_index(drop=True)
            df = vals.copy()
            df.insert(0, "utc_start", full_index)

        if len(df) != expected:
            sys.exit(f"genfuel {year}: {len(df)} rows, expected {expected}")

        stem = out_dir / f"genfuel_{year}"
        df.to_csv(f"{stem}.csv", index=False, date_format="%Y-%m-%dT%H:%M:%SZ")
        df.to_parquet(f"{stem}.parquet", index=False)
        print(f"genfuel_{year}: {len(df)} periods "
              f"({'real 2024' if year == 2024 else 'tiled from 2024'})")

    # Identity check (brief step 2): 2024 output == source on shared columns.
    check = pd.read_parquet(out_dir / "genfuel_2024.parquet")
    if not check[["utc_start"] + GENFUEL_COLUMNS].equals(src[["utc_start"] + GENFUEL_COLUMNS]):
        sys.exit("genfuel_2024.parquet is not value-identical to the source on shared columns")
    print("genfuel_2024 identity check: OK")

    # Spot-check row counts against demand-tiled (brief step 1).
    demand_dir = repo / "data/packs/demand-tiled"
    for year in (1985, 1988, 2024):
        demand_len = len(pd.read_parquet(demand_dir / f"demand_{year}.parquet"))
        genfuel_len = len(pd.read_parquet(out_dir / f"genfuel_{year}.parquet"))
        if demand_len != genfuel_len:
            sys.exit(f"row-count spot check failed for {year}: "
                      f"demand-tiled={demand_len} genfuel={genfuel_len}")
        print(f"row-count spot check {year}: demand-tiled={demand_len} "
              f"genfuel={genfuel_len} OK")


def build_limits(repo: Path, out_dir: Path, name: str) -> None:
    src_path = repo / f"data/packs/b6/processed/{name}_da_flows_limits.parquet"
    full_src = pd.read_parquet(src_path)[["limit_mw"]]
    src2024 = full_src.loc["2024-01-01":"2024-12-31 23:30"].copy()
    src2024.index.name = "utc_start"
    n_source_rows = len(src2024)
    n_feb29 = int(((src2024.index.month == 2) & (src2024.index.day == 29)).sum())
    print(f"{name}_limits source (2024 subset): {n_source_rows} rows, "
          f"{n_feb29} of them Feb-29, {int(src2024['limit_mw'].isna().sum())} null limit_mw")

    for year in YEARS:
        is_leap = calendar.isleap(year)
        if is_leap:
            sub = src2024
        else:
            keep = ~((src2024.index.month == 2) & (src2024.index.day == 29))
            sub = src2024[keep]

        expected = n_source_rows if is_leap else n_source_rows - n_feb29
        if len(sub) != expected:
            sys.exit(f"{name}_limits {year}: {len(sub)} rows, expected {expected}")

        if year == 2024:
            df = sub.copy()
        else:
            new_index = sub.index.map(lambda ts: ts.replace(year=year))
            df = sub.set_axis(new_index)
            df.index.name = "utc_start"

        stem = out_dir / f"{name}_limits_{year}"
        df.to_csv(f"{stem}.csv", date_format="%Y-%m-%dT%H:%M:%SZ")
        df.to_parquet(f"{stem}.parquet")
        print(f"{name}_limits_{year}: {len(df)} periods "
              f"({'real 2024' if year == 2024 else 'tiled from 2024, sparsity preserved'})")

    # Identity check (brief step 2): 2024 output == source 2024 subset.
    check = pd.read_parquet(out_dir / f"{name}_limits_2024.parquet")
    if not check.equals(src2024):
        sys.exit(f"{name}_limits_2024.parquet is not value-identical to the source 2024 subset")
    print(f"{name}_limits_2024 identity check: OK")


def write_manifest(packs_dir: Path, out_dir: Path) -> None:
    manifest_path = packs_dir / "tiled-2024.sha256"
    files = sorted(out_dir.glob("*.parquet")) + sorted(out_dir.glob("*.csv"))
    lines = []
    for f in sorted(files, key=lambda p: p.name):
        digest = hashlib.sha256(f.read_bytes()).hexdigest()
        rel = f.relative_to(packs_dir)
        lines.append(f"{digest}  {rel}")
    manifest_path.write_text("\n".join(lines) + "\n")
    print(f"wrote {manifest_path} ({len(lines)} entries)")


def main() -> None:
    repo = Path(sys.argv[1])
    packs_dir = repo / "data/packs"
    out_dir = packs_dir / "tiled-2024"
    out_dir.mkdir(parents=True, exist_ok=True)

    build_genfuel(repo, out_dir)
    build_limits(repo, out_dir, "b4")
    build_limits(repo, out_dir, "b6")
    write_manifest(packs_dir, out_dir)


if __name__ == "__main__":
    main()
