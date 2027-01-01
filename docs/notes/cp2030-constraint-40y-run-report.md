# CP2030 constraint time series — run report (implementer, 2026-07-10)

**Status:** package complete, all pins green (branch `cp2030-constraint-40y`,
HEAD `47b71d0` at the time of this report; this task's own commit lands
after it — see the investigation package's Provenance section for scenario
and pinned-test checksums). Serves the work order
`docs/notes/cp2030-constraint-40y-work-order.md` and closes Task 10 of that
programme.

No private communications appear anywhere below.

## 1. What was run

Three scenarios (Task 7 deliverable, unchanged here):
`scenarios/cp2030-3zone-2024wire.toml`, `cp2030-3zone-plannedwire.toml`,
`cp2030-gb-copperplate.toml` — the NESO/DESNZ Clean Power 2030 endpoint
fleet, zonally allocated, on the 3-zone GB family (2024wire, plannedwire) or
a single aggregated GB zone (copperplate), against all 40 years of the
1985–2024 weather record.

Engine surface used: `grid_adequacy::scenario_for_year` (per-year horizon
restriction, made `pub` at Task 8), `load_multi_zone_inputs`, `run_multi`.
120 cells (40 years × 3 variants) were computed once, memoised, and
parallelised across cells with `rayon`; the full suite completes in 0.34 s
in release. Each cell is an independent per-year run — storage
state-of-charge resets at year boundaries (the committed Q4 convention);
the fleet's stores are hours-scale, so this is immaterial to the measured
curtailment, a stated modelling choice rather than a physical claim.

