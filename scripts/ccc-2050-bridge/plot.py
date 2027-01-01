#!/usr/bin/env python3
"""Capacity bridge — GB's 2024 fleet to the CCC CB7 Balanced Pathway 2050 fleet.

Renders figures/ccc-2050-capacity-bridge.png: a waterfall ("flying bricks")
chart in which each technology's change between the two fleets is its own
floating column, so the reader sees which single change carries the transition.

SOURCE — every number is TRANSCRIBED from a committed scenario file. No engine
run is involved and nothing here is a model result: this is a comparison of two
declared fleets, i.e. of the engine's INPUTS.

  - 2024 column:  scenarios/gb-2024-reference.toml   (GB actual fleet, the
                  Stage 1/2 validation scenario; every capacity cited in that
                  file's own comments, pinned by
                  grid-cli/tests/regression_2024.rs)
  - 2050 column:  scenarios/ccc-cb7-bp-2050.toml     (CCC Seventh Carbon
                  Budget Balanced Pathway 2050, pinned by
                  grid-adequacy/tests/acceptance_stage7_pathways.rs)
  - 2024 annual demand and peak: the `underlying_demand` column of
                  data/packs/2024/processed/demand_2024.parquet — 261.826 TWh,
                  47.503 GW — which is the trace both scenarios' demand is
                  built from (D3 total-generation convention).
  - 2050 annual demand: the scenario's own annual_scale x that trace total
                  = 692.025 TWh exactly.

BASIS — installed capacity (nameplate GW), not delivered energy. A GW of solar
and a GW of nuclear are not comparable as energy; this figure deliberately
compares the things being BUILT, which is the quantity the CCC publishes.

CONVENTIONS THAT SHAPE THE PICTURE (all named in the figure caption):
  - The CCC's figures are United Kingdom scope carried UNADJUSTED as GB
    (declared convention of the 2035/2050 scenario headers). Absolute 2050
    quantities are therefore overstated ~3% relative to a true GB fleet; the
    2024 column is GB actual. Ratios are approximately unaffected.
  - The 2050 demand basis EXCLUDES 89 TWh of surplus-driven electrolysis —
    the CCC's own headline basis, declared in the scenario header.
  - The CCC publishes NO system peak. The 2050 peak quoted in the stat strip
    is a CONSTRUCTION: the 2024 half-hourly shape scaled uniformly. It
    preserves 2024's load factor by construction and so takes no account of
    electrified heat or EVs reshaping the profile. It is a convention of the
    scenario, not CCC data, and it is the single most contestable number here.
  - 32.55 GW of CCC "smart demand flexibility" is excluded from the 2050 fleet
    with its magnitude named (declared exclusion).
  - "Low-carbon dispatchable" is the CCC's own label for 38.28 GW of gas-with-
    CCS and/or hydrogen whose split the CCC does not publish. It is carried as
    one entry at published GW, uncosted and unpriced.

DESIGN — dataviz skill reference palette. The colour job is POLARITY (capacity
added vs capacity retired), so the diverging pair is used: blue = added, red =
retired, with a neutral grey for the two anchor totals. The blue/red pair was
validated with scripts/validate_palette.js in both light and dark modes (all
checks pass; worst adjacent CVD dE 21.6 light / 19.2 dark). The grey anchors
are deliberately off-palette: they are not a categorical series but the
diverging-neutral role, and they are additionally distinguished by sitting on
the baseline and carrying bold labels (secondary encoding), so identity is
never colour-alone.
"""

import hashlib
import subprocess
from datetime import datetime, timezone
from pathlib import Path

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle
from matplotlib.ticker import FuncFormatter

REPO = Path(__file__).resolve().parents[2]

# ---- palette (dataviz reference instance; diverging pair + neutral) ---------
ADD = "#2a78d6"      # capacity added   (diverging pole: blue)
CUT = "#e34948"      # capacity retired (diverging pole: red)
ANCHOR = "#52514e"   # the two totals   (diverging neutral / text-secondary)
INK = "#0b0b0b"      # text-primary
INK2 = "#52514e"     # text-secondary
GRID = "#e4e3df"     # recessive grid
CONNECT = "#c9c8c3"  # waterfall connector lines
SURFACE = "#fcfcfb"

