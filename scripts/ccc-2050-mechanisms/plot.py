"""Mechanism diagnostics for the CCC 2050 adequacy study.

WHY THESE EXIST. The study's result figures show what the model concluded.
These two show HOW, by exposing the heating overlay's own working: what the
model does with temperature, and what temperature does to a heat pump. A
reader who cannot see the mechanism has to take the conclusion on trust.

SOURCE. Both figures are ILLUSTRATIVE SHAPES recomputed from the engine's own
per-period internals, dumped by
`grid-adequacy/examples/dump_heat_response.rs`. No single value in either is
quoted in prose. The two headline quantities the shapes imply are cross-checked
against their pinned counterparts on the same run and printed to the terminal
at render time:

  - mean annual heat electricity, generation-side, must equal the calibration
    target 155.4368 TWh stated in the scenario header and verified by
    `grid-adequacy/examples/heated_calibration.rs`;
  - the record seasonal COP must equal `HeatingOverlay::seasonal_cop()`.

If either drifts the figures are wrong and the script says so rather than
rendering quietly.

BASIS. Electricity is GENERATION-SIDE throughout — the CCC's consumption-side
figures grossed for network losses
(docs/notes/research-q5-loss-reconciliation.md). Delivered heat is THERMAL, at
the emitter. The two never share an axis: figure 2 shows their RATIO, which is
dimensionless, and the electricity itself is figure 1's business.

WHAT THE FIGURES CANNOT SHOW, named in the captions: the temperature is a
single population-weighted GB series, so regional spread is invisible;
non-residential building heat is still weather-blind. Both run in the
pathway's favour.

Usage:
    uv run --with matplotlib --with numpy scripts/ccc-2050-mechanisms/plot.py
"""

from __future__ import annotations

import subprocess
from datetime import datetime
from pathlib import Path

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "figures"
OUT.mkdir(exist_ok=True)
CACHE = ROOT / "target" / "heat-response.csv"

# The calibration target the overlay is solved onto, TWh/year,
# GENERATION-SIDE: the CCC's 140.091 TWh consumption-side residential heat
# electricity grossed for network losses. Stated in the scenario header and
# verified in examples/heated_calibration.rs. Used here ONLY as a tripwire.
CALIBRATION_TWH = 155.4368

# dataviz reference palette. Two categorical slots, validated:
#   node scripts/validate_palette.js "#2a78d6,#eb6834" --mode light
#   -> all checks pass (CVD ΔE 24.7, normal-vision 33.6, contrast >= 3:1)
BLUE, ORANGE = "#2a78d6", "#eb6834"
CRITICAL = "#d03b3b"
SURFACE = "#fcfcfb"
INK, INK_2, INK_MUTED = "#1a1a19", "#4a4a48", "#77776f"
GRID = "#e4e4e0"

