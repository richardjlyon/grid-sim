#!/usr/bin/env python3
"""Build data/packs/cp2030/cp2030_fleet_zonal.csv from Task 1's GB-total fleet
(data/packs/cp2030/cp2030_fleet.csv) plus two committed conventions:

  Step 1 (wind only): Scotland/rest-of-GB split of the 2030 pipeline, taken
  from the NESO Clean Power 2030 data workbook sheet ES5 ("Generation
  Spatial data" -- regional Capacity (MW) by technology, Further Flex and
  Renewables pathway -- the pathway already committed in Task 1 Sec.5).
  The Scotland total is then split N/S using the REPD-northing shares
  already committed for the 2024 3-zone scenario
  (data/packs/cf-gb2/gb3_cf_report.json, key
  adopted_capacity_n_share_repd_northing).

  Step 2 (everything else): each technology's committed 2024 zonal
  proportions (scenarios/gb-2024-3zone.toml [[zones.fleet]] /
  [[zones.storage]]), scaled to the Task 1 GB total for that technology
  ("siting inertia" -- stated convention, not a claim).

  pumped_hydro: controller ruling (task-2 brief) -- carry the committed
  2024 PHES fleet UNCHANGED (no LDES build-out beyond today's PHES plus
  the Plan's batteries). Read directly from the 2024 scenario file, not
  scaled to any 2030 total (none exists -- Task 1 Sec.5/8).

Run: python3 scripts/cp2030-zonal/build_zonal.py
Exits nonzero if any zonal row fails to reproduce its Task 1 GB total to
1e-9 (the brief's "assert in the build script" step).

Stdlib only (tomllib requires Python >= 3.11).
"""
import csv
import json
import sys
import tomllib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
TASK1_CSV = REPO_ROOT / "data/packs/cp2030/cp2030_fleet.csv"
SCENARIO_TOML = REPO_ROOT / "scenarios/gb-2024-3zone.toml"
REPD_JSON = REPO_ROOT / "data/packs/cf-gb2/gb3_cf_report.json"
ES5_CSV = REPO_ROOT / "data/packs/cp2030/es5_spatial_ffr.csv"
OUT_CSV = REPO_ROOT / "data/packs/cp2030/cp2030_fleet_zonal.csv"

TOL = 1e-9

# ---------------------------------------------------------------------------
# Step 1 input: NESO Clean Power 2030 data workbook (source D in
# docs/notes/cp2030-data-report.md Sec.2; neso.energy/document/346781,
# retrieved 2026-07-10), sheet ES5 "Generation Spatial data", pathway
# "Further Flex and Renewables" (the pathway committed in Task 1 Sec.5),
# Variable = "Capacity (MW)", by region (all 8 NESO regions; only North
# Scotland / South Scotland / "rest" are used below, but all eight are
# carried so the GB total is an exact, checkable cross-total against the
# ES1 sheet: offshore 50,649.09 MW, onshore 27,326.38 MW, matching Task 1
# Sec.2's ES1 cross-check to the last decimal).
# Licence status: UNCLEAR-NESO-ToC (same finding as Task 1 Sec.3 for every
# NESO document/document-workbook figure -- NOT the Data Portal Open Data
# Licence). Per that finding, these values are NOT hardcoded here -- they
# are read from data/packs/cp2030/es5_spatial_ffr.csv (gitignored, pinned
# by data/packs/cp2030.sha256), which must be produced by fetching source D
# and extracting sheet ES5's regional Capacity (MW) rows into that file
# (columns: technology,region,capacity_mw) before this script can run.


def load_es5_capacity_mw() -> dict[str, dict[str, float]]:
    if not ES5_CSV.exists():
        sys.exit(
            f"Missing {ES5_CSV}.\n"
            "Fetch the NESO Clean Power 2030 data workbook (source D, "
            "docs/notes/cp2030-data-report.md Sec.2), extract sheet ES5 "
            "\"Generation Spatial data\", Capacity (MW), Further Flex and "
            "Renewables pathway, all 8 NESO regions, for offshore_wind and "
            "onshore_wind, and write it to data/packs/cp2030/"
            "es5_spatial_ffr.csv (columns: technology,region,capacity_mw). "
            "Licence status UNCLEAR-NESO-ToC -- do not commit this file; "
            "pin its sha256 in data/packs/cp2030.sha256 once produced."
        )
    capacity: dict[str, dict[str, float]] = {}
    with open(ES5_CSV, newline="") as f:
        for row in csv.DictReader(f):
            capacity.setdefault(row["technology"], {})[row["region"]] = float(
                row["capacity_mw"]
            )
    return capacity