Constrained energy = pooled renewable curtailment
(`RunResult::total_curtailment`), summed across zones. Boundary-binding
periods use the gate-(iii) predicate (reimplemented test-side, matching
`grid-cli`'s `forward_binding`, not a refactor of it): for 2024wire, binding
when the observed forward capability trace is present at that period AND
forward flow reaches 99% of it; for plannedwire (a flat ceiling, no trace),
binding when forward flow reaches 99% of the flat capability over all
periods. Copper plate has no boundaries and no binding row.

## 2. Conventions and their citations

Ten named conventions apply to every number in this study; the full text
(byte-carried from the three scenario headers) is committed at
`investigations/cp2030-constraint-40y/grid-config.txt`. Summary, with the
data-report section that establishes each:

1. **Fleet source** — DESNZ Clean Power Capacity Range midpoints / NESO
   Further Flex and Renewables pathway. `docs/notes/cp2030-data-report.md`
   §4–5.
2. **Fleet zonal allocation** — wind: NESO ES5 Scotland/rest × the
   committed REPD-northing N/S sub-split; non-wind: 2024 zonal proportions
   scaled to the Plan's GB total ("siting inertia"). §9.
3. **PHES ruling** — 2024 pumped-hydro fleet carried unchanged to 2030 (no
   LDES build-out modelled); biases constrained energy UP. §9.3.
4. **Demand shape** — 2024 shape tiled across 40 years (D9 convention).
   §11 (of the tiling task; demand-tiled precedent).
5. **Demand level** — 287 TWh, NESO's "consumer electricity demand"
   boundary; ratio 1.096148298537318 (re-derived from the demand-tiled
   pack, not trusted from memory). §6.
6. **Interconnector/PS/other tiling** — observed-2024 traces tiled across
   40 years (D9 calendar convention). §11.
7. **Wire variant** — named per scenario: 2024wire (tiled observed 2024
   day-ahead limits), plannedwire (ETYS 2025 HT 2030 flat capability, B4 =
   7,313 MW / B6 = 15,354 MW), copperplate (single-zone aggregation, no
   links — the D13 comparator discipline). §10.
8. **Border-clearing/link mechanics** — unchanged single-pass cascade N →
   B4 → S → B6 → E+W; B4-vs-B6 decomposition forbidden.
9. **Quote duty** — direction + pinned totals only; volumes in TWh, no
   constraint-£; weather-year variance reported as a finding.
10. **Pricing** — none; volumes-only study.

Plus the standing lower-bound framing inherited from the D13/3-zone-family
lineage: B5 (Denny–Lambhill) is folded into SSCO, and the dispatcher is a
single-pass rule-based instrument, not a re-optimising one.

## 3. Headline numbers, with basis labels

Constrained (curtailed) renewable energy, TWh, 40 weather years, computed
from the pinned CSV (`python3`, `investigations/cp2030-constraint-40y/
expected/annual_constrained_energy.csv`; median of 40 = mean of the 20th
and 21st sorted values):

| variant | basis | min (year) | median | max (year) |
|---|---|---|---|---|
| 2024wire | today's committed B4/B6, 3-zone, tiled observed limits | 45.163 (2010) | 62.277 | 81.455 (1990) |
| plannedwire | ETYS-2030 HT flat capability, 3-zone | 41.555 (2010) | 58.505 | 78.073 (1990) |
| copperplate | single GB zone, no boundary, D13 comparator discipline | 33.533 (2010) | 51.287 | 72.169 (1990) |

Gaps at the median: 2024wire − plannedwire = **3.772 TWh**; plannedwire −
copperplate = **7.218 TWh**. The ordering `copperplate ≤ plannedwire ≤
2024wire` is the pre-registered property (`ordering_copper_le_planned_le_
2024_every_year`) and it held on all 40 years with zero exceptions — see §5.

## 4. Binding-hours table summary

From `expected/annual_binding_hours.csv` (80 rows, 40 years × 2 wired
variants):

| variant | boundary | range across 40 years |
|---|---|---|
| 2024wire | B4 | 6,111–8,135 half-hourly periods/yr |
| 2024wire | B6 | 1,908–3,133 half-hourly periods/yr |
| plannedwire | B4 | 0–9 half-hourly periods/yr |
| plannedwire | B6 | 0 in all 40 years |

Reading: the ETYS-2030 reinforcement essentially clears both boundaries
under this fleet and dispatch — plannedwire's residual constrained energy
(§3) is therefore predominantly local oversupply curtailment, not wheeling
limits, whereas 2024wire's committed wire binds hard on the northern
boundary (B4) in every one of the 40 years.

## 5. Deviations record

- **Year-filter engine fix (pre-existing, found at Task 7, fixed at Task
  7 review, commit `db48010`).** `scenario_for_year`'s per-year trace
  filter matched `path.contains(&token)` against the whole path string;
  the pack directory `data/packs/tiled-2024/` itself contains the literal
  substring `"2024"`, so filtering for year 2024 matched every year's
  trace file in that pack, not just 2024's. Fixed to match on the
  filename component only. This was a defect in previously-committed
  engine code (Task 5/6), not introduced by this study, but this study's
  scenarios were the first to exercise the collision end-to-end. No
  published number in this package was ever generated with the unfixed
  filter — the fix landed before Task 8's measurement commit.
- **`scenario_for_year` visibility change (Task 8).** Made `pub` and
  re-exported from `grid-adequacy`, so the acceptance test could call it
  directly instead of duplicating its logic. Visibility-only; no
  behaviour change.
- **`energy_budget` trace filter extension (Task 6 review, commit
  `21f034e`).** `scenario_for_year` was extended to filter
  `energy_budget` traces (not just demand/fleet/exogenous-supply/link
  traces) to the target year — needed for multi-zone scenarios with
  budget-constrained entries. Pre-existing to this task's own commits;
  recorded here because it is part of the engine surface this study
  depends on.
- **No ordering violation.** The pre-registered ordering property
  (copperplate ≤ plannedwire ≤ 2024wire constrained energy, tolerance
  1e-9 TWh) held on all 40 years at Task 8's GREEN commit — no STOP-and-
  report finding was triggered, and none of the 120 measured cells needed
  adjudication.

## 6. Open items

- **Trapped-vs-absorption split NOT reported.** The work order asked for
  it "where the conventions allow"; no committed convention in this
  engine distinguishes boundary-trapped from system-absorbed curtailment
  for a single-pass rule-based dispatcher — this is LP-band work,
  flagged rather than improvised.
- **Licence-unclear NESO rows.** Every fleet number sourced only from the
  NESO Clean Power 2030 report/annexes/workbooks (as opposed to the NESO
  Data Portal or the DESNZ Crown-copyright Table 1) carries
  `licence_status=UNCLEAR-NESO-ToC` in the underlying pack
  (`docs/notes/cp2030-data-report.md` §3) — usable for this research
  publication with attribution, flagged for anyone assembling a
  public-facing quote to seek written clarification from NESO or drop
  the number.
- **Demand-boundary wedge.** The 287 TWh "consumer electricity demand"
  figure used throughout this study is 28 TWh below the NESO ES1
  workbook's broader Demand Total (ex-electrolysis, 315.16 TWh); the
  source material does not reconcile the two boundaries, and this study
  picked one (287 TWh) and states which.
- **Per-boundary decomposition** ("the B4 effect proper") remains
  deliberately out of scope, per the quote duty (convention 9).

The site post is a separate cowork/site session and quotes only the pins
committed here (`investigations/cp2030-constraint-40y/expected/*.csv` +
`SHA256SUMS`).
