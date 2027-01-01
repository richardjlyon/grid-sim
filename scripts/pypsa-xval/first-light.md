# PyPSA cross-validation — Tier 1 first light (SCRATCH DRAFT)

Status: first light only (openspec `pypsa-benchmark` tasks 3.1–3.3).
No tolerances are set here (design D4: tolerances are mechanism-gated,
a later task); every discrepancy below is entered in
`docs/notes/pypsa-xval-findings.md` with its candidate mechanism and NO
disposition. Numbers are one run each; nothing here is pinned yet.

## Identity

- Scenario: GB-2024-reference (sha256 `34164ad9…c8c5a`), 17,568
  half-hours, single zone.
- Export digest: `997e4c5c508006bec08d1f7922ea5bee554961922b35fec31e19deacf9bc5636`
  (engine `bc9ffa35…-dirty` — the working tree carried the uncommitted
  harness files; re-export from the committed tree before pinning).
- PyPSA 1.2.4, highspy 1.15.1, solver HiGHS, options `{threads: 1}`,
  harness `scripts/pypsa-xval/compare.py` (uv-locked). Harness
  addition: one load-shedding generator (10,000 £/MWh) — never ran.
- Our legs: rule-based (`grid-cli run`, result digest `779d7444…`),
  perfect-foresight LP min-unserved and min-curtailment
  (`grid-adequacy/examples/dump_xval_lp_legs.rs`, cyclic boundary).
- Runtimes: PyPSA solve 1.8 s; both our LP legs together 3.3 s;
  rule-based run seconds. No compute-budget issue at Tier 1.

## The headline shape

