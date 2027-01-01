#!/usr/bin/env python3
"""Wind traces for the named pathways, lifted by wind SPEED, not by output.

    lift.py <repo-root> [--write]

A named pathway's wind fleet has a higher load factor than today's sites and
turbines give. Until 20 December 2026 the scenario multiplied today's output
by a factor and cut it off at 100% of nameplate (second hostile review, F-12):
a national fleet at exactly 100%, and a lull lifted as much as a gale.

Here every site's hourly wind speed (pack `wind-speed-sites`, made by
extract_speeds.py from the raw ERA5 cutout) is multiplied by ONE number per
pathway and technology, the speed lift, before the turbine curve of
scripts/era5-cf/derive_cf.py. The lift is solved over 1985-2024 so that the
fleet's load factor is the publisher's own (the targets are those of
scripts/pathway-supply/build.py). The storm cut-out stays at the true speed.
The curve's ceiling (95% of nameplate, less 10% losses) still holds, so no
fleet runs above 85.5%.

What a lift stands for: bigger rotors for the same generator, taller towers,
windier sites. What it does not change: where the sites are. A 2050 fleet is
still drawn at today's eighteen sites.

Checks, each a hard stop:
  1. with a lift of exactly 1 the speeds reproduce the present physical
     traces (cf-physical, cf-gb2-physical) to 1e-6 in every half-hour;
  2. each fleet's forty-year output is its publisher's to 0.1%;
  3. no half-hour is above 85.5% of nameplate.

Writes (with --write) data/packs/cf-pathway/<family>_<tech>_cf_<year>.parquet
and data/reference/pathway-wind-lift.json; then refresh
data/packs/cf-pathway.sha256.
"""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

YEARS = range(1985, 2025)
CEILING = 0.95 * 0.90
TECHS = {"offshore_wind": "offshore", "onshore_wind": "onshore"}
# family of traces -> (targets key in pathway-supply/build.py, scenario files)
GB_FAMILIES = {
    "ccc2035": "ccc-cb7-bp-2035",
    "ccc2050": "ccc-cb7-bp-2050",
    "fes2035": "fes2025-ee-2035",
    "fes2050": "fes2025-ee-2050",
    "cp2030": "cp2030",
}
THREE_ZONE_SCENARIO = "cp2030-3zone-plannedwire"


def module(path: Path, name: str):
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def half_hourly(hourly: np.ndarray) -> np.ndarray:
    """derive_cf.to_half_hourly for a wind year: the half past is the mean of
    the hours either side; the last half-hour holds the last hour."""
    out = np.empty(2 * len(hourly))
    out[0::2] = hourly
    out[1:-1:2] = 0.5 * (hourly[:-1] + hourly[1:])
    out[-1] = hourly[-1]
    return out


class Fleet:
    """The site speeds and the turbine curve of one technology."""

    def __init__(self, gb, speeds: dict[int, pd.DataFrame], tech: str):
        self.gb, self.speeds, self.tech = gb, speeds, tech
        if tech == "offshore":
            self.v0, self.s, self.pmax, self.hub = gb.OFF_V0, gb.OFF_S, gb.OFF_PMAX, 1.0
        else:
            self.v0, self.s, self.pmax, self.hub = gb.ON_V0, gb.ON_S, gb.ON_PMAX, gb.ONSHORE_HUB_FACTOR

    def trace(self, weights: dict[str, float], lift: float) -> np.ndarray:
        """Half-hourly load factor 1985-2024 of sites weighted by `weights`."""
        gb, total = self.gb, sum(weights.values())
        years = []
        for year in YEARS:
            fleet = 0.0
            for site, w in weights.items():
                ws = self.speeds[year][f"{self.tech}.{site}"].to_numpy(float) * self.hub
                cf = self.pmax * gb.WIND_LOSSES / (1.0 + np.exp(-(lift * ws - self.v0) / self.s))
                taper = np.clip((gb.CUTOUT_HI - ws) / (gb.CUTOUT_HI - gb.CUTOUT_LO), 0.0, 1.0)
                fleet = fleet + cf * taper * (w / total)
            years.append(half_hourly(fleet))
        return np.concatenate(years)


def record(root: Path, pack: str, stem: str) -> np.ndarray:
    return np.concatenate(
        [pd.read_parquet(root / f"data/packs/{pack}/{stem}_{y}.parquet")["cf"].to_numpy(float) for y in YEARS]
    )


def solve(output_twh, target_twh: float) -> float:
    """The lift at which output_twh(lift) is the target. Output rises with it."""
    lo, hi = 0.5, 2.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if output_twh(mid) < target_twh else (lo, mid)
    return round(hi, 6)


def shape(cf: np.ndarray) -> dict:
    return {
        "load_factor": round(float(cf.mean()), 5),
        "highest": round(float(cf.max()), 5),
        "share_of_half_hours_below_10pc": round(float((cf < 0.10).mean()), 5),
        "share_of_half_hours_above_80pc": round(float((cf > 0.80).mean()), 5),
    }


