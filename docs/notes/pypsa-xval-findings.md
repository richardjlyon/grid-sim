# PyPSA cross-validation — findings register

openspec `pypsa-benchmark`, spec `pypsa-cross-validation` (design D4,
D5). One entry per compared quantity that differs. A candidate
mechanism is NOT a disposition: dispositions (our defect / PyPSA-side
defect / formulation choice, with bias direction) are assigned in a
later session after tracing both formulations, and no tolerance may
absorb an entry before its mechanism is verified. Neither engine is
the oracle; 2024 outturn, if cited, is a biased witness (our
conventions were tuned against it, PyPSA's were not).

Basis: Tier 1 first light, 2026-08-03 —
`scripts/pypsa-xval/first-light.md`. Export digest `997e4c5c…9636`
(engine `bc9ffa35…-dirty`; re-export from a clean tree before any
pin). PyPSA 1.2.4 / highspy 1.15.1 / HiGHS `{threads: 1}` /
`compare.py`; our legs: rule-based `grid-cli run` (digest
`779d7444…`), `run_multi_lp` and `run_multi_lp_min_curtailment`
(cyclic boundary) via `grid-adequacy/examples/dump_xval_lp_legs.rs`.

Disposition session: 2026-08-09. Both formulations traced to the D5
standard: our side in `grid-adequacy/src/lp.rs` (objectives, cycling
tie-break), `policy.rs` (D4 rules 2–3 and their owned consequences),
`dispatch.rs` (MERIT_ORDER, CCGT-before-OCGT), `grid-adequacy/src/pricing.rs`
+ grid-core SMP conventions 1–2; PyPSA's side in `compare.py` (cost
objective over the export's marginal-cost series; unpriced generators
cost zero as the export declares) and the run outputs. Numbers
re-verified against `output/` this session: rule-based OCGT runs in
exactly 8 half-hours (1.0986 GWh) with CCGT at 30.0 GW in all 8;
PyPSA nuclear headroom 130.238 GWh; PyPSA offshore spill 5.7254 GWh =
its entire renewable headroom. All seven entries are formulation
choices: no defect found on either side, and no entry is absorbed
into a tolerance by this session (tolerance-setting remains a
separate task under D4). The design question F1 left open — a costed LP
leg — was RESOLVED 2026-08-09 by building it:
`run_multi_lp_min_cost` (`LpObjective::MinCost`, priced on the
exported SRMC, unserved at the harness's 10,000 £/MWh, test
`lp_min_cost.rs`). Result (first-light.md, min-cost section): annual
gas IDENTICAL to the MWh (73,026.751215 GWh both engines), 97.3 % of
half-hours bit-identical, storage duty within ~2 %; residual deltas
are the shared zero-cost degeneracy classes (F4/F5), unchanged.
LP-vs-LP is now sharp on priced dispatch and storage duty, as D3
originally intended.