The sharp LP-vs-LP comparison (design D3) is sharp only on the
quantities our LP objective actually determines: **unserved energy
(0 = 0, exact), feasibility, and curtailment under min-curtailment
(0 vs PyPSA's 5.7 GWh, degenerate — see F5)**. Per-technology
dispatch is NOT model-determined on our side: the D12 objectives carry
no SRMC term, so the split across costless thermals is
solver-vertex-determined (documented in `grid-adequacy/src/lp.rs`),
while PyPSA merit-orders on the exported SRMC series. For
per-technology quantities the informative comparison at Tier 1 is
therefore **PyPSA vs the rule-based leg** (whose ladder is
merit-ordered), with the LP legs bounding feasibility. That inversion
of the design's expectation is itself recorded as finding F1.

## Annual energies, TWh

| Quantity | PyPSA | Rule-based | Our LP (min-curt) | Our LP (min-unserved) | Finding |
|---|---|---|---|---|---|
| Gas generation (ccgt+ocgt) | 73.027 | 73.451 | 134.597 | 272.304 | F1, F2 |
| — of which OCGT | 0.000 | 0.0011 | 1.901 | 8.784 | F3 |
| Gas burn, TWh-th (η 0.4893/0.349) | 149.25 | 150.12 | — | — | F2 |
| Nuclear | 38.205 | 38.241 | 0.084 | 38.335 | F1, F4 |
| Biomass | 18.792 | 18.502 | 0.286 | 18.803 | F1, F4 |
| Hydro | 3.582 | 3.423 | 0.081 | 3.583 | F1, F4 |
| Coal | 1.568 | 1.460 | 0.028 | 1.569 | F1, F4 |
| Offshore wind | 45.579 | 45.585 | 45.585 | 45.585 | F5 |
| Onshore wind | 37.025 | 37.025 | 37.025 | 37.025 | exact |
| Solar | 13.950 | 13.950 | 13.950 | 13.950 | exact |
| Exogenous (imports/PS/other) | 36.048 | 36.048 | 36.048 | 36.048 | exact (pinned) |
| Unserved energy | 0 | 0 | 0 | 0 | exact |
| Renewable curtailment, GWh | 5.73 | 0.137 | 0.000 | 199,518* | F5 |

\* min-unserved has no anti-waste term at all: it runs everything and
dumps 199.5 TWh into the curtailment slack — expected from the
objective, not a finding (the oracle answers feasibility only).

Note (21 December 2026, F-16): the min-unserved column's gas and other
per-technology figures, and its curtailment, were
never determined by that run. The library now returns unserved energy only for that leg, and the
example writes unserved energy only. Read the column as the vertex the
solver stopped at, not as a result.

Monthly: PyPSA gas is below rule-based gas in every month except July
(−7 to −93 GWh/month; tables in
`output/pypsa-2024/monthly_generation_by_carrier.csv` vs
`output/rule-based-2024/monthly_mix.csv`), consistent with F2's
storage-arbitrage mechanism operating year-round.

## Storage duty (F6)

| Store | PyPSA charge/discharge, GWh | Cycles | Rule-based | Our LPs |
|---|---|---|---|---|
| Pumped hydro | 229.5 / 174.4 | 7.3 | 0 / 0 | 0 / 0 |
| Battery | 308.1 / 271.2 | 41.1 | 0 / 0 | ~0 / ~0 |

## Half-hourly dispatch and prices

- Gas dispatch correlation: PyPSA~rule-based **r = 0.9981**;
  PyPSA~LP-min-curt r = 0.9898 (min-unserved is constant-at-cap,
  correlation undefined).
- Per-technology correlation PyPSA~rule-based: nuclear 0.958,
  coal 0.882, biomass 0.248, hydro 0.073 — the low ones are the
  free-plant part-loading allocation, F4.
- Marginal prices (F7): PyPSA mean 77.86 £/MWh (0 to 104.91) vs
  rule-based SMP mean 74.54 (0 to 108.29); correlation 0.769; mean
  absolute difference 3.39 £/MWh. PyPSA prices at zero in 154
  half-hours vs 1,074 for the rule-based price-setter. Design D4
  pre-declares prices as the loose quantity.

## Candidate mechanisms (details in the findings note)

- **F1 — our LP is cost-blind by construction** (D12: objectives are
  unserved/curtailment, no SRMC term), so its per-technology split is
  vertex-determined. Formulation choice, already documented in
  `lp.rs`; makes the LP leg unusable for per-technology comparison as
  Tier 1 is currently framed.
- **F2 — storage arbitrage is available only to a cost objective.**
  PyPSA cycles the stores against the SRMC time profile and zero-price
  headroom (charge 537.7, discharge 445.6, loss 92.1 GWh) and buys
  back −0.424 TWh of gas; the decomposition closes: free plants +0.514
  TWh (biomass +0.290, hydro +0.159, coal +0.108, nuclear −0.036),
  storage loss −0.092, net −0.42 ≈ the gas delta. Rule-based D4 policy
  charges only from renewable surplus, of which 2024 had ~none.
- **F3 — OCGT**: rule-based burns 1.1 GWh of OCGT in the 8 half-hours
  where CCGT hits its 30 GW ceiling with no foresight; PyPSA
  pre-positions storage instead.
- **F4 — part-loading allocation across unpriced plant**: nuclear,
  biomass, coal and hydro are exported without SRMC (the scenario
  prices gas only), so PyPSA runs them at ceiling and part-loads
  degenerately when residual demand is short; the rule-based ladder
  allocates the same slack by its own order.
- **F5 — degenerate spill**: with several zero-cost plants, spilling
  5.7 GWh of offshore wind vs backing down nuclear is
  cost-indifferent to PyPSA (vertex choice); min-curtailment shows 0
  is attainable.
- **F6 = F2** applied to storage duty.
- **F7 — price formation differs by construction**: LP duals
  (with storage opportunity cost) vs the Stage 2 price-setter ladder.

Nothing at first light is UNEXPLAINED at annual level; F1–F7 all carry
candidate mechanisms, none yet verified to the D5 standard (tracing
both formulations), and none dispositioned.

## The min-cost leg (2026-08-09, F1's follow-up)

`run_multi_lp_min_cost` (lp.rs `LpObjective::MinCost`) prices the LP on
the same SRMC series the export feeds PyPSA, with unserved at the
harness's 10,000 £/MWh — the same objective PyPSA minimises, so the
LP-vs-LP comparison is now sharp on priced dispatch and storage duty.
One run, `output/lp-legs/lp_min_cost_GB.csv`, against
`output/pypsa-2024-linkfix`:

- **Gas: annual energy IDENTICAL to the MWh** (73,026.751215 GWh both
  engines, delta 0.000 MWh over 73 TWh); half-hourly gas bit-identical
  (< 1 kW) in 17,087 of 17,568 half-hours (97.3 %), r = 0.9974,
  mean |Δ| 63 MW. The 481 differing half-hours are storage-timing
  swaps within equal-price runs (max single-period swap 7.5 GW) —
  the shared degeneracy class, netting to zero energy.
- **Storage duty now matches** (was F6's 0-vs-everything):
  PH 226.6/172.2 GWh vs PyPSA 229.5/174.4; battery 303.3/266.9 vs
  308.1/271.2 — within ~1–2 %, the same timing degeneracy.
- **OCGT 0 = 0**, unserved 0 = 0.
- **Free-plant split degenerate as predicted** (F4/F5 unchanged): our
  vertex runs unpriced plant at ceiling and curtails 149.5 GWh; PyPSA
  backs down ~142.5 GWh of unpriced plant and curtails 5.7. Same
  disposal, different corner of the same optimal face — both engines'
  totals close against the shared free headroom.

Verdict: with the objectives aligned, the two implementations agree on
everything the objective determines, to solver precision. The
formulation is cross-validated; the residual differences are exactly
the documented degeneracy classes, none of them model claims.

## Post-first-light correction (2026-08-04)

Adversarial review of the audit-programme proposal found a latent defect
in the exporter's link form: one bidirectional lossy PyPSA link applies
`efficiency` only in the p0→p1 direction, so reverse flow would have
conjured free energy on the PyPSA side. The exporter now emits two
antiparallel one-way links per interconnector (loss both ways, as the
engine applies it); export digest re-pinned 997e4c5c… → c498bbf7….
The 2024 run was repeated against the corrected export: annual
per-carrier results are byte-identical and the objective agrees to
13 significant figures (5904152.393259879 → …884) — the defect was
genuinely latent in the single-zone Tier 1 and no first-light number
changes. It would have corrupted every multizone comparison; the fix
predates the first one.
