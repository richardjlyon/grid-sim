#!/usr/bin/env python3
"""Outturn for 2022 and 2023: the years the model was not calibrated on
(validation-skill-gates, inertia-level).

    python -I build.py <repo-root> <download-dir>

Downloads what is missing from <download-dir> (Elexon FUELHH by month; NESO
system inertia; DESNZ Energy Trends 6.1) and writes

    data/packs/held-out/{demand,generation_by_fuel,inertia_outturn}_<year>.parquet
    data/reference/held-out-years.toml

Nothing here touches the weather model: its traces (data/packs/cf) and their
calibration come from 2024 alone. Plant that does not follow the weather runs
at its observed output, exactly as in the 2024 reference scenario.
"""

import json
import sys
import urllib.request
from calendar import monthrange
from pathlib import Path

import openpyxl
import pandas as pd

FUELHH = "https://data.elexon.co.uk/bmrs/api/v1/datasets/FUELHH/stream"
INERTIA = "https://api.neso.energy/dataset/8f3cd0ce-6636-469e-b582-55eadfeaa1d9/resource/{}/download/inertia.csv"
INERTIA_FILES = {
    "2021-2022": "55161fb4-1396-46e2-9250-2e2b9df904bf",
    "2022-2023": "b42a4fe0-32e4-47ed-9697-5fe101b75970",
    "2023-2024": "5bd6ec4d-a2df-4c94-9b27-fdf8cf04d7dd",
}
ET61 = "https://assets.publishing.service.gov.uk/media/6b21779a1be320b21c290e79/ET_6.1_DEC_26.xlsx"
YEARS = (2022, 2023)
# The 2024 reference scenario's capacities, GW.
REFERENCE = {"offshore_wind": 14.7, "onshore_wind": 14.4}


def fetch(url, out):
    if not out.exists():
        print("fetching", url)
        with urllib.request.urlopen(url, timeout=300) as r:
            out.write_bytes(r.read())


def utc(dates, periods, fmt):
    """Settlement day and period to the UTC start of the half-hour."""
    midnight = pd.to_datetime(dates, format=fmt).dt.tz_localize("Europe/London")
    return midnight.dt.tz_convert("UTC") + pd.to_timedelta((periods - 1) * 30, unit="min")


def generation(raw):
    records = []
    for path in sorted(raw.glob("fuelhh_*.json")):
        records += json.loads(path.read_text())
    df = pd.DataFrame.from_records(records)
    df["utc_start"] = pd.to_datetime(df["startTime"], utc=True)
    df = df.sort_values("publishTime").drop_duplicates(["utc_start", "fuelType"], keep="last")
    wide = df.pivot(index="utc_start", columns="fuelType", values="generation")
    wide.columns = [c.lower() for c in wide.columns]
    for link in ("intgrnl", "intvkl", "intelec", "intnsl"):  # not yet built for part of the time
        wide[link] = wide[link].fillna(0) if link in wide else 0.0
    return wide.astype(float)


def whole_year(df, year, what):
    index = pd.date_range(f"{year}-01-01", f"{year}-12-31 23:30", freq="30min", tz="UTC", name="utc_start")
    df = df.reindex(index)
    gaps = int(df.isna().any(axis=1).sum())
    print(f"{what} {year}: {gaps} half-hours filled from their neighbours")
    assert gaps < 100, f"{what} {year}: too many gaps"
    return df.interpolate().bfill()


def wind_capacity(path):
    """GB wind at the end of each year, MW (UK less Northern Ireland)."""
    book = openpyxl.load_workbook(path, read_only=True, data_only=True)

    def table(sheet):
        rows = list(book[sheet].iter_rows(values_only=True))
        header = ["".join(str(c).split()) for c in rows[6]]
        found = {}
        for row in rows[7:10]:
            kind = "onshore_wind" if row[0].startswith("Onshore") else "offshore_wind"
            for year in (*YEARS, 2024):
                found[kind, year] = found.get((kind, year), 0) + row[header.index(f"{year}4thquarter")]
        return found

    uk, ni = table("Quarter"), table("Northern Ireland - Quarter")
    return {key: uk[key] - ni[key] for key in uk}


