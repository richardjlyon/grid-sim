#!/usr/bin/env python3
"""Hourly wind speed at 100 m at each wind site, 1985-2024, from the raw ERA5 cutout.

    extract_speeds.py <repo-root> <era5-dir-or-smb-path> <out-dir> [--smb]

The capacity-factor traces are made from these speeds by a turbine curve
(scripts/era5-cf/derive_cf.py). The raw cutout is 56 GB and lives on the
storage server; this keeps the one thing a turbine curve needs, about 25 MB,
so a fleet with a different curve can be built without the cutout
(second hostile review, F-12).

A site's speed is exactly what derive_cf.py uses: the mean of u100 and of v100
over the 3x3 ERA5 cells round the site, then their hypotenuse. Sites and boxes
are imported from derive_cf.py, so they cannot drift apart.

Writes <out-dir>/gb_sites_ws100_<year>.parquet: column `time` (UTC, hourly),
then one float64 column per site, `offshore.<name>` or `onshore.<name>`, m/s.

With --smb the second argument is a network folder (//host/share/.../era5) and
the user name and password are read from two lines on standard input; they
are held in memory only.
"""
import io
import sys
from pathlib import Path

import numpy as np
import pandas as pd


def main() -> None:
    repo, source, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    smb = "--smb" in sys.argv[4:]
    sys.path.insert(0, str(repo / "scripts" / "era5-cf"))
    import derive_cf as gb

    sites = [("offshore." + n, lat, lon) for n, lat, lon, _ in gb.OFFSHORE_CLUSTERS]
    sites += [("onshore." + n, lat, lon) for n, lat, lon, _ in gb.ONSHORE_REGIONS]
    half = gb.BOX_HALF_DEG

    if smb:
        import smbclient

        source = source.replace("/", "\\")
        user, password = sys.stdin.readline().strip(), sys.stdin.readline().strip()
        smbclient.register_session(source.lstrip("\\").split("\\")[0], username=user, password=password)

        def read(year: int, month: int) -> pd.DataFrame:
            path = f"{source}\\{year}\\era5_gb_{year}-{month:02d}.parquet"
            with smbclient.open_file(path, mode="rb") as f:
                return pd.read_parquet(io.BytesIO(f.read()), columns=["time", "latitude", "longitude", "u100", "v100"])
    else:

        def read(year: int, month: int) -> pd.DataFrame:
            return pd.read_parquet(
                Path(source) / str(year) / f"era5_gb_{year}-{month:02d}.parquet",
                columns=["time", "latitude", "longitude", "u100", "v100"],
            )

    out.mkdir(parents=True, exist_ok=True)
    for year in range(1985, 2025):
        target = out / f"gb_sites_ws100_{year}.parquet"
        if target.exists():
            continue
        months = []
        for month in range(1, 13):
            df = read(year, month)
            if df[["u100", "v100"]].isna().any().any():
                sys.exit(f"{year}-{month:02d}: NaNs in the cutout")
            cols = {}
            for name, lat, lon in sites:
                box = df.loc[
                    (df["latitude"] >= lat - half)
                    & (df["latitude"] <= lat + half)
                    & (df["longitude"] >= lon - half)
                    & (df["longitude"] <= lon + half)
                ]
                mean = box.groupby("time")[["u100", "v100"]].mean()
                cols[name] = np.hypot(mean["u100"], mean["v100"])
            months.append(pd.DataFrame(cols))
        table = pd.concat(months).sort_index()
        if len(table) != gb.hours_in_year(year):
            sys.exit(f"{year}: {len(table)} hours, expected {gb.hours_in_year(year)}")
        table = table.astype("float64").reset_index(names="time")
        tmp = target.with_suffix(".tmp")
        table.to_parquet(tmp, index=False)
        tmp.rename(target)
        print(f"{year}: {len(table)} hours x {len(sites)} sites", flush=True)


if __name__ == "__main__":
    main()
