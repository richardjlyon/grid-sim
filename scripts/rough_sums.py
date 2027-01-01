#!/usr/bin/env python3
"""Check 2 of the publication gate: rough sums beside the headline numbers.

Plain numpy on the scenario files and data packs, sharing no code with the
engine. Each sum is deliberately cruder than the model and says how.

Usage: python scripts/rough_sums.py <repo-root>
"""

import sys
import tomllib
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(sys.argv[1])
PINS = tomllib.loads((ROOT / "grid-adequacy/tests/pins.toml").read_text())
YEARS = 40


def read(paths, column):
    paths = [paths] if isinstance(paths, str) else paths
    return np.concatenate([pd.read_parquet(ROOT / p)[column].to_numpy(float) for p in paths])


def load(name):
    return tomllib.loads((ROOT / f"scenarios/{name}.toml").read_text())


def weather(zone):
    total = 0.0
    for e in zone["fleet"]:
        if "capacity_factor_trace" in e:
            cf = read(e["capacity_factor_trace"], "cf")
            total = total + e["capacity_gw"] * np.minimum(1.0, e.get("capacity_factor_scale", 1.0) * cf)
    return total


def firm(zone, skip=()):
    total = 0.0
    for e in zone["fleet"]:
        if "capacity_factor_trace" in e or e["technology"] in skip:
            continue
        a = e.get("availability", {"flat": 1.0})
        # January to March and October to December, when shortfalls happen.
        winter = [0, 1, 2, 9, 10, 11]
        total += e["capacity_gw"] * (a["flat"] if "flat" in a else np.mean([a["monthly"][m] for m in winter]))
    return total


def row(name, rough, model, note):
    gap = 100 * (rough / model - 1)
    flag = "" if abs(gap) <= 20 else " **over 20%: explain**"
    print(f"| {name} | {rough:.4g} | {model:.4g} | {gap:+.0f}%{flag} | {note} |")


print("| Number | Rough sum | Model | Gap | What the rough sum leaves out |\n|---|---|---|---|---|")

# 1. Deep backup: record peak less everything else at full power, no wind.
zone = load("ccc-cb7-bp-2050-40y-heated")["zones"][0]
peak = PINS["ccc2050_40y.heated.record_peak_gw"]
others = firm(zone, ("low_carbon_dispatchable",)) + sum(s["power_gw"] for s in zone["storage"])
row("CCC 2050 backup, GW", peak - others, PINS["ccc2050_backup.rule_based_gw"],
    "all wind, so it should come out higher")

# 2. Royal Society stores: deepest drawdown of one running balance, with the
#    whole round-trip loss taken on charging (the engine splits it).
for name, key in (("royal-society-37y-lean", "rs37y_lean"), ("royal-society-37y-mid", "rs37y_mid"),
                  ("royal-society-37y", "rs37y")):
    zone = load(name)["zones"][0]
    d = zone["demand"]
    balance = weather(zone) - read(d["base_profile"], d.get("column", "underlying_demand")) / 1000 * d["annual_scale"] - d.get("extra_demand_gw", 0.0)
    store = zone["storage"][0]
    leg = np.sqrt(store["round_trip_efficiency"])
    flow = 0.5 * np.where(balance > 0, np.minimum(balance, store["power_gw"]) * leg, balance / leg)
    level = np.cumsum(flow)
    # A store that is refilled can never sit above zero: the deepest fall
    # from the running maximum is the size needed.
    need = float((np.maximum.accumulate(level) - level).max()) / 1000
    row(f"{key} store, TWh", need, PINS[f"{key}.store_gwh"] / 1000, "nothing but spilled surplus: should agree")

# 3. One-year pathways: positive shortfall before any storage.
for name in ("ccc-cb7-bp-2050", "fes2025-ee-2035", "fes2025-ee-2050"):
    zone = load(name)["zones"][0]
    d = zone["demand"]
    demand = read(d["base_profile"], d.get("column", "underlying_demand")) / 1000 * d["annual_scale"] + d.get("extra_demand_gw", 0.0)
    gap = demand - weather(zone) - firm(zone)
    short = 0.5 * np.maximum(gap, 0).sum() / 1000
    stores = sum(PINS[f"stage7.{name}.{s}_discharge_gwh"] for s in ("battery", "pumped")) / 1000
    row(f"{name} unserved, TWh", max(short - stores, 1e-3), PINS[f"stage7.{name}.unserved_gwh"] / 1000,
        "shortfall before storage, less all energy the stores delivered")
