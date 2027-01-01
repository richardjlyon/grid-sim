# PyPSA audit — declared worst spans (D5)

openspec `pypsa-audit-programme` task 4.1. The span definition is
design D5's, verbatim: the worst contiguous three years is **the
maximum three-year rolling sum of rule-based unserved energy at the
reference fleet**, computed from our own diagnostics before the sweep
runs (declared mild circularity: our engine nominates the
battleground, both engines fight on it).

Computed 2026-08-09: rule-based `grid-cli run` on
`scenarios/ccc-cb7-bp-2050-40y-heated.toml` (engine tree `3dad931`),
per-calendar-year unserved energy aggregated from the half-hourly
dispatch, all 40 weather years 1985–2024.

- **Worst single year: 2010** — 79,434 GWh unserved (next: 1987 at
  72,031; the full per-year table is reproducible from the run above).
  Consistent with the design's prior candidate (the January 2010
  cold-calm block).
- **Worst contiguous three-year span: 1985–1987** — 178,003 GWh
  rolling-sum unserved. NOT the span containing 2010 (2009–2011 sums
  166,417): the design's candidate guess is overruled by its own
  declared metric, which is the point of declaring the metric first.
- The third D5 span (longest span PyPSA solves inside a recorded
  wall-clock budget) is task-time for the Tier 2 run and recorded
  with its result.

The 2022 Dunkelflaute year sums 40,097 GWh — unexceptional at annual
grain on this fleet; it remains a Tier 3 (hard-year UC) candidate on
its within-year severity, which annual sums do not measure.