| # | Quantity | PyPSA | Ours | Mechanism (verified 2026-08-09) | Disposition |
|---|---|---|---|---|---|
| F1 | Per-technology split of our LP legs | merit-ordered on exported SRMC | LP min-curt: nuclear 0.08 TWh, ccgt 134.6 TWh (vertex-determined) | Formulation: D12 objectives carry no SRMC term, so the split across costless plants is solver-vertex-determined (`lp.rs` documents the degeneracy for flows; it applies equally to costless thermal). Consequence: the "sharp LP-vs-LP" comparison of design D3 is sharp only on unserved/feasibility/curtailment, not per-technology dispatch — Tier 1 per-technology comparison currently rests on the rule-based leg. Whether that satisfies the tier's intent, or wants a costed LP objective, is a design question for the disposition session. | **Formulation choice** (2026-08-09). Verified: `LpObjective` is `MinUnserved`/`MinCurtailment` only, no priced objective exists, and `lp.rs` documents vertex-determination for exactly this case. Bias: none on the quantities the LP leg is read for (unserved, feasibility, curtailment); its per-technology split is NOT a model output and must never be compared or toleranced. Consequence stands: Tier 1 per-technology comparison rests on the rule-based leg. Whether Tier 1 also wants a costed LP leg is a design decision left open for Richard — it would make LP-vs-LP sharp on dispatch and storage duty (F6). |
| F2 | Annual gas generation | 73.027 TWh | rule-based 73.451 TWh | Storage arbitrage available only to a cost objective: PyPSA cycles both stores against the SRMC time profile and zero-price free-plant headroom (charge 537.7 GWh, discharge 445.6, loss 92.1) and displaces gas; decomposition closes to +0.514 TWh extra free-plant output − 0.092 loss ≈ −0.424 gas. Rule-based D4 policy charges from renewable surplus only (~none in 2024). | **Formulation choice** (2026-08-09). Verified: D4 rule 2 ("charging draws from surplus only — never from the stack") is normative in `policy.rs`, which already owns the consequence: the rule-based policy cannot pre-charge ahead of scarcity, the LP can. The decomposition closes, so the whole gap is this one mechanism. Bias: rule-based gas is HIGH by ~0.42 TWh (~0.6 % of annual gas) relative to cost-optimal dispatch — conservative for adequacy. Candidate for the known-boundaries list (material: it is the engine's largest systematic energy bias at Tier 1). |
| F3 | OCGT energy | 0 | rule-based 1.10 GWh over 8 half-hours | Foresight: rule-based hits the 30 GW CCGT ceiling in 8 half-hours and reaches for OCGT; PyPSA pre-positions storage. Subcase of F2. | **Formulation choice** (2026-08-09), subcase of F2 (no-foresight D4 policy vs perfect-foresight cost LP). Verified this session against `output/rule-based-2024/dispatch.csv`: OCGT nonzero in exactly 8 half-hours, 1.0986 GWh, CCGT at its 30.0 GW ceiling in all 8 — the mechanism as stated, and `dispatch.rs` documents CCGT-before-OCGT in `MERIT_ORDER`. Bias: rule-based overstates peaker use; negligible in magnitude (0.0015 % of gas energy). |
| F4 | Nuclear / biomass / coal / hydro annual energy; half-hourly correlation | 38.205 / 18.792 / 1.568 / 3.582 TWh; r = 0.958 / 0.248 / 0.882 / 0.073 vs rule-based | rule-based 38.241 / 18.502 / 1.460 / 3.423 TWh | Part-loading allocation across unpriced plant: the export prices gas only (the scenario's `[pricing]` recipe), so these carriers are costless to PyPSA — run at availability ceiling, backed down degenerately in surplus periods (nuclear headroom 130.2 GWh); the rule-based ladder allocates the same slack by its declared order. Deltas sum to the F2 decomposition. | **Formulation choice** (2026-08-09). Verified: the scenario's `[pricing]` block prices ccgt/ocgt only and says so normatively ("technologies not listed carry no SRMC model… never set the price"); `compare.py` costs unpriced generators zero exactly as the export declares; PyPSA nuclear headroom 130.238 GWh confirmed in its output. Both engines allocate the same costless slack by a convention — our declared ladder vs HiGHS's vertex — so the half-hourly split of free plant is not model-determined on the PyPSA side and must not be toleranced (the low biomass/hydro correlations are this artefact, not disagreement). Bias: none directional at annual level beyond F2's; annual deltas ≤ 0.29 TWh and close against F2's decomposition. Annual totals are the comparable quantity. |
| F5 | Renewable curtailment | 5.73 GWh (all offshore wind) | rule-based 0.137 GWh; LP min-curt 0.000 GWh | Degeneracy among zero-cost plants: spilling wind vs backing down unpriced thermal is cost-indifferent to PyPSA, so its 5.73 GWh is a vertex choice, not a model claim; min-curtailment proves 0 attainable. | **Formulation choice** (2026-08-09) — degenerate optimum, no defect on either side. Verified: PyPSA's 5.7254 GWh spill equals its entire renewable headroom and sits beside 130.2 GWh of backed-down-able nuclear, so spill-vs-back-down is cost-indifferent to its objective; our min-curtailment leg proves 0 is attainable on identical inputs. Bias: PyPSA's Tier 1 curtailment figure is vertex slack bounded by free-plant headroom — read it as the interval [0, headroom], never as a point claim, and never tolerance it as one. |
| F6 | Storage duty | PH 229.5/174.4 GWh (7.3 cycles), battery 308.1/271.2 GWh (41.1 cycles) | 0 on all three of our legs | Same mechanism as F2 (cost objective ⇒ arbitrage; our objectives and the D4 rule have no incentive). | **Formulation choice** (2026-08-09) = F2's mechanism applied to storage duty. Verified: D4 rule 2 gives the rule-based policy no arbitrage motive (2024 surplus ~nil), and our LP objectives carry a small cycling tie-break penalty (`lp.rs`) precisely so duty not demanded by feasibility goes to zero — zero duty on our legs is by construction, not an omission that slipped in. Bias: our legs UNDERSTATE storage duty/cycling versus cost-optimal operation; adequacy quantities unaffected at Tier 1 (unserved 0 on all legs). Duty becomes comparable only if a costed LP leg is adopted (see F1). |
| F7 | Marginal prices | mean 77.86 £/MWh, 154 zero-price half-hours | rule-based SMP mean 74.54, 1,074 zero-price half-hours; r = 0.769, MAD 3.39 £/MWh | Price formation differs by construction: LP duals (carrying storage opportunity cost and the shedder cap) vs the Stage 2 price-setter ladder. Design D4 pre-declares prices as the loose quantity (PyPSA's own hindcasts run ~20% error). | **Formulation choice** (2026-08-09), by construction. Verified: grid-core SMP convention 2 prices must-take-only periods at £0 and only SRMC-recipe plant (gas) ever sets the price — hence 1,074 zero half-hours; PyPSA's duals carry storage opportunity cost and the 10,000 £/MWh shedder cap — hence 154 zeros and the +3.32 £/MWh mean. The two are different price definitions answering different questions, not two estimates of one quantity. Bias: rule-based SMP LOW in surplus-adjacent periods. D4 pre-declares prices the loose quantity; compare shape (r, MAD), never levels tightly. |

Note (21 December 2026, F-16): the least-unserved leg's split between technologies, its curtailment and its store flows were never determined by that run (the optimiser is indifferent to them). The library now hands that leg back as unserved energy only, and the example writes unserved energy only for it. Where this note or `scripts/pypsa-xval/first-light.md` quotes that leg's gas figures (272.3 TWh), read them as the vertex the solver stopped at, not as a result.

Exact agreements at first light (no entry): unserved energy (0 = 0),
onshore wind, solar, all exogenous traces (pinned by construction);
offshore wind exact but for F5's spill; gas half-hourly correlation
PyPSA~rule-based r = 0.9981.

## December 2026: re-run on the corrected model, and nuclear's floor

Run on the Mac Mini, PyPSA 1.2.4, highspy 1.15.1, Python 3.12 (lock file
frozen). Record: aios-harness#327.

**20 December, at `bdc6bf9`.** Tier 1 gas is unchanged at 73,026.751 GWh on
both engines. Tier 2 backup moves with the model (2010: 141.8 to 148.1 GW;
1985 to 1987: 146.6 to 159.3 GW) and still matches PyPSA at every step.

**20 December, at `435d05c`: the export now carries nuclear's floor.** The
scenarios give nuclear a `minimum_output` of 0.96. The export handed PyPSA
no floor, so the comparison could not see it. `generators-p_min_pu.csv` now
has a column for any plant with a minimum output, that share of its ceiling
(test `export_pypsa.rs`; 2024 export digest `c498bbf7…` to `ceeed6b8…`).
`compare.py` and `bisect_capacity.py` read the column already. The 2024 leg,
before and after:

| 2024, GWh | PyPSA before | PyPSA with the floor | Ours, rule-based | Ours, cost-optimal |
|---|---|---|---|---|
| Gas (CCGT) | 73,026.751 | 73,026.751 | 73,449.613 | 73,026.751 |
| Nuclear below its ceiling | 130.2 | 8.6 | 11.2 | 0 |
| Offshore wind spilled | 5.7 | 51.1 | – | – |
| All free plant below its ceiling (F4, F5) | 148.2 | 148.2 | – | 149.5 as curtailment |

Gas does not move, because nuclear costs nothing and runs at its ceiling
whenever gas is on. What moves is finding F4: PyPSA used to turn nuclear
down by 130 GWh in surplus half-hours, which the floor now forbids, so it
turns down biomass, coal, hydro and wind instead. Its nuclear figure is now
within 3 GWh of the rule-based engine's. Our own optimiser already had the
floor (`lp.rs`), and its 2024 legs are unchanged.

Not done: `uc_runs.py` replaces nuclear with whole units that have their own
minimum (0.50 when on), so the unit-commitment runs do not use the 0.96
floor. Their parameters are still the provisional set.