# ---- transcribed fleet data -------------------------------------------------
# scenarios/gb-2024-reference.toml  [[zones.fleet]] capacity_gw
F2024 = {
    "ccgt": 30.0, "ocgt": 1.0, "nuclear": 5.9, "biomass": 3.5,
    "coal": 2.0, "hydro": 1.9, "offshore_wind": 14.7,
    "onshore_wind": 14.4, "solar": 18.7,
}
# scenarios/ccc-cb7-bp-2050.toml  [[zones.fleet]] capacity_gw
F2050 = {
    "nuclear": 10.98, "beccs": 1.29, "other_generation": 5.5,
    "low_carbon_dispatchable": 38.28, "offshore_wind": 125.0,
    "onshore_wind": 37.41, "solar": 106.4,
}

TOTAL_2024 = sum(F2024.values())          # 92.10 GW
TOTAL_2050 = sum(F2050.values())          # 324.86 GW

# The bridge. Order tells the story: the renewable build, then the firm build,
# then the retirements, then the one small reconciliation.
#
# The reconciliation brick: 2024 carries biomass (3.5) and hydro (1.9)
# separately; the CCC's 2050 pathway folds unabated biomass and small
# non-dispatchable plant into a single 5.5 GW "other generation" bucket. The
# +0.1 GW is the whole of that category's change, not an omission.
BRICKS = [
    ("offshore wind",       F2050["offshore_wind"] - F2024["offshore_wind"]),
    ("solar",               F2050["solar"] - F2024["solar"]),
    ("onshore wind",        F2050["onshore_wind"] - F2024["onshore_wind"]),
    ("low-carbon\ndispatchable",
                            F2050["low_carbon_dispatchable"]),
    ("nuclear",             F2050["nuclear"] - F2024["nuclear"]),
    ("BECCS",               F2050["beccs"]),
    ("biomass + hydro\n→ 'other'",
                            F2050["other_generation"]
                            - (F2024["biomass"] + F2024["hydro"])),
    ("gas",                 -(F2024["ccgt"] + F2024["ocgt"])),
    ("coal",                -F2024["coal"]),
]

assert abs(TOTAL_2024 + sum(v for _, v in BRICKS) - TOTAL_2050) < 1e-9, \
    "bridge does not close — a technology is unaccounted for"

# ---- the stat strip (quantities that cannot share the capacity axis) --------
# 2024 demand trace: data/packs/2024/processed/demand_2024.parquet
DEMAND_2024_TWH, PEAK_2024_GW = 261.826, 47.503
DEMAND_2050_TWH = 692.025                        # scenario annual_scale x trace
PEAK_2050_GW = 125.554                           # CONSTRUCTED (uniform scaling)
FIRM_2024 = (F2024["ccgt"] + F2024["ocgt"] + F2024["nuclear"]
             + F2024["biomass"] + F2024["coal"] + F2024["hydro"])      # 44.3
FIRM_2050 = (F2050["nuclear"] + F2050["beccs"] + F2050["other_generation"]
             + F2050["low_carbon_dispatchable"])                       # 56.05
STORE_2024_GWH, STORE_2050_GWH = 24.0 + 6.6, 433.0 + 139.0
LINK_2024_GW, LINK_2050_GW = 10.3, 27.938

TILES = [
    ("Annual demand",      f"{DEMAND_2024_TWH:,.0f} TWh", f"{DEMAND_2050_TWH:,.0f} TWh",
     DEMAND_2050_TWH / DEMAND_2024_TWH, ""),
    ("Peak demand",        f"{PEAK_2024_GW:.1f} GW", f"{PEAK_2050_GW:.0f} GW",
     PEAK_2050_GW / PEAK_2024_GW, "constructed — the CCC publishes none"),
    ("Firm plant",         f"{FIRM_2024:.1f} GW", f"{FIRM_2050:.1f} GW",
     FIRM_2050 / FIRM_2024, "38.3 GW of it unnamed and uncosted"),
    ("Storage energy",     f"{STORE_2024_GWH:.0f} GWh", f"{STORE_2050_GWH:,.0f} GWh",
     STORE_2050_GWH / STORE_2024_GWH, "4 h of battery, 63 h of pumped hydro"),
    ("Interconnection",    f"{LINK_2024_GW:.1f} GW", f"{LINK_2050_GW:.1f} GW",
     LINK_2050_GW / LINK_2024_GW, "modelled inert in the 2050 scenario"),
]


# ---- provenance -------------------------------------------------------------
def sha256(rel: str) -> str:
    return hashlib.sha256((REPO / rel).read_bytes()).hexdigest()


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(REPO), *args],
                          capture_output=True, text=True, check=True).stdout.strip()