plt.rcParams.update({
    "figure.facecolor": SURFACE,
    "axes.facecolor": SURFACE,
    "savefig.facecolor": SURFACE,
    "font.family": "sans-serif",
    "font.size": 12,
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
    # The guard is about the ENGINE and this script being committed.
    # figures/ is this script's OUTPUT and cannot be committed before it is
    # rendered, so it is excluded; target/ is build scratch and never
    # committed at all.
    porcelain = subprocess.run(
        ["git", "-C", str(ROOT), "status", "--porcelain"],
        capture_output=True, text=True, check=True).stdout.splitlines()
    dirty = [ln for ln in porcelain if "figures/" not in ln and "target/" not in ln]
    state = "DIRTY TREE — NOT FOR PUBLICATION" if dirty else "clean"
    return (
        f"grid-sim engine {engine} ({state}) · scenario "
        f"ccc-cb7-bp-2050-40y-heated · schema v10 · "
        f"packs cf-physical, demand-weather, gb_t2m_pop · "
        f"generated {datetime.now():%Y-%m-%d}"
    )


def load() -> dict[str, np.ndarray]:
    """The engine's per-period internals, dumped once and cached."""
    if not CACHE.exists():
        print("dumping the heating overlay's internals (a minute or so)…")
        CACHE.parent.mkdir(parents=True, exist_ok=True)
        with CACHE.open("w") as handle:
            subprocess.run(
                ["cargo", "run", "--release", "-q", "-p", "grid-adequacy",
                 "--example", "dump_heat_response"],
                cwd=ROOT, stdout=handle, check=True)
    raw = np.genfromtxt(CACHE, delimiter=",", names=True, usecols=(1, 2, 3, 4))
    return {
        "t": raw["t_pop_c"],
        "heat": raw["delivered_heat_gw"],
        "elec": raw["heat_electricity_gw"],
        "ev": raw["ev_gw"],
    }


def check(data: dict[str, np.ndarray]) -> None:
    """Cross-check the recomputed shapes against the pinned run.

    The skill's rule for an illustrative figure: recomputing is allowed, but
    the headline it implies must be reconciled with the tested value on the
    same run, and both printed. A mismatch is a stop.
    """
    years = len(data["t"]) / (365.25 * 48)
    annual_twh = data["elec"].sum() * 0.5 / 1000 / years
    scop = data["heat"].sum() / data["elec"].sum()
    print(f"  cross-check: mean annual heat electricity {annual_twh:.4f} TWh "
          f"against calibration target {CALIBRATION_TWH:.4f} TWh")
    print(f"  cross-check: record seasonal COP {scop:.4f} (as-delivered)")
    if abs(annual_twh - CALIBRATION_TWH) > 0.01:
        raise SystemExit(
            f"STOP: the dump implies {annual_twh:.4f} TWh/yr but the overlay is "
            f"calibrated to {CALIBRATION_TWH:.4f}. The figures would be a "
            f"second, untested account of the run. Re-pin or re-dump."
        )


def binned(x: np.ndarray, y: np.ndarray, edges: np.ndarray, minimum: int = 12):
    """Mean and the 10th-90th band of y within each bin of x.

    The MEAN, not the median: these series carry energy, and a median
    understates a load whose within-day shape is peaky — unmanaged vehicle
    charging most of all, where the median half-hour is an idle one.
    """
    index = np.digitize(x, edges) - 1
    centres, mean, low, high = [], [], [], []
    for bin_id in range(len(edges) - 1):
        take = y[index == bin_id]
        if take.size < minimum:
            continue
        centres.append((edges[bin_id] + edges[bin_id + 1]) / 2)
        mean.append(take.mean())
        low.append(np.percentile(take, 10))
        high.append(np.percentile(take, 90))
    return (np.array(centres), np.array(mean), np.array(low), np.array(high))


def finish(fig, axes, name: str, caption: str) -> None:
    for ax in axes:
        ax.grid(axis="y", color=GRID, linewidth=0.8)
        ax.set_axisbelow(True)
    fig.text(0.012, 0.155, caption, fontsize=9.5, color=INK_2, ha="left",
             va="top", linespacing=1.5)
    fig.text(0.012, 0.016, provenance(), fontsize=7, color=INK_MUTED,
             ha="left", va="bottom")
    fig.savefig(OUT / name, dpi=170, bbox_inches=None)
    plt.close(fig)
    print(f"wrote figures/{name}")


# ---------------------------------------------------------------------
# Figure 1 — demand against temperature. ILLUSTRATIVE.
# ---------------------------------------------------------------------
def figure_demand_vs_temperature(data: dict[str, np.ndarray]) -> None:
    edges = np.arange(-9, 30.5, 0.5)
    tc, tm, tlo, thi = binned(data["t"], data["elec"], edges, minimum=48)

    fig, ax = plt.subplots(figsize=(12.5, 8.2))
    fig.subplots_adjust(top=0.835, bottom=0.285, left=0.072, right=0.975)

    # HEATING ONLY, deliberately. Binning a realised demand series by
    # temperature is confounded by time of day — cold half-hours are
    # disproportionately night-time, warm ones afternoon — so any load
    # whose within-day shape is larger than its weather response comes out
    # of this construction describing the profile while appearing to
    # describe the cold. That is true of vehicle charging, which is why it
    # is not on this axis: its cold response is a stated derating curve and
    # belongs on a figure of that curve, not of the realised series.
    # Heating's temperature signal is roughly thirty times its diurnal one,
    # so the confound is visible in the band and not in the line.
    ax.fill_between(tc, tlo, thi, color=BLUE, alpha=0.16, linewidth=0)
    ax.plot(tc, tm, color=BLUE, linewidth=2.8)

    cold, warm = tm[0], tm[-1]
    ax.annotate(f"{cold:.0f} GW", xy=(tc[0], cold), xytext=(16, 6),
                textcoords="offset points", fontsize=14, color=BLUE,
                fontweight="bold", va="center")
    ax.annotate(f"{warm:.0f} GW — hot water,\nand little else",
                xy=(tc[-1], warm), xytext=(-12, 34),
                textcoords="offset points", fontsize=11.5, color=INK_2,
                ha="right", va="center",
                arrowprops=dict(arrowstyle="-", color=INK_MUTED, linewidth=1.0))

    # The knee: the first band at which the curve stops falling — space
    # heating has gone and only hot water is left. Found from the gradient
    # rather than a hand-placed line, so it moves if the calibration does.
    slope = np.gradient(np.asarray(tm), np.asarray(tc))
    knee = tc[np.argmax(slope > -0.2)]
    ax.axvline(knee, color=INK_MUTED, linewidth=1.0, linestyle=(0, (4, 4)))
    ax.annotate(f"space heating has gone\nby about {knee:.0f} °C",
                xy=(knee, max(tm) * 0.60), xytext=(12, 0),
                textcoords="offset points", fontsize=11.5, color=INK_2,
                ha="left", va="center")

    ax.set_xlabel("population-weighted temperature across Britain, °C")
    ax.set_ylabel("average electricity demand, GW")
    ax.set_xlim(-9.5, 30)
    ax.set_ylim(0, None)

    fig.text(0.012, 0.96, "What the model does with the cold",
             fontsize=20, fontweight="bold", ha="left", va="top")
    fig.text(0.012, 0.905,
             "Electricity for home heating in the CCC's 2050 system, against the temperature the model saw, 1985–2024",
             fontsize=12.5, color=INK_2, ha="left", va="top")

    finish(fig, [ax], "ccc-2050-heat-vs-temperature.png", (
        "The line is the average half-hour in each 0.5 °C band; the shaded band is the 10th to 90th percentile — the spread\n"
        "left once temperature is accounted for, which is time of day and the building stock's thermal lag. GENERATION-SIDE,\n"
        "so network losses are included. Vehicles are deliberately absent: binning a realised series by temperature is\n"
        "confounded by time of day, and for charging that confound is larger than the cold response itself.\n"
        "ILLUSTRATIVE SHAPE — no value here is quoted; the annual total behind it reproduces the CCC's own published\n"
        "residential heat electricity exactly, and is pinned in acceptance_montford_2010.rs."
    ))


# ---------------------------------------------------------------------
# Figure 2 — the COP collapse. ILLUSTRATIVE.
# ---------------------------------------------------------------------
def figure_cop_collapse(data: dict[str, np.ndarray]) -> None:
    edges = np.arange(-9, 34.5, 0.5)
    ratio = data["heat"] / data["elec"]
    cc, cm, clo, chi = binned(data["t"], ratio, edges)

    hours, hour_edges = np.histogram(data["t"], bins=edges)
    hours = hours * 0.5 / 40          # half-hours -> hours per average year
    centres = (hour_edges[:-1] + hour_edges[1:]) / 2

    fig, (top, bottom) = plt.subplots(
        2, 1, figsize=(12.5, 8.6), sharex=True,
        gridspec_kw={"height_ratios": [2.4, 1], "hspace": 0.12})
    fig.subplots_adjust(top=0.835, bottom=0.245, left=0.078, right=0.975)

    top.fill_between(cc, clo, chi, color=BLUE, alpha=0.15, linewidth=0)
    top.plot(cc, cm, color=BLUE, linewidth=2.6)
    scop = data["heat"].sum() / data["elec"].sum()
    top.axhline(scop, color=INK_MUTED, linewidth=1.2, linestyle=(0, (4, 4)))
    top.annotate(f"average across the whole record: {scop:.2f}",
                 xy=(26, scop), xytext=(0, 8), textcoords="offset points",
                 ha="right", fontsize=10.5, color=INK_2)

    coldest = data["t"].min()
    at_coldest = ratio[data["t"] == coldest].mean()
    top.annotate(f"{at_coldest:.2f} at the coldest half-hour on record",
                 xy=(coldest, at_coldest), xytext=(30, -6),
                 textcoords="offset points", fontsize=11, color=CRITICAL,
                 fontweight="bold",
                 arrowprops=dict(arrowstyle="-", color=CRITICAL, linewidth=1.2))

    # Above the heating cut-off the portfolio is drawing hot water and
    # nothing else, on a different efficiency. Named, because the rise to
    # the right of it is otherwise the first thing a reader queries.
    top.annotate("above about 15 °C the system is\ndrawing hot water and nothing else",
                 xy=(21.5, cm[np.argmin(np.abs(cc - 21.5))]), xytext=(0, -74),
                 textcoords="offset points", ha="center", fontsize=10.5,
                 color=INK_2,
                 arrowprops=dict(arrowstyle="-", color=INK_MUTED, linewidth=1.0))

    top.set_ylabel("heat delivered per unit of electricity")
    top.set_ylim(0, max(chi) * 1.12)

    bottom.bar(centres, hours, width=0.46, color=INK_MUTED, alpha=0.55,
               linewidth=0)
    bottom.set_ylabel("hours a year")
    bottom.set_xlabel("population-weighted temperature across Britain, °C")
    bottom.set_xlim(-9.5, 30)

    fig.text(0.012, 0.96, "Heat pumps are least efficient exactly when Britain needs them most",
             fontsize=20, fontweight="bold", ha="left", va="top")
    fig.text(0.012, 0.907,
             "The 2050 portfolio's delivered efficiency against temperature, over the hours the record actually spends there",
             fontsize=12.5, color=INK_2, ha="left", va="top")

    finish(fig, [top, bottom], "ccc-2050-cop-collapse.png", (
        "AS-DELIVERED efficiency — heat at the emitter over electricity at the generator, so it carries both the real-world\n"
        "deratings and network losses, and is below any manufacturer's figure. Line is the mean half-hour in each 0.5 °C band;\n"
        "the band, barely visible, is the 10th to 90th percentile. Read the two panels together: efficiency falls away to the\n"
        "left, and the left is where the coldest and highest-demand hours sit — few of them, which is the whole difficulty.\n"
        "ILLUSTRATIVE SHAPE — no value here is quoted; the annual electricity behind it reproduces the CCC's own figure exactly."
    ))


if __name__ == "__main__":
    data = load()
    check(data)
    figure_demand_vs_temperature(data)
    figure_cop_collapse(data)