def main():
    repo, raw = Path(sys.argv[1]), Path(sys.argv[2])
    raw.mkdir(parents=True, exist_ok=True)
    spans = [("2021-12-31", "2021-12-31"), ("2024-01-01", "2024-01-01")] + [
        (f"{y}-{m:02d}-01", f"{y}-{m:02d}-{monthrange(y, m)[1]}") for y in YEARS for m in range(1, 13)
    ]
    for start, end in spans:
        fetch(f"{FUELHH}?settlementDateFrom={start}&settlementDateTo={end}", raw / f"fuelhh_{start}.json")
    for name, key in INERTIA_FILES.items():
        fetch(INERTIA.format(key), raw / f"inertia_{name}.csv")
    fetch(ET61, raw / "et61.xlsx")

    out = repo / "data/packs/held-out"
    out.mkdir(parents=True, exist_ok=True)
    gen = generation(raw)
    inertia = pd.concat(pd.read_csv(raw / f"inertia_{n}.csv") for n in INERTIA_FILES)
    inertia["utc_start"] = utc(inertia["Settlement Date"], inertia["Settlement Period"], "%Y-%m-%d")
    inertia = inertia.drop_duplicates("utc_start").set_index("utc_start")
    inertia = inertia[["Outturn Inertia", "Market Provided Inertia"]].astype(float)
    inertia.columns = ["outturn_inertia_gva_s", "market_provided_inertia_gva_s"]
    wind = wind_capacity(raw / "et61.xlsx")

    lines = [
        "# The 2022 and 2023 fleets, for runs on years the model was not calibrated on.",
        "# Written by scripts/held-out-years/build.py; sources in data/PROVENANCE.md.",
        "# Wind: the 2024 reference capacity times the change in end-of-year GB capacity",
        "# (DESNZ Energy Trends 6.1). Solar: NESO's end-of-year embedded capacity.",
        "# Availability: observed output over capacity, as the 2024 reference has it.",
        'schema = "held-out-years-v1"',
    ]
    for year in YEARS:
        d = pd.read_csv(repo / f"data/packs/neso-demand/raw/demanddata_{year}.csv")
        day = d["SETTLEMENT_DATE"].str.title()
        d["utc_start"] = utc(day, d["SETTLEMENT_PERIOD"], "%d-%b-%Y" if len(day[0]) > 9 else "%d-%b-%y")
        d = d.drop(columns=["SETTLEMENT_DATE", "SETTLEMENT_PERIOD"]).set_index("utc_start").astype(float)
        d.columns = [c.lower() for c in d.columns]
        d["underlying_demand"] = d["nd"] + d["embedded_wind_generation"] + d["embedded_solar_generation"]
        d = whole_year(d, year, "demand")
        g = whole_year(gen, year, "generation")
        i = whole_year(inertia, year, "inertia")
        for name, frame in (("demand", d), ("generation_by_fuel", g), ("inertia_outturn", i)):
            frame.to_parquet(out / f"{name}_{year}.parquet")
        month = g.index.month
        hours = pd.Series(0.5, index=g.index).groupby(month).sum()
        # Station load: supply less demand (the 2024 reference's extra_demand_gw).
        interconnectors = [c for c in g if c.startswith("int")]
        supply = g.drop(columns=interconnectors).sum(axis=1) + g[interconnectors].sum(axis=1)
        lines += [
            "",
            f"[{year}]",
            f"offshore_wind_gw = {REFERENCE['offshore_wind'] * wind['offshore_wind', year] / wind['offshore_wind', 2024]:.2f}",
            f"onshore_wind_gw = {REFERENCE['onshore_wind'] * wind['onshore_wind', year] / wind['onshore_wind', 2024]:.2f}",
            f"solar_gw = {d['embedded_solar_capacity'].iloc[-1] / 1e3:.2f}",
            f"station_load_gw = {(supply - d['nd']).mean() / 1e3:.3f}",
        ]
        for fuel in ("nuclear", "biomass", "coal", "npshyd"):
            monthly = (g[fuel].clip(lower=0) * 0.5 / 1e3).groupby(month).sum() / hours
            lines.append(f"{'hydro' if fuel == 'npshyd' else fuel}_monthly_gw = {[round(v, 3) for v in monthly]}")
    (repo / "data/reference/held-out-years.toml").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