SCEN_2024 = "scenarios/gb-2024-reference.toml"
SCEN_2050 = "scenarios/ccc-cb7-bp-2050.toml"
HASH = git("rev-parse", "--short", "HEAD")
DIRTY = " (DIRTY TREE — not for publication)" if git("status", "--porcelain") else ""
STAMP = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")

# ---- figure -----------------------------------------------------------------
plt.rcParams.update({
    "font.family": "DejaVu Sans", "font.size": 10,
    "axes.edgecolor": INK2, "axes.linewidth": 0.8,
    "text.color": INK, "axes.labelcolor": INK, "figure.facecolor": SURFACE,
    "axes.facecolor": SURFACE, "savefig.facecolor": SURFACE,
})

fig, (ax, tiles) = plt.subplots(
    2, 1, figsize=(12.4, 8.8), height_ratios=[3.05, 1.0],
    constrained_layout=True)

fig.text(0.015, 1.085,
         "What Britain would have to build: the 2024 fleet to the CCC's 2050 Balanced Pathway",
         fontsize=15.5, fontweight="bold", ha="left", va="top", color=INK)
fig.text(0.015, 1.040,
         "Installed generating capacity, GW. Each column is one technology's change, floating at the running total — "
         "so the height of a column\nis what that technology adds or retires, and the two grey anchors are the fleets themselves.",
         fontsize=9.6, ha="left", va="top", color=INK2)

labels = ["2024 fleet\n(actual)"] + [b[0] for b in BRICKS] + ["CCC 2050 fleet\n(Balanced Pathway)"]
xs = range(len(labels))
WIDTH = 0.62          # leaves a clear surface gap between adjacent bars

# geometry: anchors sit on the baseline, bricks float at the running total
bottoms, heights, colours = [0.0], [TOTAL_2024], [ANCHOR]
running = TOTAL_2024
for _, delta in BRICKS:
    bottoms.append(running if delta >= 0 else running + delta)
    heights.append(abs(delta))
    colours.append(ADD if delta >= 0 else CUT)
    running += delta
bottoms.append(0.0)
heights.append(TOTAL_2050)
colours.append(ANCHOR)

ax.bar(xs, heights, bottom=bottoms, width=WIDTH, color=colours, zorder=3)

# connectors between consecutive columns (the "bridge" rails)
tops = [TOTAL_2024]
running = TOTAL_2024
for _, delta in BRICKS:
    running += delta
    tops.append(running)
for i, level in enumerate(tops):
    ax.plot([i - WIDTH / 2, i + 1 + WIDTH / 2], [level, level],
            color=CONNECT, linewidth=1.0, zorder=2)

# value labels — every column carries one; the bricks are the point of the chart.
# Bricks too thin to label in place (nuclear, BECCS, the 'other' reconciliation)
# get a staggered label above with a thin leader, so nothing collides.
SMALL = 8.0
stagger = 0
for i, (bottom, height, colour) in enumerate(zip(bottoms, heights, colours)):
    if colour is ANCHOR:
        ax.text(i, height + 8, f"{height:,.1f}", ha="center", va="bottom",
                fontsize=10.4, fontweight="bold", color=INK, zorder=4)
        continue
    delta = BRICKS[i - 1][1]
    text = f"{delta:+,.1f}"
    weight = "bold" if abs(delta) >= 20 else "normal"
    if 0 < delta < SMALL:
        # thin risers, side by side: stagger upward with leaders
        y = bottom + height + 12 + 16 * stagger
        stagger += 1
        ax.plot([i, i], [bottom + height + 2, y - 2], color=colour,
                linewidth=0.7, zorder=3)
        ax.text(i, y, text, ha="center", va="bottom", fontsize=9.6,
                fontweight=weight, color=colour, zorder=4)
    elif delta < 0:
        # fallers label below the bar, where the space is
        ax.text(i, bottom - 9, text, ha="center", va="top", fontsize=9.6,
                fontweight=weight, color=colour, zorder=4)
    else:
        ax.text(i, bottom + height + 7, text, ha="center", va="bottom",
                fontsize=9.6, fontweight=weight, color=colour, zorder=4)

