#!/usr/bin/env python3
"""Solve the solar multipliers of the published-pathway scenarios, and build
the Clean Power 2030 trade pack (`pathway-supply-basis`).

# 1. Multipliers

A scenario that carries a publisher's name should produce the publisher's
energy. The traces model today's sites and panels, so each SOLAR entry
carries `capacity_factor_scale` k, and the engine uses k x cf (and refuses a
k that takes any period above nameplate). Wind used the same multiplier
until 20 December 2026; it now reaches its publisher's load factor by a lift
of the wind speed (scripts/pathway-wind/lift.py; second hostile review, F-12).
k is solved so that the mean over the whole 1985-2024 record equals the
publisher's own load factor:

    load factor = (annual output + stated curtailment) / capacity / 8766 h

The publishers state an average weather year, so the mean is taken over the
record and never over the single year a scenario happens to run. Hours that k
would push past nameplate stay at nameplate.

The three-zone CP2030 scenarios share one k per technology, solved on the
capacity-weighted sum of their zones, so the zones keep their differences.

# 2. CP2030 trade

NESO's 2030 pathway has 21.6 TWh of imports and 57.6 TWh of exports. The
scenarios used 2024's observed flows (33 TWh of net imports), which has the
wrong sign. No half-hourly 2030 trade series is published, so this is a RULE,
not data:

    net imports(t) = clip(a x (residual(t) - r0), -12.45 GW, +12.45 GW)
    residual       = demand - wind - solar - nuclear - other must-take

12.45 GW is NESO's 2030 interconnector capacity. The two free numbers, a and
r0, are solved so that the 40-year means are exactly NESO's imports and NESO's
exports. GB exports when it has spare wind and imports when it is short.

Bias: it assumes neighbours can always take or supply the power, whatever
their own weather. That is FAVOURABLE to the pathway on both curtailment and
unserved energy.

Check that was not fitted: curtailment before storage comes out at about
NESO's own (28.2 TWh); run the script to see it.

Usage: python build.py <repo-root> [--write]
"""

import sys
import tomllib
from pathlib import Path

import numpy as np
import pandas as pd

YEARS = range(1985, 2025)
HOURS_PER_YEAR = 8766.0
TECHS = {"offshore_wind": "offshore", "onshore_wind": "onshore", "solar": "solar"}

# Publisher's annual output plus stated curtailment, TWh, and capacity, GW.
# Sources: CCC CB7 charts workbook v2, sheet 7.5.3; FES 2025 ES1 v006
# (Electric Engagement); Clean Power 2030 data workbook, sheet ES1 (Further
# Flex and Renewables, 2030). Same figures as publisher_reconciliation.rs.
TARGETS = {
    "ccc-cb7-bp-2035": {"offshore_wind": (260.31, 70.0), "onshore_wind": (73.39, 28.89), "solar": (60.59, 70.01)},
    "ccc-cb7-bp-2050": {"offshore_wind": (509.34, 125.0), "onshore_wind": (107.42, 37.41), "solar": (92.59, 106.4)},
    "fes2025-ee-2035": {"offshore_wind": (267.388 + 2.048, 67.5195), "onshore_wind": (82.416 + 12.342, 38.5758), "solar": (50.393 + 13.042, 62.058)},
    "fes2025-ee-2050": {"offshore_wind": (368.622 + 20.090, 96.3654), "onshore_wind": (105.753 + 21.564, 50.7156), "solar": (89.262 + 14.281, 100.9131)},
    "cp2030": {"offshore_wind": (186.665 + 10.801, 50.64909), "onshore_wind": (57.758 + 12.441, 27.32637), "solar": (44.691 + 4.979, 47.35398)},
}
NESO_IMPORTS_TWH = 21.59639
NESO_EXPORTS_TWH = 57.6063
INTERCONNECTOR_GW = 12.45
# NESO 2030 interconnectors include Moyle at 0.5 GW, the only one landing in
# Scotland (gb-2024-3zone.toml, convention on external links).
MOYLE_SHARE = 0.5 / INTERCONNECTOR_GW


def record(root: Path, pack: str, stem: str, column: str) -> np.ndarray:
    return np.concatenate(
        [pd.read_parquet(root / f"data/packs/{pack}/{stem}_{y}.parquet")[column].to_numpy(float) for y in YEARS]
    )


def annual_twh(gw: np.ndarray) -> float:
    return float(gw.sum() * 0.5 / 1000.0 / (len(gw) / (365.25 * 48)))


def solve_scale(parts: list[tuple[float, np.ndarray]], twh: float) -> float:
    lo, hi = 0.1, 10.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        got = sum(annual_twh(c * np.minimum(1.0, mid * cf)) for c, cf in parts)
        lo, hi = (mid, hi) if got < twh else (lo, mid)
    return round(hi, 6)


def scenario(root: Path, name: str) -> dict:
    return tomllib.loads((root / f"scenarios/{name}.toml").read_text())