def scotland_share(tech: str, es5_capacity_mw: dict[str, dict[str, float]]) -> float:
    """GB-total share of `tech` sited in Scotland (North + South Scotland
    regions), from the ES5 FF&R capacity table. Cross-check: onshore
    Scotland total here is 20.02 GW, matching Annex 1 Sec.4.1.2.3's prose
    ("~20 GW of onshore wind in Scotland in 2030")."""
    regions = es5_capacity_mw[tech]
    total = sum(regions.values())
    sco = regions["North Scotland"] + regions["South Scotland"]
    return sco / total


def load_task1_totals() -> dict[str, float | None]:
    totals: dict[str, float | None] = {}
    with open(TASK1_CSV, newline="") as f:
        for row in csv.DictReader(f):
            v = row["capacity_gw"].strip()
            totals[row["technology"]] = float(v) if v else None
    return totals


def load_2024_zonal() -> dict:
    with open(SCENARIO_TOML, "rb") as f:
        scen = tomllib.load(f)
    zonal = {"NSCO": {}, "SSCO": {}, "RGB": {}}
    for zone in scen["zones"]:
        zid = zone["id"]
        for fleet in zone.get("fleet", []):
            zonal[zid][fleet["technology"]] = zonal[zid].get(
                fleet["technology"], 0.0
            ) + fleet["capacity_gw"]
        for store in zone.get("storage", []):
            key_power = f"{store['kind']}_power_gw"
            key_energy = f"{store['kind']}_energy_gwh"
            zonal[zid][key_power] = zonal[zid].get(key_power, 0.0) + store["power_gw"]
            zonal[zid][key_energy] = zonal[zid].get(key_energy, 0.0) + store[
                "energy_gwh"
            ]
    return zonal


def load_repd_northing() -> dict[str, float]:
    with open(REPD_JSON) as f:
        d = json.load(f)
    return d["adopted_capacity_n_share_repd_northing"]


def proportion_split(gb_total: float, z2024: dict, zone_a: str, zone_b: str, zone_c: str, base_key: str):
    """Split gb_total across three zones using 2024 zonal proportions of
    `base_key`. zone_c absorbs the float remainder so nsco+ssco+rgb ==
    gb_total to machine precision, not just to the proportion's rounding."""
    a2024 = z2024[zone_a].get(base_key, 0.0)
    b2024 = z2024[zone_b].get(base_key, 0.0)
    c2024 = z2024[zone_c].get(base_key, 0.0)
    base_total = a2024 + b2024 + c2024
    if base_total == 0.0:
        return {zone_a: 0.0, zone_b: 0.0, zone_c: 0.0}
    a = gb_total * (a2024 / base_total)
    b = gb_total * (b2024 / base_total)
    c = gb_total - a - b
    return {zone_a: a, zone_b: b, zone_c: c}


def wind_split(
    gb_total: float,
    tech: str,
    repd: dict[str, float],
    es5_capacity_mw: dict[str, dict[str, float]],
):
    """Step 1: Scotland/rest split (ES5 FF&R), then N/S REPD-northing
    sub-split within Scotland."""
    sco_share = scotland_share(tech, es5_capacity_mw)
    sco_total = gb_total * sco_share
    rgb = gb_total - sco_total
    n_share = repd[tech.replace("_wind", "")]  # 'offshore_wind' -> 'offshore'
    nsco = sco_total * n_share
    ssco = sco_total - nsco
    return {"NSCO": nsco, "SSCO": ssco, "RGB": rgb}, sco_share, n_share


