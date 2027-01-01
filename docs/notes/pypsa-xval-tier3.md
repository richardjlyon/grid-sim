# PyPSA cross-validation — Tier 3 (the unit-commitment bound)

openspec `pypsa-audit-programme` 4.6. Run 2026-08-10, PROVISIONAL:
the UC parameter set is the assistant-adopted table of
`docs/notes/pypsa-xval-uc-params.md`, pending Richard's sign-off; the
known-boundaries statement in docs/05 is deliberately NOT updated
until that sign-off — these numbers should not harden into the
validation story with unratified inputs.

## Method

`scripts/pypsa-xval/uc_runs.py` on the Tier 2/3 exports
(`xval-ccc-2050-2010`, digest `88235727…a9bb`;
`xval-ccc-2050-2022`, digest `4aee9332…b1d3`): the same year solved
twice under identical horizon treatment (8-day rolling windows, 1-day
overlap, storage carried, non-cyclic, initial store full), once as a
plain LP (UC off — the engine's own boundary) and once as a MILP with
29 integral committable units (UC on; HiGHS, mip_rel_gap 0.5 %,
threads 1). The delta is the measured per-year worth of the engine's
no-UC boundary on the hard years. Explicitly NOT a forty-year bound.

## Results (GWh)

| Year | Quantity | UC off | UC on | Delta |
|---|---|---|---|---|
| 2010 | unserved | 57,950.0 | 57,973.8 | **+23.8 (+0.04 %)** |
| 2010 | renewable curtailment | 67,588.7 | 92,509.0 | +24,920 (+37 %) |
| 2010 | storage discharge | 42,154.0 | 40,503.5 | −1,650 (−3.9 %) |
| 2022 | unserved | 27,482.5 | 27,506.7 | **+24.2 (+0.09 %)** |
| 2022 | renewable curtailment | 110,601.7 | 144,197.0 | +33,595 (+30 %) |
| 2022 | storage discharge | 37,805.3 | 36,434.1 | −1,371 (−3.6 %) |

Wall-clock: UC-off ≈ 16 s/year; UC-on ≈ 200 s/year.

## Reading

- **Adequacy is insensitive to the boundary.** On the two hardest
  years in the record, adding minimum-stable-generation and min
  up/down constraints moves unserved energy by ~24 GWh/yr — four
  parts in ten thousand of the shortfall. The scarcity periods that
  drive the headline requirement have every unit committed and needed;
  commitment constraints bind elsewhere. The engine's no-UC
  simplification is measured, on these years, as ~0.04–0.09 % on its
  headline quantity.
- **Curtailment is NOT insensitive.** Must-run floors force committed
  plant through surplus periods and spill an extra ~25–34 TWh/yr of
  renewables on these years (and cut storage cycling ~4 %). Any
  future claim built on CURTAILMENT magnitudes on hard years must
  carry this bound; adequacy claims need not.
- Caveats, all load-bearing: provisional parameters (the LCD
  peaker-vs-CCGT class choice is the sensitive one — a CCGT-class
  re-run is one constant away); 20-unit clustering coarsens min-load
  granularity; 0.5 % MILP gap; per-year on two named years, nothing
  said about the other 38.
