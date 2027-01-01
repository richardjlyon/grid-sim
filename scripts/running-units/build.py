"""Size and loading of GB's synchronous units in 2024, from metered output.

Usage: python3 -I scripts/running-units/build.py DOWNLOAD_DIR

Fetches Elexon's unit register and every eighth day of 2024 of actual
generation per unit (dataset B1610), and prints, per fuel, the average size of
a unit (the most it gave) and its loading while running: energy generated as a
share of the size of whatever was on. These are the [running_units] of
data/reference/inertia-constants.toml. Units under 15 MW are left out, as NESO
leaves them out of its own inertia series. Pumped storage counts in both
directions.
"""

import collections
import concurrent.futures
import datetime
import json
import os
import sys
import urllib.parse
import urllib.request

API = "https://data.elexon.co.uk/bmrs/api/v1"
FUELS = ("CCGT", "OCGT", "NUCLEAR", "COAL", "BIOMASS", "PS", "NPSHYD")
LEAST_MW = 15

root = sys.argv[1]
os.makedirs(root, exist_ok=True)


def fetch(url, path):
    if not os.path.exists(path):
        with urllib.request.urlopen(url, timeout=120) as reply:
            data = reply.read()
        with open(path, "wb") as out:
            out.write(data)
    with open(path) as f:
        return json.load(f)


units = {
    u["elexonBmUnit"]: u["fuelType"]
    for u in fetch(f"{API}/reference/bmunits/all", f"{root}/units.json")
    if u["elexonBmUnit"] and u["fuelType"] in FUELS
}
ids = sorted(units)
days = [datetime.date(2024, 1, 1) + datetime.timedelta(8 * i) for i in range(46)]


def day_rows(day):
    rows = []
    for k in range(0, len(ids), 50):
        query = [
            ("settlementDateFrom", day),
            ("settlementDateTo", day),
            ("settlementPeriodFrom", 1),
            ("settlementPeriodTo", 50),
        ] + [("bmUnit", unit) for unit in ids[k : k + 50]]
        url = f"{API}/datasets/B1610/stream?{urllib.parse.urlencode(query)}"
        rows += fetch(url, f"{root}/{day}-{k}.json")
    return day, rows


output = collections.defaultdict(dict)
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    for day, rows in pool.map(day_rows, days):
        for r in rows:
            # MWh in a half-hour to MW.
            output[r["bmUnit"]][day, r["settlementPeriod"]] = 2 * r["quantity"]

totals = collections.defaultdict(lambda: [0, 0.0, 0.0, 0.0])
for unit, series in output.items():
    both_ways = units[unit] == "PS"
    running = [abs(v) if both_ways else v for v in series.values()]
    size = max(running)
    if size < LEAST_MW:
        continue
    on = [v for v in running if v > LEAST_MW]
    t = totals[units[unit]]
    t[0] += 1
    t[1] += size
    t[2] += sum(on)
    t[3] += size * len(on)
for fuel, (count, size, energy, on) in sorted(totals.items()):
    print(f"{fuel:8} {count:3} units  unit_mw {size / count:.0f}  loading {energy / on:.3f}")