def main() -> int:
    task1 = load_task1_totals()
    z2024 = load_2024_zonal()
    repd = load_repd_northing()
    es5_capacity_mw = load_es5_capacity_mw()

    rows = []  # (technology, nsco, ssco, rgb, convention_ref, note)

    # --- Step 1: wind ---
    for tech in ("offshore_wind", "onshore_wind"):
        gb_total = task1[tech]
        split, sco_share, n_share = wind_split(gb_total, tech, repd, es5_capacity_mw)
        rows.append((
            tech, split["NSCO"], split["SSCO"], split["RGB"],
            "step1-wind: NESO CP2030 data workbook ES5 (FF&R pathway) "
            "Scotland/rest share x REPD-northing N/S sub-split",
            f"Scotland share of GB total (ES5 FF&R) = {sco_share:.6f}; "
            f"within-Scotland north share (REPD-northing, "
            f"cf-gb2/gb3_cf_report.json) = {n_share}. "
            f"Stated convention, not a claim -- carry on every quote.",
        ))

    # --- Step 2: non-wind, 2024 zonal proportions scaled to Plan totals ---
    # ccgt: Task 1 folds ALL unabated gas (CCGT+OCGT) onto the 'ccgt' id
    # (no 2030 ocgt row). Stated convention: the 2024 zonal base for that
    # combined technology is therefore 2024 ccgt+ocgt CAPACITY COMBINED
    # per zone (not 'ccgt' alone), so RGB's 2024 OCGT siting is not silently
    # dropped from the base.
    z2024_gas = {
        zid: {"gas_combined": z2024[zid].get("ccgt", 0.0) + z2024[zid].get("ocgt", 0.0)}
        for zid in ("NSCO", "SSCO", "RGB")
    }
    split = proportion_split(task1["ccgt"], z2024_gas, "NSCO", "SSCO", "RGB", "gas_combined")
    rows.append((
        "ccgt", split["NSCO"], split["SSCO"], split["RGB"],
        "step2: 2024 zonal proportions (ccgt+ocgt combined, siting "
        "inertia) scaled to Plan total",
        "Task 1 ruling: the Plan's 35 GW unabated gas maps wholly to "
        "ccgt (no 2030 ocgt row); 2024 base is ccgt+ocgt combined by "
        "zone so the 2024 OCGT siting is not dropped.",
    ))

    for tech, note in (
        ("solar", "RGB-dominant, per the committed 2024 proportions."),
        ("nuclear", "NSCO absent in 2024 -> stays absent (Torness/SSCO, Heysham+Hartlepool+Sizewell B/RGB)."),
        ("biomass", "NSCO/SSCO absent in 2024 (Drax/Lynemouth/MGT all RGB) -> stay absent."),
        ("hydro", "All three zones present in 2024."),
    ):
        gb_total = task1[tech]
        split = proportion_split(gb_total, z2024, "NSCO", "SSCO", "RGB", tech)
        rows.append((
            tech, split["NSCO"], split["SSCO"], split["RGB"],
            "step2: 2024 zonal proportions (gb-2024-3zone.toml) scaled "
            "to Plan total (siting inertia)",
            note,
        ))

    for tech, base_key, note in (
        ("battery_power_gw", "battery_power_gw", "Power (GW); DESNZ Table 1 midpoint basis."),
        ("battery_energy_gwh", "battery_energy_gwh", "Energy (GWh); NESO ES1 FF&R workbook basis -- MIXED BASES with the power row above (Task 1 Sec.5); nsco_gw/ssco_gw/rgb_gw columns hold GWh here, not GW (same reuse-of-column convention as Task 1's cp2030_fleet.csv)."),
    ):
        gb_total = task1[tech]
        split = proportion_split(gb_total, z2024, "NSCO", "SSCO", "RGB", base_key)
        rows.append((
            tech, split["NSCO"], split["SSCO"], split["RGB"],
            "step2: 2024 zonal proportions (gb-2024-3zone.toml battery "
            "storage blocks) scaled to Plan total",
            note,
        ))

    # --- pumped_hydro: controller ruling, carried unchanged from 2024 ---
    for tech, base_key, unit in (
        ("pumped_hydro_power_gw", "pumped_hydro_power_gw", "GW"),
        ("pumped_hydro_energy_gwh", "pumped_hydro_energy_gwh", "GWh"),
    ):
        rows.append((
            tech,
            z2024["NSCO"].get(base_key, 0.0),
            z2024["SSCO"].get(base_key, 0.0),
            z2024["RGB"].get(base_key, 0.0),
            "controller ruling (task-2 brief): 2024 PHES fleet carried "
            "unchanged, no LDES build-out",
            f"Units {unit}. No 2030 PHES-only GB total exists (Task 1 "
            "Sec.5/8 -- LDES published only as an aggregate); today's "
            "2.83 GW PHES sits inside DESNZ's 4-6 GW LDES aggregate. "
            "Direction of bias: UP on constrained energy (less storage "
            "than the Plan's LDES range implies). Not checked against a "
            "Task 1 GB total -- none published.",
        ))

    # --- write ---
    OUT_CSV.parent.mkdir(parents=True, exist_ok=True)
    with open(OUT_CSV, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["technology", "nsco_gw", "ssco_gw", "rgb_gw", "convention_ref", "note"])
        for tech, nsco, ssco, rgb, conv, note in rows:
            w.writerow([tech, f"{nsco:.6f}", f"{ssco:.6f}", f"{rgb:.6f}", conv, note])

    # --- check: zonal sums reproduce Task 1 GB totals to 1e-9 ---
    ok = True
    for tech, nsco, ssco, rgb, _, _ in rows:
        gb_total = task1.get(tech)
        if gb_total is None:
            print(f"SKIP  {tech}: no Task 1 GB total to check against")
            continue
        total = nsco + ssco + rgb
        diff = abs(total - gb_total)
        status = "OK" if diff <= TOL else "MISMATCH"
        if status == "MISMATCH":
            ok = False
        print(f"{status:8s} {tech:24s} zonal_sum={total:.9f} gb_total={gb_total:.9f} diff={diff:.2e}")

    if not ok:
        print("FAIL: one or more zonal rows do not reproduce their Task 1 GB total to 1e-9", file=sys.stderr)
        return 1
    print(f"PASS: all checked rows reproduce their Task 1 GB total to <= {TOL:.0e}")
    print(f"Wrote {OUT_CSV}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
