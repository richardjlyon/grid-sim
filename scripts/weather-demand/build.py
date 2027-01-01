#!/usr/bin/env python3
"""Build weather-responsive demand for 1985-2024 (`weather-responsive-demand`).

The old `demand-tiled` pack copies 2024 into every year by date, so the
coldest day on record got an ordinary January's demand. This one adds what
each year's own temperature would have done to it.

Fit, on NESO half-hourly demand for eight years (2015-2019 and 2022-2024;
2020 and 2021 are left out for the pandemic), demand being national demand
plus NESO's embedded wind and solar estimates (the D3 convention):

    demand / year mean = season (3 harmonics) + day type (weekday, bank
                         holiday, Christmas) + heating x HDD + cooling x CDD

fitted separately for each half-hour of the day. HDD and CDD are degrees
below 12 C and above 17 C of a four-day weighted temperature (40% today,
30, 20 and 10% the days before). Base temperatures and weights were chosen
by the smallest error on years left out of the fit.

Output, per year, MW, in `data/packs/demand-weather/demand_<YEAR>.parquet`:

- `underlying_demand`: the observed demand of a matching 2024 day, plus the
  fitted difference between the two days (temperature, season, day type).
  For 2024 it IS the observed demand.
- `without_heating`: the same with 2024's fitted heating response removed and
  none added back. The base for a scenario that adds its own heat overlay,
  so that 2024's electric heating is not counted twice.

Which 2024 day (second hostile review, F-11; before 20 December 2026 it was
the same calendar date, which laid 2024's weekdays onto every year): each
year keeps its own calendar. An ordinary day takes the nearest ordinary 2024
day with the same weekday, at most a few days away; a bank holiday takes the
same bank holiday; 24 December to 2 January take the same date. Whatever
still differs between the two days is added from the fit.

Limits: the response is today's, about 0.4 GW per degree; it removes ALL
temperature-driven load, shops and offices included, not only homes; the
day-to-day scatter around the fit is 2024's own, re-used in every year.

Usage: python build.py <repo-root>      (needs data/packs/neso-demand/raw)
"""

import json
import sys
import warnings
from datetime import date, timedelta
from pathlib import Path

import numpy as np
import pandas as pd

warnings.filterwarnings("ignore")
FIT_YEARS = [2015, 2016, 2017, 2018, 2019, 2022, 2023, 2024]
LAGS = [0.4, 0.3, 0.2, 0.1]
HEAT_BASE, COOL_BASE = 12.0, 17.0
YEARS = range(1985, 2025)
WEEKDAY_COLUMNS = slice(7, 13)  # Tuesday to Sunday in `design`


