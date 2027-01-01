# PyPSA cross-validation — Tier 2 (bisection against bisection)

openspec `pypsa-audit-programme` 4.2–4.3, design D5; spans declared
first in `docs/notes/pypsa-xval-spans.md`. Run 2026-08-09.

## What was compared

The headline discipline, mirrored exactly in both engines: fix a
candidate capacity of the CCC fleet's deep backup
(`low_carbon_dispatchable`), ask whether a zero-unserved dispatch
exists over the whole span, bisect to the minimum feasible capacity.
Identical brackets (doubling from declared 38.28 GW), identical
tolerances (0.1 GW abs / 1e-3 rel), whole-horizon cyclic storage on
both sides.

- Ours: `grid-adequacy/examples/bisect_backup_lp.rs` (`run_multi_lp`,
  feasible ⇔ total unserved ≤ 1e-9 GWh).
- PyPSA: `scripts/pypsa-xval/bisect_capacity.py` on the span exports
  (feasible ⇔ shedder energy ≤ 1e-6 GWh — sits above HiGHS's primal
  tolerance at this scale; asymmetry recorded, and immaterial: no
  probe landed between the two thresholds).

Scenarios/exports: `scenarios/xval-ccc-2050-2010.toml` (17,520
periods; export digest `88235727…a9bb`) and
`scenarios/xval-ccc-2050-8587.toml` (52,560 periods; export digest
`e3f3fab3…a5f1`), horizon-restricted copies of
`ccc-cb7-bp-2050-40y-heated.toml`. PyPSA 1.2.4 / highspy 1.15.1 /
HiGHS `{threads: 1}`.

## Results

| Span | Ours (GW) | PyPSA (GW) | Agreement |
|---|---|---|---|
| 2010 (worst year) | 141.755625 | 141.755625 | identical probe path; per-probe unserved agrees to ~12 s.f. (e.g. 56,954.31170988846 vs …0988850 GWh at 38.28 GW) |
| 1985–87 (worst 3-year span) | 146.61539062500003 | 146.61539062500003 | identical probe path; per-probe unserved agrees to ~12 s.f. (e.g. 126,770.95171300224 vs …1300250 GWh at 38.28 GW) |

Context, not a comparison: the committed 40-year rolling-LP bookend
pins the whole-record requirement at 147 GW — the worst 3-year span
alone carries nearly all of it, which is what the span declaration
predicted.

The D5 wall-clock-budget span: the 3-year span solves in minutes per
probe on the reference hardware (Apple Silicon, single-threaded
HiGHS); no budget was binding at Tier 2 scale. The longest-span
question only bites beyond ~7 years (the LP variable cap); recorded
here so the third span's absence is a statement, not an omission.

## What this defends, verbatim from design D3

What this defends: the formulation of the minimum-storage/backup
question. What it does not defend: the 40-year headline number, which
remains anchored by our internal dual-policy bookends and outturn
validation.
