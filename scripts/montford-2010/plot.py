"""Four figures for the Montford 2010 replication study.

SOURCE OF EVERY QUOTED NUMBER. Figures 2, 3 and 4 transcribe values pinned
in `grid-adequacy/tests/acceptance_montford_2010.rs` — they are not
recomputed here, so the plot script can never become a second, untested
path to a published figure. Figure 1 is an ILLUSTRATIVE time series
recomputed from `examples/dump_worst_fortnight.rs`; no value in it is
quoted, and its implied depth is cross-checked against the pinned
142.64 GW in the caption.

BASIS. All demand figures are GENERATION-SIDE: the CCC's published
consumption-side 692.025 TWh grossed to 767.8308 TWh for network losses
(docs/notes/research-q5-loss-reconciliation.md). Renewable output in
figure 1 is POTENTIAL (capacity x capacity factor) before curtailment,
which is the right basis for "what was available to meet demand".

CAVEATS THE FIGURES CANNOT SHOW, named in the captions: no vehicle-to-grid;
plant outages are a flat reduction, with none of the bad luck of real ones;
non-residential building heat is weather-blind. The first runs against the
pathway, the rest in its favour.

Usage:
    uv run --with matplotlib scripts/montford-2010/plot.py
"""

from __future__ import annotations

import csv
import subprocess
from datetime import datetime
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "figures"
OUT.mkdir(exist_ok=True)

# dataviz reference palette, validated for this four-slot categorical set:
#   node scripts/validate_palette.js "#2a78d6,#eb6834,#1baf7a,#eda100" --mode light
#   -> all checks pass; contrast WARN on slots 3/4 obliges visible labels,
#      which every figure here carries.
BLUE, ORANGE, AQUA, YELLOW = "#2a78d6", "#eb6834", "#1baf7a", "#eda100"
CRITICAL = "#d03b3b"
SURFACE = "#fcfcfb"
INK, INK_2, INK_MUTED = "#1a1a19", "#4a4a48", "#77776f"
GRID = "#e4e4e0"

plt.rcParams.update({
    "figure.facecolor": SURFACE,
    "axes.facecolor": SURFACE,
    "savefig.facecolor": SURFACE,
    "font.family": "sans-serif",
    "font.size": 10,
    "axes.edgecolor": GRID,
    "axes.labelcolor": INK_2,
    "text.color": INK,
    "xtick.color": INK_MUTED,
    "ytick.color": INK_MUTED,
    "axes.spines.top": False,
    "axes.spines.right": False,
})


def provenance() -> str:
    """docs/06 metadata footer, from the clean committed tree."""
    engine = subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
        capture_output=True, text=True, check=True).stdout.strip()
    # The guard is about the ENGINE and this script being committed. The
    # figures/ directory is this script's OUTPUT and cannot be committed
    # before it is rendered, so it is excluded — otherwise every render
    # would mark itself unpublishable.
    porcelain = subprocess.run(
        ["git", "-C", str(ROOT), "status", "--porcelain"],
        capture_output=True, text=True, check=True).stdout.splitlines()
    dirty = [line for line in porcelain if "figures/" not in line]
    state = "DIRTY TREE — NOT FOR PUBLICATION" if dirty else "clean"
    return (
        f"grid-sim engine {engine} ({state}) · scenario "
        f"ccc-cb7-bp-2050-40y-heated · schema v10 · "
        f"packs cf-physical, cf-gb2-physical, demand-weather, gb_t2m_pop · "
        f"generated {datetime.now():%Y-%m-%d}"
    )


