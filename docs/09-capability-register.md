# 09 — Capability Register

**PyPSA release surveyed:** 1.2.4 (released 2026-06-27, verified against
PyPI and the PyPSA documentation). **Survey date:** 2026-08-03.

One row per PyPSA capability area, each with exactly one disposition:
**have**, **want**, or **don't want**. Every *have* names where the
capability lives in this workspace (verified against the crate sources).
Every *want* names the research question (`07-research-syllabus.md`) it
serves — a want serving no question is recorded as don't-want, so the
roadmap cannot grow by feature envy. Every *don't want* names its reason:
out of scope per the vision (`01-vision.md`), covered by a stated model
boundary (`05-validation.md`), or in conflict with the credibility
strategy.

**This register is not a work order.** A want becomes buildable only
through its own OpenSpec change, linked from its row once it exists; the
register itself carries no implementation detail. Re-surveying against a
new PyPSA release is a conscious act: update the header and re-check every
row in one recorded commit.

## The register

| PyPSA capability area | Disposition | Justification |
|---|---|---|
| Economic dispatch | **Have** | Two independent implementations, by design (ADR-6): chronological zero-foresight merit-order dispatch (`grid-adequacy::dispatch`, `grid-adequacy::multizone`, storage rules in `grid-adequacy::policy`) and a whole-horizon perfect-foresight LP on HiGHS (`grid-adequacy::lp`). Headline results are reported under both; the gap is a published finding. |
| Unit commitment | **Don't want** | Stated model boundary: the dispatch engine has no unit commitment, ramp limits, or minimum stable generation (`grid-adequacy::dispatch`, rule 3; boundary listed with the rule-based simplifications in `05-validation.md`). The boundary's cost is being *measured* on the hard years via the pypsa-benchmark Tier 3 cross-validation rather than built into the engine — converting an unbounded caveat into a bounded one without adding a MILP the adequacy question does not need. |
| Capacity expansion (single period) | **Have** | By a deliberately different formulation: bisection sizing of the designated store for zero unserved energy under both dispatch legs (`grid-adequacy::solve`), brute-force parameter sweeps with full response surfaces kept, never just optima (`grid-adequacy::sweep`, ADR-10), and the delivered-cost stack over any completed run (`grid-adequacy::costs`). The choice of response surfaces over a single least-cost point is part of the credibility strategy: the whole trade-off space is published, not one optimiser's answer to one objective. |
| Capacity expansion (multi-period / pathway planning) | **Don't want** | Conflicts with the credibility strategy. The tool *evaluates* published pathways — NESO FES, CCC, Royal Society — on the opponent's own build schedules ("critics argue with NESO, not with us", `01-vision.md`; pathway evaluation lives in `grid-stability::pathway` and `grid-core::pathways_published`). Optimising our own investment timeline would replace the defended assumption set with a contestable one. |
| Network (line/link) expansion | **Don't want** | Out of scope per the vision: "not a network/power-flow model" (`01-vision.md`); no intra-GB network model is a stated boundary (`05-validation.md`), with a single GB constraint-cost approximation (ADR-12) covering the B6/Scottish-wind gap. There is no network to expand. |
| Security-constrained dispatch (N-1, SCLOPF) | **Don't want** | PyPSA's N-1 is a network-contingency constraint on line outages, and there is no network model here (above). The N-1 question this project actually asks — does the system survive losing its largest infeed? — is frequency-domain physics, answered by the stability engine's swing-equation event simulation (`grid-stability::swing`, `grid-stability::pathway`), which PyPSA cannot ask at all (see closing section). |
| Sector coupling | **Have** | Bounded to the couplings the research questions need, as demand overlays and storage parameters rather than a general multi-carrier network: electrified heat with temperature-dependent COP (`grid-core::heating`, portfolio sweeps in `grid-adequacy::heating_mix` — Q5, Q11), electric-vehicle transport demand on the same temperature record (`grid-core::ev` — Q12), and hydrogen as a storage round-trip efficiency in the storage portfolio (`grid-core::scenario`, Module 4). |
| Stochastic optimisation | **Don't want** | Conflicts with the credibility strategy: real weather years, run explicitly and reported as full distributions (the Q4 per-year batch machinery in `grid-adequacy::sweep`), not probability-weighted scenario optimisation. Scenario probabilities are exactly the cherry-pickable assumption the strategy exists to exclude (`01-vision.md`, defences 2 and 3). |
| Modelling-to-generate-alternatives (MGA) | **Don't want** | Redundant under ADR-10: sweeps keep the full response surface, so the near-optimal region is published in its entirety for the dimensions studied. MGA is a sampling shortcut for models whose full surface is unaffordable; adopting it here would trade a complete published surface for a sampled one. |
| Rolling-horizon optimisation (myopic foresight) | **Don't want** | Conflicts with the dual-policy credibility strategy (ADR-6): results are reported under the two honest bookends — zero foresight (`grid-adequacy::policy`) and perfect foresight (`grid-adequacy::lp`) — and the gap between them is itself a finding. An intermediate foresight window imports tuning assumptions a critic can attack, which is the stated reason the rule-based policy has none. |
| Temporal and spatial clustering | **Don't want** | Temporal aggregation destroys the sequential storage dynamics — multi-week Dunkelflaute drawdowns, multi-year recharge — that are the tool's central subject (Module 3); the engine exists to run the full half-hourly record precisely because clustered years hide the binding events. Spatial resolution is a stated boundary, not an algorithmic reduction: GB plus 3–4 aggregated counterparty zones (`05-validation.md`). |
| AC and DC power flow | **Don't want** | Out of scope per the vision: "not a network/power-flow model" and not an electromagnetic transient simulator (`01-vision.md`). Adequacy is energy balance at half-hourly resolution; stability is aggregate frequency dynamics — neither needs a load-flow solution. |
| Global and policy constraints (e.g. emissions caps) | **Want** | Q3 (`07-research-syllabus.md`): the cost of the last 10% — sweep a carbon constraint and chart £/tonne abated as the constraint tightens toward 100%. No OpenSpec change yet; this row links it when one is opened. |
| Interchange formats | **Have** | Scenario files as versioned TOML with schema migration rules (`grid-core::scenario`), data packs as checksummed Parquet traces (`grid-core::trace`), run outputs as CSV/Parquet with the three reproducibility identifiers embedded (`grid-cli::run`). A deterministic export in PyPSA's own CSV layout (`grid-cli export pypsa`) is being added by the pypsa-benchmark change for the cross-validation harness. |

## What PyPSA does not have: frequency dynamics

Confirmed absent from PyPSA 1.2.4: no swing equation, no inertia
dynamics, no frequency-stability simulation of any kind. Early 2016
releases listed dynamic frequency modelling as planned; it was never
implemented, and neither the current documentation nor the feature list
mentions it. PyPSA answers adequacy-shaped questions only.

The stability engine is therefore this project's differentiator, not a
gap to close: aggregate system inertia derived from dispatched
synchronous plant (`grid-stability::inertia`), single-bus swing-equation
loss-of-infeed simulation with RoCoF, frequency nadir, response services
and LFDD staging (`grid-stability::swing`), and the Q8 pathway runner for
largest survivable loss over time (`grid-stability::pathway`). There is
nothing to cross-validate against PyPSA here; ANDES is the open tool in
that space and is out of scope for this change.