def main() -> None:
    root = Path(sys.argv[1])
    write = "--write" in sys.argv[2:]
    gb = module(root / "scripts/era5-cf/derive_cf.py", "derive_cf")
    zones3 = module(root / "scripts/era5-cf/derive_cf_gb3zone.py", "derive_cf_gb3zone")
    supply = module(root / "scripts/pathway-supply/build.py", "pathway_supply")
    speeds = {y: pd.read_parquet(root / f"data/packs/wind-speed-sites/gb_sites_ws100_{y}.parquet") for y in YEARS}
    clusters = {"offshore": gb.OFFSHORE_CLUSTERS, "onshore": gb.ONSHORE_REGIONS}
    fleets = {t: Fleet(gb, speeds, t) for t in clusters}
    national = {t: {n: w for n, _, _, w in c} for t, c in clusters.items()}

    def zone_weights(tech: str, zone: str) -> dict[str, float]:
        gw = national[tech]
        if zone == "rgb":
            return {n: w for n, w in gw.items() if n not in zones3.SCO_CLUSTERS[tech]}
        return {n: gw[n] * f for n, f in zones3.SUBZONES[tech][zone].items()}

    # Check 1: a lift of 1 is the present physical family.
    worst = 0.0
    for tech in clusters:
        pairs = [(national[tech], "cf-physical", f"gb_{tech}_cf")]
        pairs += [(zone_weights(tech, z), "cf-gb2-physical", f"{z}_{tech}_cf") for z in ("nsco", "ssco", "rgb")]
        for weights, pack, stem in pairs:
            gap = float(np.abs(fleets[tech].trace(weights, 1.0) - record(root, pack, stem)).max())
            print(f"check 1  {pack}/{stem}: largest difference {gap:.2e}")
            worst = max(worst, gap)
    if worst > 1e-6:
        sys.exit(f"check 1 FAILED: the speeds do not reproduce the physical traces ({worst:.2e} > 1e-6)")

    report, traces = {"ceiling": CEILING, "fleets": {}}, {}
    for family, key in GB_FAMILIES.items():
        for tech_id, tech in TECHS.items():
            twh, cap = supply.TARGETS[key][tech_id]
            lift = solve(lambda f: supply.annual_twh(cap * fleets[tech].trace(national[tech], f)), twh)
            cf = fleets[tech].trace(national[tech], lift)
            traces[f"{family}_gb_{tech}"] = cf
            report["fleets"][f"{family}_gb_{tech}"] = {
                "speed_lift": lift,
                "publisher_twh": round(twh, 3),
                "model_twh": round(supply.annual_twh(cap * cf), 3),
                **shape(cf),
                "before_this_fix": shape(
                    np.minimum(1.0, supply.solve_scale([(cap, record(root, "cf-physical", f"gb_{tech}_cf"))], twh)
                               * record(root, "cf-physical", f"gb_{tech}_cf"))
                ),
            }
    # Three zones: the scenario's own zonal capacities, NESO's load factor, one lift.
    scenario = supply.scenario(root, THREE_ZONE_SCENARIO)
    for tech_id, tech in TECHS.items():
        twh, cap = supply.TARGETS["cp2030"][tech_id]
        caps = {
            z["id"].lower(): e["capacity_gw"] for z in scenario["zones"] for e in z["fleet"] if e["technology"] == tech_id
        }
        target = twh / cap * sum(caps.values())
        weights = {z: zone_weights(tech, z) for z in caps}
        total = lambda f: sum(supply.annual_twh(c * fleets[tech].trace(weights[z], f)) for z, c in caps.items())
        lift = solve(total, target)
        for z in caps:
            traces[f"cp2030_{z}_{tech}"] = fleets[tech].trace(weights[z], lift)
            report["fleets"][f"cp2030_{z}_{tech}"] = {"speed_lift": lift, **shape(traces[f"cp2030_{z}_{tech}"])}
        report["fleets"][f"cp2030_3zone_{tech}"] = {
            "speed_lift": lift, "publisher_twh": round(target, 3), "model_twh": round(total(lift), 3)
        }

    # Checks 2 and 3.
    for name, row in report["fleets"].items():
        print(f"{name:<24} " + "  ".join(f"{k} {v}" for k, v in row.items() if k != "before_this_fix"))
        if "publisher_twh" in row and abs(row["model_twh"] / row["publisher_twh"] - 1.0) > 1e-3:
            sys.exit(f"check 2 FAILED: {name}")
    top = max(float(cf.max()) for cf in traces.values())
    if top > CEILING + 1e-9:
        sys.exit(f"check 3 FAILED: a fleet runs at {top:.4f} of nameplate")
    print(f"checks passed: largest difference at lift 1 {worst:.2e}; highest load factor {top:.4f}")
    if not write:
        return
    out = root / "data/packs/cf-pathway"
    out.mkdir(parents=True, exist_ok=True)
    index = pd.date_range("1985-01-01", "2024-12-31 23:30", freq="30min", tz="UTC", name="utc_start")
    like = pd.read_parquet(root / "data/packs/cf-physical/gb_offshore_cf_2024.parquet")
    for name, cf in traces.items():
        frame = pd.DataFrame({"cf": cf}, index=index.astype(like.index.dtype))
        for year in YEARS:
            frame[frame.index.year == year].to_parquet(out / f"{name}_cf_{year}.parquet")
    (root / "data/reference/pathway-wind-lift.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"written {len(traces) * len(YEARS)} files to {out}; refresh data/packs/cf-pathway.sha256")


if __name__ == "__main__":
    main()