def finish(fig, ax_or_axes, name: str, caption: str) -> None:
    axes = ax_or_axes if isinstance(ax_or_axes, (list, tuple)) else [ax_or_axes]
    for ax in axes:
        ax.grid(axis="y", color=GRID, linewidth=0.8)
        ax.set_axisbelow(True)
    # Caption block sits in the reserved bottom margin, above the
    # provenance footer; both anchored so they cannot collide.
    fig.text(0.012, 0.175, caption, fontsize=8.5, color=INK_2, ha="left",
             va="top", linespacing=1.45)
    fig.text(0.012, 0.018, provenance(), fontsize=6.5, color=INK_MUTED,
             ha="left", va="bottom")
    fig.savefig(OUT / name, dpi=200, bbox_inches=None)
    plt.close(fig)
    print(f"wrote figures/{name}")


# ---------------------------------------------------------------------
# Figure 1 — the mechanism, December 2010. ILLUSTRATIVE.
# ---------------------------------------------------------------------

def figure_mechanism() -> None:
    path = Path("/tmp/worst-fortnight.csv")
    rows = list(csv.DictReader(path.open()))
    times = [datetime.strptime(r["timestamp"], "%Y-%m-%dT%H:%M:%SZ") for r in rows]
    demand = [float(r["demand_gw"]) for r in rows]
    renewables = [float(r["renewables_gw"]) for r in rows]
    unserved = [float(r["unserved_gw"]) for r in rows]

    fig, ax = plt.subplots(figsize=(11, 7.4))
    fig.subplots_adjust(top=0.84, bottom=0.34, left=0.075, right=0.975)

    ax.fill_between(times, unserved, color=CRITICAL, alpha=0.16, linewidth=0,
                    label="unmet demand")
    ax.plot(times, demand, color=BLUE, linewidth=2.0, label="demand")
    ax.plot(times, renewables, color=AQUA, linewidth=2.0, label="wind and solar available")
    ax.plot(times, unserved, color=CRITICAL, linewidth=2.0)

    peak = max(range(len(demand)), key=lambda i: demand[i])
    ax.annotate(f"{demand[peak]:.0f} GW of demand", xy=(times[peak], demand[peak]),
                xytext=(0, 26), textcoords="offset points", ha="center",
                fontsize=9.5, color=BLUE, fontweight="bold",
                arrowprops=dict(arrowstyle="-", color=BLUE, linewidth=1.0))
    trough = min(range(len(renewables)), key=lambda i: renewables[i])
    ax.annotate(f"wind and solar down to {renewables[trough]:.0f} GW",
                xy=(times[trough], renewables[trough]), xytext=(14, 34),
                textcoords="offset points", fontsize=9.5, color=AQUA,
                fontweight="bold",
                arrowprops=dict(arrowstyle="-", color=AQUA, linewidth=1.0))

    ax.set_ylabel("GW")
    # Headroom so the peak callout clears the legend row.
    ax.set_ylim(0, max(demand) * 1.30)
    ax.legend(frameon=False, loc="upper left", ncol=3, fontsize=9,
              bbox_to_anchor=(0.0, 1.005))
    fig.text(0.01, 0.955, "December 2010: the fortnight the lights go out",
             fontsize=15, fontweight="bold", color=INK, va="top")
    fig.text(0.01, 0.905,
             "The Climate Change Committee's 2050 electricity system, run against the weather that actually happened",
             fontsize=10, color=INK_2, va="top")

    finish(fig, ax,
           "montford-2010-mechanism.png",
           "ILLUSTRATIVE time series — no value above is quoted. Cold and still at once: heating and vehicle demand\n"
           "climb together while wind output collapses, and the two coincide for days rather than hours. The deepest\n"
           "half-hour of 2010 is 142.64 GW short (pinned). Renewable output is potential, before curtailment.")


# ---------------------------------------------------------------------
# Figure 2 — the forty-year ranking. TRANSCRIBED.
# ---------------------------------------------------------------------

