# cp2030-zonal — CP2030 endpoint fleet, zonally allocated

Builds `data/packs/cp2030/cp2030_fleet_zonal.csv` from Task 1's GB-total
fleet (`data/packs/cp2030/cp2030_fleet.csv`) under two committed
conventions and one controller ruling — see
`docs/notes/cp2030-data-report.md` §"Allocation" for the full citation
trail and caveat text.

- **Wind** (offshore/onshore): Scotland/rest-of-GB split from the NESO
  Clean Power 2030 data workbook sheet ES5 (Further Flex and Renewables
  pathway), then a North/South Scotland sub-split using the REPD-northing
  shares already committed for the 2024 3-zone scenario
  (`data/packs/cf-gb2/gb3_cf_report.json`). The ES5 regional
  Capacity (MW) figures are licence UNCLEAR-NESO-ToC (not the Data Portal
  Open Data Licence) and so are not hardcoded in this script: they must
  be extracted into `data/packs/cp2030/es5_spatial_ffr.csv` (gitignored,
  pinned by `data/packs/cp2030.sha256`) before running; the script exits
  with a fetch-first message if that file is absent.
- **Everything else** (solar, nuclear, ccgt, biomass, hydro, battery
  power/energy): the committed 2024 zonal proportions
  (`scenarios/gb-2024-3zone.toml`), scaled to the Task 1 GB total
  ("siting inertia").
- **Pumped hydro**: controller ruling — the committed 2024 PHES fleet
  carried unchanged (no 2030 PHES-only GB total is published).

Both the zonal CSV and the Task 1 fleet CSV it reads are pack outputs
(fetched-and-built, gitignored, pinned by manifest checksum only —
`data/packs/cp2030.sha256`); the script itself is committed.

Stdlib-only (Python >= 3.11 for `tomllib`); deterministic pure
transformation, no network access.

## Usage

```
python3 scripts/cp2030-zonal/build_zonal.py
```

Writes `data/packs/cp2030/cp2030_fleet_zonal.csv` and asserts, for every
row with a published Task 1 GB total, that `nsco_gw + ssco_gw + rgb_gw`
reproduces that total to <= 1e-9 — exits nonzero on mismatch. Run this
after any change to `cp2030_fleet.csv` or `gb-2024-3zone.toml`, and
re-pin `data/packs/cp2030.sha256` (`shasum -a 256 cp2030/cp2030_fleet_zonal.csv`
from `data/packs/`).

## Allocation is a stated convention, not a claim

Every number in the output CSV carries a `convention_ref` — quote it
alongside the value. In particular: the wind Scotland/rest split is
pathway-specific (Further Flex and Renewables); the battery-energy row
mixes bases with the battery-power row (Task 1 §5); the pumped-hydro
rows are not a 2030 forecast at all, just today's fleet held flat.