def scales(root: Path) -> dict[str, dict[str, float]]:
    gb = {t: record(root, "cf-physical", f"gb_{s}_cf", "cf") for t, s in TECHS.items()}
    out = {}
    for name, targets in TARGETS.items():
        out[name] = {}
        for tech, (twh, cap) in targets.items():
            out[name][tech] = solve_scale([(cap, gb[tech])], twh)
    # Three zones: the scenario's own zonal capacities, NESO's load factor.
    zones = scenario(root, "cp2030-3zone-plannedwire")["zones"]
    out["cp2030-3zone"] = {}
    for tech, (twh, cap) in TARGETS["cp2030"].items():
        parts = []
        for zone in zones:
            for entry in zone["fleet"]:
                if entry["technology"] == tech:
                    stem = f"{zone['id'].lower()}_{TECHS[tech]}_cf"
                    parts.append((entry["capacity_gw"], record(root, "cf-gb2-physical", stem, "cf")))
        total = sum(c for c, _ in parts)
        out["cp2030-3zone"][tech] = solve_scale(parts, twh / cap * total)
    return out


def residual(root: Path, name: str) -> np.ndarray:
    """Residual demand of the single-zone CP2030 scenario, GW, as it stands."""
    zone = scenario(root, name)["zones"][0]
    read = lambda paths, col: np.concatenate([pd.read_parquet(root / p)[col].to_numpy(float) for p in paths])
    d = zone["demand"]
    load = read(d["base_profile"], d["column"]) / 1000.0 * d["annual_scale"] + d["extra_demand_gw"]
    month = pd.date_range("1985-01-01", "2024-12-31 23:30", freq="30min", tz="UTC").month.to_numpy() - 1
    for entry in zone["fleet"]:
        if "capacity_factor_trace" in entry:
            cf = np.minimum(1.0, entry.get("capacity_factor_scale", 1.0) * read(entry["capacity_factor_trace"], "cf"))
            load = load - entry["capacity_gw"] * cf
        elif entry["technology"] == "nuclear":
            a = entry["availability"]
            load = load - entry["capacity_gw"] * (np.array(a["monthly"])[month] if "monthly" in a else a["flat"])
    for supply in zone["exogenous_supply"]:
        if not supply.get("imports"):
            for col in supply["columns"]:
                load = load - read(supply["path"], col) / 1000.0 * supply.get("scale", 1.0)
    return load


def solve_trade(res: np.ndarray) -> tuple[float, float, np.ndarray]:
    """a and r0 by nested bisection: r0 sets the net, a sets the volume."""
    cap = INTERCONNECTOR_GW

    def at(a: float) -> tuple[float, np.ndarray]:
        lo, hi = res.min() - 50.0, res.max() + 50.0
        for _ in range(70):
            r0 = 0.5 * (lo + hi)
            net = np.clip(a * (res - r0), -cap, cap)
            lo, hi = (r0, hi) if annual_twh(net) > NESO_IMPORTS_TWH - NESO_EXPORTS_TWH else (lo, r0)
        return r0, net

    lo, hi = 1e-3, 50.0
    for _ in range(50):
        a = 0.5 * (lo + hi)
        r0, net = at(a)
        lo, hi = (a, hi) if annual_twh(np.maximum(net, 0.0)) < NESO_IMPORTS_TWH else (lo, a)
    return a, r0, net


def main() -> None:
    root = Path(sys.argv[1])
    write = "--write" in sys.argv[2:]
    # Solar only. Wind reaches its publisher's load factor by a lift of the
    # wind speed (scripts/pathway-wind/lift.py; second hostile review, F-12).
    for name, by_tech in scales(root).items():
        print(f"{name:<18} solar          capacity_factor_scale = {by_tech['solar']}")
    res = residual(root, "cp2030-gb-copperplate")
    a, r0, net = solve_trade(res)
    print(f"trade: a = {a:.6f}, r0 = {r0:.6f} GW")
    print(f"  imports {annual_twh(np.maximum(net, 0)):.3f} TWh, exports {annual_twh(np.maximum(-net, 0)):.3f} TWh")
    print(f"  curtailment before storage {annual_twh(np.maximum(net - res, 0)):.2f} TWh (NESO states 28.22 after storage)")
    if not write:
        return
    out = root / "data/packs/cp2030-trade"
    out.mkdir(parents=True, exist_ok=True)
    index = pd.date_range("1985-01-01", "2024-12-31 23:30", freq="30min", tz="UTC", name="utc_start", unit="us")
    frame = pd.DataFrame(
        {"moyle": net * 1000.0 * MOYLE_SHARE, "england_wales": net * 1000.0 * (1.0 - MOYLE_SHARE)}, index=index
    )
    for year in YEARS:
        frame[frame.index.year == year].to_parquet(out / f"trade_{year}.parquet")
    print(f"written {len(YEARS)} files to {out}; refresh data/packs/cp2030-trade.sha256")


if __name__ == "__main__":
    main()