def figure_ranking() -> None:
    # TRANSCRIBED from the pinned run — `weather_year_ranking` on the
    # committed scenario at engine 930354c. 2010, 1987, the second-worst
    # value and the median are additionally pinned as exact values in
    # acceptance_montford_2010.rs.
    ranked = [
        (2010, 79434.4), (1987, 72031.2), (1985, 65440.7), (1991, 62787.4),
        (2001, 55581.3), (2021, 54400.8), (2012, 52774.3), (1996, 52516.9),
        (1997, 51826.2), (2016, 47591.6), (2006, 47563.0), (2009, 47494.2),
        (2013, 47479.7), (2003, 47165.9), (1992, 46726.3), (1993, 43072.0),
        (1989, 41867.9), (2023, 41581.9), (2004, 41279.3), (1986, 40531.5),
        (2022, 40096.6), (2008, 39665.4), (2019, 39461.4), (1988, 39276.6),
        (2011, 39194.8), (2000, 38954.4), (1995, 37911.3), (2002, 37297.6),
        (2005, 36518.7), (2018, 36378.9), (1999, 35457.3), (2007, 34668.8),
        (2024, 34205.8), (2017, 34052.8), (2015, 33135.2), (2014, 33120.5),
        (2020, 32201.3), (1998, 30916.3), (1990, 30010.8), (1994, 29475.0),
    ]
    years = [str(y) for y, _ in ranked]
    values = [v / 1000.0 for _, v in ranked]
    colours = [CRITICAL if y == "2010" else BLUE for y in years]

    fig, ax = plt.subplots(figsize=(12, 7.8))
    fig.subplots_adjust(top=0.82, bottom=0.36, left=0.062, right=0.985)
    ax.bar(years, values, color=colours, width=0.72, linewidth=0)
    ax.set_ylabel("unserved energy, TWh")
    ax.tick_params(axis="x", labelrotation=90, labelsize=7.5)
    ax.annotate("2010 — Montford's year,\nand the worst of the forty",
                xy=(0, values[0]), xytext=(18, -6), textcoords="offset points",
                fontsize=9.5, color=CRITICAL, fontweight="bold")
    ax.axhline(values[20], color=INK_MUTED, linewidth=1.0, linestyle=(0, (4, 3)))
    ax.annotate(f"median year, {values[20]:.1f} TWh", xy=(30, values[20]),
                xytext=(0, 6), textcoords="offset points", fontsize=8.5, color=INK_MUTED)

    fig.text(0.01, 0.955, "Every one of the forty weather years falls short",
             fontsize=15, fontweight="bold", color=INK, va="top")
    fig.text(0.01, 0.905,
             "Unserved energy by weather year, 1985–2024, CCC 2050 fleet with heating and vehicles responding to temperature",
             fontsize=10, color=INK_2, va="top")

    finish(fig, ax,
           "montford-2010-ranking.png",
           "Every value transcribed from the pinned run; 2010, 1987 and the median are additionally pinned as exact\n"
           "values in acceptance_montford_2010.rs. A critic arguing 2010 was cherry-picked must also\n"
           "explain 1987, 1985 and 1991. Continuous run: storage carries across year boundaries, so years are not\n"
           "independent samples — run alone, 2010 differs by only −0.5%.")


# ---------------------------------------------------------------------
# Figure 3 — what the answer rests on. TRANSCRIBED.
# ---------------------------------------------------------------------

