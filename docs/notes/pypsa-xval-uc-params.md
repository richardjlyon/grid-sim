# PyPSA audit Tier 3 — unit-commitment parameters (PROVISIONAL)

openspec `pypsa-audit-programme` 4.6. Status: **PROVISIONAL — adopted
by the assistant 2026-08-10 to unblock the runs, pending Richard's
sign-off.** Every value below is a modelling assumption about plant
flexibility, not a measurement; the driver
(`scripts/pypsa-xval/uc_runs.py`) takes them as explicit constants so
a revision is a one-line change and a re-run.

## The question the parameters serve

The engine dispatches thermal plant with no unit commitment: no
minimum stable generation, no minimum up/down times, no start-up
behaviour (a declared docs/05 boundary). Tier 3 measures what that
omission is worth on the hardest years by running the same fleet in
PyPSA with UC off and UC on and reporting the per-year delta in
unserved energy, curtailment and storage duty. The bound is labelled
per-year on the hard years — explicitly not a forty-year bound.

## Adopted parameter set

Fleet: CCC CB7 2050 (the Tier 2 scenarios). `other_generation`
(5.5 GW aggregate of miscellaneous plant) stays non-committable —
it is not a named technology and inventing unit structure for an
aggregate would be noise dressed as rigour.

| Technology | Capacity | Units modelled | Min stable (per unit) | Min up / down |
|---|---|---|---|---|
| nuclear | 10.98 GW | 7 × 1.57 GW (EPR-class) | 50 % | 24 h / 24 h |
| beccs | 1.29 GW | 2 × 0.65 GW | 50 % | 8 h / 8 h |
| low_carbon_dispatchable | 38.28 GW | 20 × 1.91 GW | 20 % | 1 h / 1 h |

Rationale and provenance (to be hardened at sign-off):

- **Nuclear 50 % / 24 h**: typical PWR technical minimum ~50 % with
  conservative cycling discipline (Agora Energiewende, *Flexibility in
  thermal power plants*, 2017; EDF load-following envelopes go lower,
  so 50 % is the cautious side of the published range — it can only
  ENLARGE the measured UC effect, which is the honest direction for a
  bound this project's critics would probe).
- **BECCS 50 % / 8 h**: steam plant with post-combustion capture;
  capture stability floors reported around 40–60 % load in the
  flexible-CCS literature (IEAGHG flexible operation studies). 1.29 GW
  is small; this row cannot drive the result.
- **LCD 20 % / 1 h**: NESO FES names the pathway's deep backup a
  hydrogen TURBINE — peaker-class (OCGT-like) minimum load ~20 % and
  fast cycling (Agora 2017 OCGT class). The CCGT-class alternative
  (40–50 % min load, longer cycles) would bite far harder; it is the
  single most result-sensitive choice here and is exposed as a
  constant in the driver for a sensitivity re-run.
- **Start-up costs: zero.** The measured bound is about feasibility
  and dispatch-shape constraints (min load, min up/down), not cost;
  adding speculative £/start figures would move dispatch for reasons
  the report cannot source. Stated openly.
- **Unit clustering**: the MILP needs integral units; the counts above
  keep the weekly-window MILP tractable (≈ 29 committable units).
  Granularity is declared beside the result: bigger units mean
  coarser min-load steps, another reason the delta is a bound, not a
  point.

## Run conventions

- UC-on and UC-off run under IDENTICAL horizon treatment (weekly
  rolling windows, storage state carried, non-cyclic, initial store
  full — the audit design D4 year-run convention), so the delta
  isolates unit commitment from foresight.
- Solver: HiGHS, single thread; MILP gap recorded in the output.
- Years: 2010 (worst by the declared metric) and 2022 (the
  Dunkelflaute year, design candidate).