def easter(y: int) -> date:
    a, b, c = y % 19, y // 100, y % 100
    d, e = divmod(b, 4)
    g = (b - (b + 8) // 25 + 1) // 3
    h = (19 * a + b - d - g + 15) % 30
    i, k = divmod(c, 4)
    m = (32 + 2 * e + 2 * i - h - k) % 7
    n = (a + 11 * h + 22 * m) // 451
    month, day = divmod(h + m - 7 * n + 114, 31)
    return date(y, month, day + 1)


def bank_holidays(y: int) -> set[date]:
    def monday(month: int, first: bool) -> date:
        days = [date(y, month, d) for d in (range(1, 8) if first else range(25, 32))]
        return next(d for d in days if d.weekday() == 0)

    e = easter(y)
    return {e - timedelta(2), e + timedelta(1), monday(5, True), monday(5, False), monday(8, False)}


HOLIDAY_NAMES = ["good_friday", "easter_monday", "early_may", "late_may", "august"]


def named_holidays(y: int) -> dict[date, str]:
    """The five movable bank holidays of a year, by name (same rule as `bank_holidays`)."""
    def monday(month: int, first: bool) -> date:
        days = [date(y, month, d) for d in (range(1, 8) if first else range(25, 32))]
        return next(d for d in days if d.weekday() == 0)

    e = easter(y)
    dates = [e - timedelta(2), e + timedelta(1), monday(5, True), monday(5, False), monday(8, False)]
    return dict(zip(dates, HOLIDAY_NAMES))


def dated_special(d: date) -> bool:
    """24 December to 2 January: the days the fit treats by date."""
    return (d.month == 12 and d.day >= 24) or (d.month == 1 and d.day <= 2)


def matching_2024_days(days: pd.DatetimeIndex) -> np.ndarray:
    """For each day, the row (0..365) of the 2024 day whose observed demand it starts from."""
    days24 = [date(2024, 1, 1) + timedelta(i) for i in range(366)]
    position = {(d.month, d.day): i for i, d in enumerate(days24)}
    holiday24 = named_holidays(2024)
    by_name = {name: position[(d.month, d.day)] for d, name in holiday24.items()}
    ordinary24 = [not dated_special(d) and d not in holiday24 for d in days24]
    rows = []
    for stamp in days:
        d = stamp.date()
        if dated_special(d):
            rows.append(position[(d.month, d.day)])
            continue
        name = named_holidays(d.year).get(d)
        if name is not None:
            rows.append(by_name[name])
            continue
        here = position[(d.month, d.day)]
        for step in sorted(range(-13, 14), key=lambda k: (abs(k), k)):
            j = here + step
            if 0 <= j < 366 and ordinary24[j] and days24[j].weekday() == d.weekday():
                rows.append(j)
                break
        else:
            sys.exit(f"no matching 2024 day for {d}")
    return np.array(rows)


def degree_days(daily: pd.Series, days: pd.DatetimeIndex) -> tuple[np.ndarray, np.ndarray]:
    felt = sum(w * daily.shift(i) for i, w in enumerate(LAGS)).bfill()[days].to_numpy()
    return np.maximum(HEAT_BASE - felt, 0.0), np.maximum(felt - COOL_BASE, 0.0)


def design(days: pd.DatetimeIndex, daily: pd.Series) -> np.ndarray:
    angle = (days.day_of_year.to_numpy() - 1) / 365.25 * 2 * np.pi
    cols = [np.ones(len(days))]
    for k in (1, 2, 3):
        cols += [np.sin(k * angle), np.cos(k * angle)]
    weekday = days.day_of_week.to_numpy()
    cols += [(weekday == j).astype(float) for j in range(1, 7)]
    holidays = set().union(*(bank_holidays(y) for y in set(days.year)))
    cols.append(np.array([float(d.date() in holidays) for d in days]))
    md = [(d.month, d.day) for d in days]
    cols.append(np.array([float(x == (12, 25)) for x in md]))
    cols.append(np.array([float(x in {(12, 24), (12, 26), (1, 1)}) for x in md]))
    cols.append(np.array([float((x[0] == 12 and x[1] >= 27) or x == (1, 2)) for x in md]))
    cols += list(degree_days(daily, days))
    return np.column_stack(cols)


def observed(root: Path) -> pd.Series:
    parts = []
    for y in FIT_YEARS:
        d = pd.read_csv(root / f"data/packs/neso-demand/raw/demanddata_{y}.csv")
        # Settlement periods count 46 or 50 on clock-change days, so the file
        # in order is an unbroken half-hourly UTC series.
        index = pd.date_range(f"{y}-01-01", periods=len(d), freq="30min", tz="UTC")
        parts.append(pd.Series((d.ND + d.EMBEDDED_WIND_GENERATION + d.EMBEDDED_SOLAR_GENERATION).to_numpy(float), index=index))
    return pd.concat(parts)


def main() -> None:
    root = Path(sys.argv[1])
    daily = pd.read_parquet(root / "data/weather/gb_t2m_pop.parquet")["t2m_pop"].resample("D").mean()
    demand = observed(root)
    days = demand.index[::48].normalize()
    year = days.year.to_numpy()
    level = demand.groupby(demand.index.year).mean()
    shape = demand.to_numpy().reshape(-1, 48) / level[year].to_numpy()[:, None]
    x = design(days, daily)

    # Error on each year when it is left out, with that year's mean level
    # given: what is tested is the shape and the temperature response.
    # The year's own mean error is NOT taken away (R3-M13): a held-out year
    # whose demand the fit gets wrong across the whole year shows it. Beside
    # it, the error on the year's ten highest-demand days, as a share of
    # each day's own observed demand: fitted minus observed, so a negative
    # figure is a fit that comes out low on the days that matter most.
    errors, top_by_year = [], {}
    for y in FIT_YEARS:
        held = year == y
        beta = np.linalg.lstsq(x[~held], shape[~held], rcond=None)[0]
        observed_day = shape[held].mean(axis=1)
        e = (x[held] @ beta).mean(axis=1) - observed_day
        errors.append(e)
        top = np.argsort(observed_day)[-10:]
        top_by_year[y] = 100 * e[top] / observed_day[top]
    errors = 100 * np.concatenate(errors)
    top_pooled = np.concatenate(list(top_by_year.values()))
    winter = np.isin(days.month, (12, 1, 2))
    beta = np.linalg.lstsq(x, shape, rcond=None)[0]
    heat, cool = beta[-2] * level[2024], beta[-1] * level[2024]

    base = pd.read_parquet(root / "data/packs/2024/processed/demand_2024.parquet")["underlying_demand"]
    days24 = pd.date_range("2024-01-01", "2024-12-31", freq="D", tz="UTC")
    hdd24, cdd24 = degree_days(daily, days24)
    table24 = base.to_numpy(float).reshape(366, 48)
    x24 = design(days24, daily)
    weather = np.zeros(x24.shape[1], dtype=bool)
    weather[-2:] = True  # the heating and cooling columns, handled by name below
    peak_days = []
    out = root / "data/packs/demand-weather"
    out.mkdir(parents=True, exist_ok=True)
    means, correlation = {"underlying_demand": [], "without_heating": []}, {}
    for y in YEARS:
        d = pd.date_range(f"{y}-01-01", f"{y}-12-31", freq="D", tz="UTC")
        row = matching_2024_days(d)
        hdd, cdd = degree_days(daily, d)
        # Season and day type: what the fit says differs between each day and
        # its 2024 day. Zero where the two are the same kind of day at the same
        # point of the year, and exactly zero for 2024 itself.
        difference = design(d, daily) - x24[row]
        # A day copied by date (24 December to 2 January) is the same day of
        # the year in 2024, and its own date effect is in the fit: the
        # weekday difference must not be added as well (R3-M13). Doing so
        # counted a Sunday 1 January twice and gave minima of 13.4 GW against
        # 17.2 GW in the one year observed.
        dated = np.array([dated_special(day.date()) for day in d])
        difference[dated, WEEKDAY_COLUMNS] = 0.0
        other = (difference[:, ~weather] @ beta[~weather]) * level[2024]
        bare = table24[row] - np.outer(hdd24[row], heat) + np.outer(cdd - cdd24[row], cool) + other
        full = bare + np.outer(hdd, heat)
        peak_days.append(d[int(full.max(axis=1).argmax())].strftime("%m-%d"))
        frame = pd.DataFrame(
            {"underlying_demand": np.rint(full).astype("int64").ravel(), "without_heating": np.rint(bare).astype("int64").ravel()},
            index=pd.date_range(f"{y}-01-01", periods=len(d) * 48, freq="30min", tz="UTC", name="utc_start", unit="us"),
        )
        if y == 2024 and not (frame["underlying_demand"].to_numpy() == base.to_numpy()).all():
            sys.exit("2024 must be the observed demand")
        frame.to_parquet(out / f"demand_{y}.parquet")
        for c in means:
            means[c].append(frame[c].to_numpy())
        w = np.isin(d.month, (12, 1, 2)) & (d.day_of_week.to_numpy() < 5)
        correlation[y] = float(np.corrcoef(full.mean(axis=1)[w], daily[d].to_numpy()[w])[0, 1])
    tiled = np.concatenate([pd.read_parquet(root / f"data/packs/demand-tiled/demand_{y}.parquet")["underlying_demand"] for y in YEARS]).mean()
    everything = np.concatenate(means["underlying_demand"]).reshape(-1, 48).mean(axis=1)
    all_days = pd.date_range("1985-01-01", "2024-12-31", freq="D")
    coldest = int(np.flatnonzero(all_days == pd.Timestamp("1987-01-12"))[0])
    coldest_rank = int((everything > everything[coldest]).sum()) + 1
    report = {
        "fit_years": FIT_YEARS,
        "calendar": "each year's own; an ordinary day starts from the nearest ordinary 2024 day with the same weekday",
        "rank_of_12_january_1987_by_daily_demand": coldest_rank,
        "most_common_peak_day": max(sorted(set(peak_days)), key=peak_days.count),
        "years_peaking_on_it": peak_days.count(max(sorted(set(peak_days)), key=peak_days.count)),
        "held_out_error_note": "each year left out in turn, its mean level given; daily mean demand; fitted minus observed; the year's own mean error is not taken away; percentages of the year's mean demand, except the ten-highest-days figures, which are percentages of each day's own observed demand",
        "held_out_daily_error_pct_rms_mean_kept": round(float(np.sqrt((errors**2).mean())), 2),
        "held_out_winter_daily_error_pct_rms_mean_kept": round(float(np.sqrt((errors[winter] ** 2).mean())), 2),
        "held_out_ten_highest_days_error_pct_by_year": {
            str(y): {"mean": round(float(v.mean()), 2), "worst": round(float(v[np.abs(v).argmax()]), 2)} for y, v in top_by_year.items()
        },
        "held_out_ten_highest_days_error_pct_pooled": {
            "mean": round(float(top_pooled.mean()), 2),
            "mean_absolute": round(float(np.abs(top_pooled).mean()), 2),
            "worst": round(float(top_pooled[np.abs(top_pooled).argmax()]), 2),
        },
        "heating_response_gw_per_degree_mean": round(float(heat.mean()) / 1000, 4),
        "heating_response_gw_per_degree_by_half_hour": [round(float(h) / 1000, 4) for h in heat],
        "heating_2024_twh": round(float(np.outer(hdd24, heat).sum()) * 0.5 / 1e6, 2),
        "scale_vs_tiled": {c: float(tiled / np.concatenate(v).mean()) for c, v in means.items()},
        "peak_gw": {c: float(np.concatenate(v).max()) / 1000 for c, v in means.items()},
        "winter_weekday_correlation_with_temperature": {"observed_years": {
            str(y): round(float(np.corrcoef(demand[str(y)].to_numpy().reshape(-1, 48).mean(axis=1)[(w := np.isin(days[year == y].month, (12, 1, 2)) & (days[year == y].day_of_week.to_numpy() < 5))], daily[days[year == y]].to_numpy()[w])[0, 1]), 2) for y in FIT_YEARS},
            "rebuilt_mean": round(float(np.mean(list(correlation.values()))), 2), "rebuilt_weakest": round(max(correlation.values()), 2)},
    }
    (root / "data/reference/demand-temperature-fit.json").write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({k: v for k, v in report.items() if "by_half_hour" not in k}, indent=1))


if __name__ == "__main__":
    main()