def figure_assumptions() -> None:
    # Each bar: record-wide unserved energy, TWh, under one contested
    # assumption. All pinned in acceptance_montford_2010.rs.
    cases = [
        ("as encoded", 1751.1, BLUE),
        ("+ its own demand flexibility", 1026.4, ORANGE),
        ("+ 2050 turbines and flexibility", 559.5, ORANGE),
        ("+ full firm interconnection", 495.0, ORANGE),
    ]
    labels = [c[0] for c in cases]
    values = [c[1] for c in cases]
    colours = [c[2] for c in cases]

    fig, ax = plt.subplots(figsize=(10.5, 6.8))
    fig.subplots_adjust(top=0.80, bottom=0.36, left=0.30, right=0.955)
    bars = ax.barh(labels, values, color=colours, height=0.62, linewidth=0)
    ax.invert_yaxis()
    ax.set_xlabel("unserved energy across 1985–2024, TWh")
    for bar, value in zip(bars, values):
        ax.annotate(f"{value:,.0f} TWh    40 of 40 years short",
                    xy=(value, bar.get_y() + bar.get_height() / 2),
                    xytext=(8, 0), textcoords="offset points",
                    va="center", fontsize=9, color=INK)
    ax.set_xlim(0, max(values) * 1.42)

    fig.text(0.01, 0.955, "Hand the pathway every advantage and it still fails",
             fontsize=15, fontweight="bold", color=INK, va="top")
    fig.text(0.01, 0.895,
             "Each bar grants the Committee's system one more thing our encoding withholds from it",
             fontsize=10, color=INK_2, va="top")

    finish(fig, ax,
           "montford-2010-assumptions.png",
           "All four values pinned in acceptance_montford_2010.rs. The interconnection case is deliberately impossible:\n"
           "27.9 GW firm in every half-hour of forty years, with no outage and no correlated European scarcity when the\n"
           "same anticyclone sits over both sides of the cable. It is a ceiling on what imports could contribute, not an\n"
           "estimate of what they would. No vehicle-to-grid in any case — that runs against the pathway.")


# ---------------------------------------------------------------------
# Figure 4 — the peak, with and without flexibility. TRANSCRIBED.
# ---------------------------------------------------------------------

def figure_peak() -> None:
    steps = [
        ("wind and sun only", 139.3, INK_MUTED),
        ("+ demand responds to cold", 152.0, BLUE),
        ("+ network losses", 168.7, BLUE),
        ("+ vehicles, with 32.55 GW of flexibility", 185.3, AQUA),
        ("+ vehicles, no flexibility", 217.8, ORANGE),
    ]
    labels = [s[0] for s in steps]
    values = [s[1] for s in steps]
    colours = [s[2] for s in steps]

    fig, ax = plt.subplots(figsize=(10.5, 7.2))
    fig.subplots_adjust(top=0.79, bottom=0.38, left=0.31, right=0.955)
    bars = ax.barh(labels, values, color=colours, height=0.62, linewidth=0)
    ax.invert_yaxis()
    ax.set_xlabel("2010 peak demand, GW")
    for bar, value in zip(bars, values):
        ax.annotate(f"{value:.1f} GW", xy=(value, bar.get_y() + bar.get_height() / 2),
                    xytext=(10, 0), textcoords="offset points",
                    va="center", fontsize=10, color=INK, fontweight="bold")
    ax.axvline(200, color=CRITICAL, linewidth=1.6, linestyle=(0, (5, 3)))
    # Anchored in blended coords (x in data, y in axes fraction) so the
    # label always sits just above the rule and can never be clipped.
    ax.text(199, 1.02, "Montford: “over 200 GW”", transform=ax.get_xaxis_transform(),
            fontsize=9.5, color=CRITICAL, fontweight="bold", ha="right", va="bottom")
    ax.set_xlim(0, 262)

    fig.text(0.01, 0.955, "We reach his number, and the last step is an assumption about flexibility",
             fontsize=15, fontweight="bold", color=INK, va="top")
    fig.text(0.01, 0.895,
             "Peak demand in 2010, built up one correction at a time",
             fontsize=10, color=INK_2, va="top")

    finish(fig, ax,
           "montford-2010-peak.png",
           "All values pinned in acceptance_montford_2010.rs. THE LAST TWO BARS ARE THE SAME MODEL: the only difference\n"
           "is whether the Committee's 32.55 GW of demand flexibility, moved within a day, is granted — a 33 GW swing.\n"
           "In both, cars charge on arrival home. The worst year on record, 1987, reaches\n"
           "245.3 GW without flexibility. Still absent, all favouring the pathway: commercial building heat\n"
           "and clustered plant outages.")


if __name__ == "__main__":
    figure_mechanism()
    figure_ranking()
    figure_assumptions()
    figure_peak()