ax.set_xticks(list(xs))
ax.set_xticklabels(labels, fontsize=9.1, color=INK)
ax.set_ylabel("installed capacity (GW)", fontsize=10)
ax.set_ylim(0, 420)
ax.set_xlim(-0.7, len(labels) - 0.3)
ax.yaxis.set_major_formatter(FuncFormatter(lambda v, _: f"{v:,.0f}"))
ax.set_yticks([0, 50, 100, 150, 200, 250, 300, 350])
ax.grid(True, axis="y", color=GRID, linewidth=0.8, zorder=0)
for s in ("top", "right"):
    ax.spines[s].set_visible(False)

# legend — identity is never colour-alone (legend present AND every bar labelled).
# Parked in the empty lower-middle of the plot, clear of every mark.
handles = [Rectangle((0, 0), 1, 1, color=c) for c in (ANCHOR, ADD, CUT)]
ax.legend(handles, ["fleet total", "capacity added", "capacity retired"],
          loc="center left", frameon=False, fontsize=9.4,
          bbox_to_anchor=(0.30, 0.30))

# one call-out: the single fact the chart exists to show
ax.annotate("wind and solar alone are\n+221 GW of the +233 GW build",
            xy=(2.35, 292), xytext=(3.4, 205), fontsize=9.8, color=ADD,
            fontweight="bold", ha="left", va="center",
            arrowprops=dict(arrowstyle="-", color=ADD, linewidth=0.9))

# --- the stat strip ----------------------------------------------------------
tiles.set_axis_off()
tiles.set_xlim(0, len(TILES))
tiles.set_ylim(0, 1)
tiles.text(0.0, 1.02, "And the rest of the system — quantities that cannot share the axis above",
           fontsize=10.2, fontweight="bold", color=INK, ha="left", va="top")
for i, (name, before, after, mult, note) in enumerate(TILES):
    x = i + 0.03
    tiles.text(x, 0.80, name, fontsize=9.4, color=INK2, ha="left", va="top")
    tiles.text(x, 0.62, f"{before}", fontsize=10.4, color=INK2, ha="left", va="top")
    tiles.text(x, 0.44, f"→  {after}", fontsize=13.0, color=INK,
               fontweight="bold", ha="left", va="top")
    tiles.text(x, 0.21, f"×{mult:.1f}", fontsize=9.6, color=INK2,
               fontweight="bold", ha="left", va="top")
    if note:
        tiles.text(x, 0.08, note, fontsize=7.6, color=INK2, ha="left", va="top")
    if i:
        tiles.plot([i - 0.03, i - 0.03], [0.02, 0.86], color=GRID, linewidth=1.0)

# --- caveats + provenance footer (docs/06) -----------------------------------
fig.text(0.015, -0.010,
         "Fleet inputs, not model results: both columns are transcribed from committed scenario files; no dispatch run is involved. "
         "CCC figures are UK scope carried unadjusted as GB (absolute 2050 quantities overstated ~3%; ratios ~unaffected); the 2024 column is GB actual. "
         "The 2050 demand basis excludes 89 TWh of surplus-driven\nelectrolysis (the CCC's own headline basis). "
         "The CCC publishes no system peak: the 2050 peak above is constructed by scaling the 2024 half-hourly shape uniformly, which preserves 2024's load factor and so ignores "
         "electrified heat and EVs reshaping the profile — the most contestable\nnumber here. 32.55 GW of CCC smart demand flexibility is excluded with its magnitude named. "
         "'Low-carbon dispatchable' is the CCC's own label for gas-with-CCS and/or hydrogen, split not published, carried at published GW, uncosted.",
         fontsize=7.3, ha="left", va="top", color=INK2, linespacing=1.5)

fig.text(0.015, -0.072,
         f"grid-sim {HASH}{DIRTY}  ·  {SCEN_2024} sha256 {sha256(SCEN_2024)[:12]}  ·  "
         f"{SCEN_2050} sha256 {sha256(SCEN_2050)[:12]}  ·  schema v8  ·  demand trace data/packs/2024.sha256  ·  built {STAMP}",
         fontsize=6.6, ha="left", va="top", color=INK2)

out = REPO / "figures/ccc-2050-capacity-bridge.png"
out.parent.mkdir(exist_ok=True)
fig.savefig(out, dpi=200, bbox_inches="tight")
print(f"wrote {out}")
print(f"2024 total {TOTAL_2024:.2f} GW  ->  2050 total {TOTAL_2050:.2f} GW  "
      f"(+{TOTAL_2050 - TOTAL_2024:.2f} GW)")
