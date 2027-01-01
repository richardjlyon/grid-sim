# Academic papers programme — plan and outlines

Drafted 2026-07-03 (supervisor, at Richard's request). Eleven papers:
one per extension question Q1–Q10 (`docs/07-research-syllabus.md`),
co-authored with Kathryn Porter (Watt-Logic) subject to her acceptance,
plus a solo methods/software paper on the simulator itself. The core
modules M1–M7 are not separate papers; each module's artefact feeds the
Q-paper that uses it.

## Cross-cutting strategy (applies to every paper)

1. **Publication-rules discipline carries over.** Every number quoted
   in a paper is already pinned by a regression test or gets pinned
   before submission (docs/05 rule; the standing rules in the Stage 2,
   3, 4 and 6 run reports bind the wording — e.g. "gas sets the price
   ~97 %" is not printable unqualified; Q8 crossings only as
   conditional recovery dates; Module 6 counts never without the
   market-only caveat; decomposition splits never without the window).
   Each paper plan below names its binding rules.
2. **Reproducibility as a selling point.** Every figure in every paper
   is `f(scenario file, data-pack checksum, engine git hash)` — the
   paper's artefact set ships as scenario TOMLs + manifests + the
   engine tag. This is unusual in the field and should be stated in
   every methods section; it is also the methods paper's thesis.
3. **Data/licence posture per paper.** All packs are licence-clean by
   construction (D1): ERA5 CC-BY 4.0, NESO Open Data Licence
   (attribution "Supported by National Energy SO Open Data" where FES
   data is used), Elexon BMRS, ONS OGL. ENTSO-E: derived aggregates
   publishable with acknowledgement; the non-CC-BY raw items are not
   redistributed (already the pack posture).
4. **Standing limitations paragraph** (adapt per paper): end-2024 fleet
   CFs applied across weather years ("fleet X in year Y's weather");
   2024-tiled demand (until Q5's heating overlay); no network model
   (ADR-12 B6 approximation); rule-based zero-foresight storage
   dispatch (perfect-foresight LP arrives Stage 7 — the gap itself is
   a reported finding); no min-stable generation / must-run in
   dispatch (the UNCONSTRAINED caveat).
5. **Authorship and disclosure decisions for Richard:** (a) invite
   Kathryn per paper or to the series (recommend the series, with
   per-paper opt-in — her strengths are market/policy framing,
   capacity-market and CfD/REMA context, industry data sanity checks);
   (b) whether to disclose AI-assisted engineering in the methods
   paper (recommend yes, briefly, in the software paper only);
   (c) open-sourcing the engine — required for JOSS/SoftwareX, and the
   strongest reproducibility claim, but interacts with the book/phase-2
   strategy. The methods paper's venue choice hinges on this.
6. **Sequencing** follows engine readiness (below). Wave 1 can be
   drafted now; each later wave unlocks as its stage tags.

## Readiness waves

| Wave                    | Papers                                                                                            | Gate                                 |
| ----------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------ |
| 1 (now)                 | P-Q4, P-Q10, P-Q2, P-Q8, P-methods                                                                | Stages 1–4, 6 tagged; results pinned |
| 2 (small work packages) | P-Q1 (ELCC runner), P-Q7 (nuclear availability profiles), P-Q6 (DSR activation, D4 deferred work) | days-scale engine/data packages each |
| 3 (Stage 5)             | P-Q5 gains the EU temperature data; M5 strengthens P-Q1/Q4 with import counterparties             | Stage 5 tagged                       |
| 4 (Stage 7)             | P-Q3, P-Q9; M4/M7 costing retrofits into earlier papers' discussion sections                      | Stage 7 tagged                       |
| 5 (heating overlay)     | P-Q5                                                                                              | the one genuinely new subsystem      |

Recommended submission order: Q4 → Q10 → Q8 → Q2 → methods → then by
wave. Q4 is the methodological flagship (weather-record length), Q10
the policy-salient one, Q8 the technically distinctive one.

---

## P-methods — "grid-sim: a deterministic, two-timescale,

## test-pinned simulator of the GB electricity system"

**Authors:** Richard (solo; AI-assistance disclosure here if adopted).
**Venue:** SoftwareX or JOSS if open-sourced; else Environmental
Modelling & Software (methods-paper form, code-availability statement).
**Thesis/contribution:** (1) coupled adequacy (half-hourly chronological
dispatch, 40-year ERA5-derived weather record) and stability
(swing-equation event simulation) engines where stability consumes
adequacy dispatch directly; (2) a reproducibility discipline unusual in
energy modelling — results are a pure function of (scenario hash,
data-pack checksums, engine git hash), enforced by pinned-digest
regression tests, honesty gates and adversarial review; (3) validation
against 2024 GB outturn (gas +0.91 %, mix r 0.997) and the 9 Aug 2019
frequency event (nadir within 6 mHz at both official inertia bounds).

**Outline:**

1. Motivation: the gap between policy-grade GB studies (opaque,
   single-year, irreproducible) and what a teaching/research instrument
   needs.
2. Architecture: two-timescale split (ADR-2), workspace crates, newtype
   unit system (dimensional bugs as compile errors), strict versioned
   scenario schema with migration discipline (v1→v2→v3 case study).
3. Data pipelines: ERA5 derivation with calibration honesty bands,
   licence-clean pack construction, checksummed manifests, the
   cross-source seam audit (ARCO vs Earthmover ≤3.7e-5).
4. Validation and honesty machinery: staged acceptance tests, kill
   criteria, the circularity inventory concept (Stage 1's FUELHH
   `other` wedge disclosure as worked example), pinned regression
   tests as the publication gate.
5. The stability engine: kinetic-energy-exact swing integrator,
   analytic gate, Aug-2019 reconstruction at both inertia bounds,
   the no-retuning rule as calibration governance.
6. Performance (30 ms full 40-year dispatch; 1.5 ms/event) and limits.
7. Worked example: one research result end-to-end (suggest the Q4
   per-year spread).
8. Availability, licences, limitations.

**Binding rules:** all part-1/part-2 Stage 6 rules if Aug-2019 numbers
are quoted; Stage 1 report's circularity disclosures.

---

## P-Q1 — "The effective load-carrying capability of the GB wind

## fleet across forty years of weather"

**Kathryn's angle:** GB capacity-market de-rating practice (T-4
auction factors) as the comparison baseline; industry framing.
**Venue:** Applied Energy or Renewable Energy.
**Thesis:** ELCC of the end-2024 GB wind fleet measured by bisection on
displaced firm capacity over 1985–2024; the nameplate–ELCC gap; the
year-to-year ELCC distribution (single-year studies overstate or
understate depending on the draw); saturation of ELCC with penetration.
**Needs (wave 2):** a small ELCC runner package on Stage 3/4 machinery
(bisection exists; the "with vs without fleet" harness is new). All
data banked.

**Outline:** 1. Capacity-credit literature and GB de-rating practice. 2. Method: binary reliability framework (committed methodology note),
bisection on firm capacity at fixed adequacy target, 40-year record. 3. Results: ELCC by year (distribution, not a number); ELCC vs
penetration; comparison with published de-rating factors. 4. The
correlated-failure mechanism (anticyclones). 5. Implications for
capacity-market design (Kathryn lead). 6. Limitations (standing ¶ +
binary classification's storage-discharge open question).

---

## P-Q2 — "Diminishing returns to correlated capacity: what the

## fortieth gigawatt of wind does"

**Kathryn's angle:** CfD strike-price and REMA implications of
marginal-value collapse.
**Venue:** Energy Economics or Energy Policy.
**Thesis:** per-increment useful vs curtailed energy along the Stage 4
sweep; the 40th GW generates in the same hours as the 1st; marginal
capture price (Q10 machinery) falls faster than average — the economic
and physical diminishing-returns curves plotted together.
**Needs:** ready now (Stage 4 sweeps + Stage 2 capture accounting).
Per-increment curtailment attribution is a thin analysis layer, not
engine work. Note the tracked deviation: revenue on potential output
(pooled-curtailment convention) overstates revenue at high wind — must
either fix or carry as a stated bound.

**Outline:** 1. Marginal-value literature (Hirth et al.) and the GB
gap. 2. Method: sweep, attribution, capture accounting with pinned
definitions. 3. Physical results: marginal useful energy, curtailment
share per increment. 4. Economic results: marginal vs average capture. 5. Policy: what a marginal-value-reflective support scheme would look
like (Kathryn lead). 6. Limitations.

---

## P-Q3 — "The cost of the last ten per cent" (wave 4, Stage 7)

**Venue:** Energy Policy or Climate Policy. **Thesis:** £/tonne abated
hockey stick as a carbon constraint tightens to 100 %, with the full
cost stack; where the constraint binds against weather, not technology.
**Outline sketch** (firm up at Stage 7): method (constraint sweep, cost
stack), the abatement-cost curve, the binding-hours anatomy, comparison
with CCC cost assumptions (Kathryn lead), sensitivity to hydrogen
round-trip efficiency. Emissions-factor gap (biomass/coal/other) must
close first (tracked deviation).

---

## P-Q4 — "One year or forty? Weather-record length and the design

## of storage adequacy studies" — WAVE 1 FLAGSHIP

**Kathryn's angle:** audit of which prominent GB studies used which
weather years (the "modelled on 2019 data" tell); policy consequences
of under-designed storage targets.
**Venue:** Applied Energy, or Environmental Research Letters for reach.
**Thesis (all results pinned):** on the RS-style fleet, every single
weather year 1985–2024 underestimates the 40-year storage requirement
(best case −24 %); the per-year spread is 6.4×; the design year is 2021
(not 2010, the worst wind year — compound drought-and-demand timing
matters more than annual CF); multi-year below-full episodes (the
720.6-day episode spanning the RS's own 2009–2011 binding window) mean
requirements compound across year boundaries; inter-annual band of the
decomposition is 0 % — the requirement is seasonal-with-multi-year-
recovery, not "inter-annual storage".
**Needs:** nothing — Stage 3/4 results, all pinned.

**B6 correction (2026-07-04, engine review §1d/§1e — BINDING; itself
requalified 2026-07-04 by the beta-readiness audit, see below):** the
single-zone 40-year requirement (23,872 GWh and its per-year
distribution) is now quoted as a **copper-plate LOWER BOUND with
respect to internal network constraints**. The two-zone/B6 measurement
adds +38–49 % at 2024 boundary capability (strongly placement-
dependent) under rule-based dispatch. This STRENGTHENS the flagship:
single-year studies under-design, AND single-node studies under-design;
the paper gains a spatial axis. The earlier "copper-plate conservative
for adequacy / barely moves" expectation is WITHDRAWN as measured.
**AUDIT REQUALIFICATION:** the further claim that the "boundary effect
proper is ~+33–35 %, placement-stable" is WITHDRAWN — contradicted by
the engine's own pinned data (B6 sits BELOW copper-plate at the 3 %
placement, a −1.7 % "effect"; the boundary-vs-copper delta ranges
−1.7 % to +34.6 % across placements). Only the raw total-delta
DIRECTION (single-zone < every two-zone/B6 configuration) is safely
quotable; no single boundary-effect percentage is. The +38 % lower
bound is contaminated by the copper-plate flow artefact; the clean
boundary/dispatch separation awaits the LP. Quote every
two-zone number with the frozen-2024-capability stress convention,
the placement spread, and "rule-based dispatch, upper-bias" (LP at
Stage 7 the resolver).

**Outline:** 1. The single-year convention in adequacy studies
(literature audit, Kathryn lead). 2. Method: 40-year continuous record,
per-year batch, bisection requirement per year, decomposition. 3. The
distribution: spread, design year, why worst-CF ≠ design year. 4. The
episode structure: drawdown/recovery chronology, the RS comparison
(unit-convention rules from the Stage 3 report bind here: their 60–100
TWh is hydrogen-LHV ≈ 33–55 TWh_e). 5. Timescale attribution (window
rules bind: quote diurnal share, inter-annual share, synoptic+seasonal
aggregate 74.6 %; never the synoptic/seasonal split without the
window). 6. Recommendations: minimum record length, design-year
selection, reporting standards. 7. Limitations.

---

## P-Q5 — "When heat moves to the grid" (wave 5, needs the heating

## overlay — the one genuinely new subsystem)

**Venue:** Energy or Applied Energy. **Thesis:** heat pumps convert
temperature-correlated gas load into temperature-correlated electrical
load peaking exactly in cold anticyclonic wind lulls; the storage
requirement with gas vs electrified heating. The Stage 3 RS comparison
already isolated demand-profile difference as the main residual gap —
this paper closes that loop quantitatively.
**Needs:** heating overlay engine activation (schema fields exist as
opaque placeholders); temperature traces exist (GB + EU packs carry
t2m). **Outline sketch:** the demand-transformation method (COP curves,
per-degree load), 40-year runs both ways, the requirement delta and its
timescale attribution, the 2035–2050 pathway view (FES electrification
share), comparison with RS/CCC electrified-heat assumptions.

---

## P-Q11 — "The grid value of geothermal heat: what high-quality

## heat at scale relieves the power system of" (wave 5, paired with

## P-Q5; added at Richard's direction 2026-07-03)

**Motivating context:** the industry correspondent's programme to promote geothermal
at scale for high-quality heat (collaboration/authorship decision is
Richard's — flag before drafting).
**Venue:** Applied Energy or Energy Policy (policy-adjacent framing).
**Thesis:** decarbonised heat is not one electrical future but a
portfolio choice, and the choice is worth generation fleets. Served by
air-source heat pumps, heat arrives as temperature-correlated
electrical demand peaking precisely in cold anticyclonic wind lulls
when COP collapses; served geothermally (district/deep, pump-load
only; GSHP as the intermediate case), most of that demand never
reaches the grid, and what remains is nearly weather-flat. The paper
quantifies, at identical heat decarbonisation: (i) per-technology
generation relieved (wind, solar, gas, nuclear TWh deltas from
dispatch); (ii) the avoided fleet build at equal reliability
(wind+storage / nuclear / gas capacity differencing, D8 rule-3/rule-5
conventions); (iii) the storage-requirement delta and its timescale
attribution (which band geothermal unloads); (iv) with Stage 7, the
£ system-cost delta per TWh of geothermal heat — the "network value"
headline, WACC-banded.
**Needs:** D9 heating overlay (in adjudication), Stage 3/4 machinery
(exists), Stage 7 for the £ headline. **Binding rules:** D8
comparison conventions; D9 caveat set (no behavioural profile
direction, demand-tiling); the D9-review ruling on the fixed-annual-
quantum question binds whatever it decides; industrial/process heat
scope per the D9 adjudication's ruling (named follow-on or in-scope).
**Outline sketch:** the portfolio method; the mix-sweep gradients
(ASHP→GSHP→district axes); generation-relieved and avoided-build
tables; the cold-week case study (the 2010/2021 drought years with
heat on top); cost per unit heat vs the counterfactuals; policy
framing for heat-network/geothermal investment.

---

## P-Q12 — "Achievable, economic, affordable: stress-testing the

## electrified energy system" (the Rosenow response; added at

## Richard's direction 2026-07-03)

**Motivating context:** Jan Rosenow's forthcoming paper (shape
unknown; core thesis in his 2026-06 essay and policy brief) will
claim electrification is achievable and economic at affordable
storage costs. Richard wants to model that system QUICKLY when the
paper appears, then run destructive tests: the circumstances under
which it fails or is ruinously expensive. This entry is the
best-guess scaffold; it gets re-scoped against the actual paper on
publication day — the engine capabilities below are what make the
fast response possible.
**Venue:** direct response venue depends on where he publishes;
Joule/Nature Energy correspondence or Applied Energy full paper.
**Thesis:** the three-lever system (efficiency + electrification +
clean power) is tested, not disputed, on its own numbers: we
reconstruct the described system in a validated dispatch instrument
and report the conditions — weather sequences, storage costs,
flexibility delivery rates, efficiency shortfalls — under which its
claims hold or break. The skeptical-perspective discipline from
P-Q10 applies: build the strongest version of his case first
(opponent's defaults throughout, D8 comparison rules), then stress
it.
**Framing decision (Richard to ratify at re-scope):** primary
instrument is a GB TRANSPOSITION of the thesis (the validated
domain; hostile-scrutiny-ready) — the essay is EU-wide, and the
banked EU weather box covers NW Europe only (42–72N; Iberia, Italy
south of 42N and Greece are outside it), so a literal EU-27 model
needs a new weather fetch + stylised EU demand pack (feasible,
~a data-package's work, but a separate ratification).
**Destructive-test matrix (the paper's spine):** (i) weather stress
— the 40-year record + worst multi-year sequences vs the claimed
storage; (ii) storage-cost frontier — D8 delivered cost vs storage
£/kW-£/kWh, WACC-banded, with the ruin threshold stated; (iii)
demand-physics stress — cold-year COP covariance (D9 captures it by
construction), behavioural heating peaks (D9 follow-on variant —
REQUIRED here, the no-profile lower bound flatters the thesis),
EV cold-weather derating; (iv) flexibility stress — smart-charging/
DSR participation swept downward from his assumption (Q6 machinery);
(v) efficiency-delivery risk — his demand reductions partially
realised.
**Needs (scope additions identified 2026-07-03):** D9 heating
overlay (adopted, in build); **EV/transport demand overlay — the one
genuinely new subsystem (D10 design note: fleet size, kWh/km,
temperature-dependent efficiency, charging profiles
dumb/smart/V2G-lite as DSR pseudo-storage per ADR-8)**; process-heat
demand class (D9 extension path, purely additive); per-class
efficiency scaling knobs (scenario-level, small); Stage 7 cost stack
(funded, in flight); DSR activation rules (Q6, wave-2 — promoted by
this paper's needs); nuclear availability profiles (paper 5 enabler,
shared).
**Binding rules:** D8 comparison conventions; every stress axis
reports the point of failure AND the margin at his central case (a
stress test that only reports failures is a straw man); the
frozen-imports/copper-plate/CF-freeze standing caveats.

---

## P-Q6 — "What demand flexibility cannot do: DSR against the

## timescale decomposition" (wave 2)

**Venue:** Energy Policy or Utilities Policy. **Thesis:** DSR as
pseudo-storage (shift duration + daily volume limits) clears the
diurnal band — at most the 25.4 % quarter (pinned) — and does nothing
for synoptic/seasonal, which is 74.6 % of the requirement; "smart
flexibility solves storage" is quantitatively bounded.
**Needs:** `StorageKind::Dsr` engine activation (D4 deferred this to
the Q6 work by design; schema fields exist).
**Kathryn's angle:** DSR market mechanisms (DFS outturn costs vs the
modelled bound).
**Outline:** decomposition recap → DSR model and its honesty limits
(v1 provisional semantics per D4) → sweep DSR size/duration vs
requirement reduction → the bound → policy framing.

---

## P-Q7 — "What is nuclear worth in a renewables-dominated system?"

## (wave 2)

**Venue:** Energy Policy or The Energy Journal. **Thesis:** identical
adequacy targets at 0/10/20/30 GW nuclear; the storage/overbuild/
curtailment triangle re-optimises; the storage requirement collapses
non-linearly with the first firm tranches (it attacks the seasonal
band directly). Frames nuclear's value as avoided storage-and-overbuild,
not LCOE.
**Needs:** Stage 4 sweeps (exist) + a nuclear availability-profile
data package (small: outage statistics, seasonal maintenance shape —
data engineer, cited sources).
**Kathryn's angle:** financing/Hinkley/SMR cost context against the
avoided-cost result.
**Outline:** method (fleet variants, re-optimised triangle per
variant) → requirement vs nuclear GW (the non-linearity) → which
timescale band nuclear clears → cost framing (physical now; retrofit
full costs at Stage 7) → policy.

---

## P-Q8 — "Largest survivable loss along a published pathway:

## inertia, response holdings, and what actually moves the number"

## — WAVE 1, the technically distinctive paper

**Kathryn's angle:** the operability/market interface — why
market-only dispatch opens the floor-gap and what NESO pays to close
it (stability pathfinders, quick-reserve products).
**Venue:** IEEE Transactions on Power Systems, IET GTD, or Electric
Power Systems Research (methods+application); Energy Policy if framed
policy-first.
**Thesis (pinned, publication rules bind HARD here):** a swing-equation
survival model validated on 9 Aug 2019 (T1–T4 at both official inertia
bounds), run along FES 2025 Holistic Transition. THE FINDING IS THE
INVERSION: under 2019-era response holdings the 1,800 MW standard is
unmet at 2024 inertia (1,373/1,573 MW band); the apparent mid-2030s
recovery is wholly the demand-growth→damping channel and vanishes with
demand pinned — so the pathway's stability future hinges on response
procurement and load-damping composition, not fleet inertia. Module 6:
the floor-gap is opened mostly by market-only dispatch, deepened by
renewable share.
**Needs before submission:** the current-holdings variant run
(publication rule 2's counterpart — a spec-input change, hours of
work); it becomes the paper's central comparison: 2019 vs current
holdings along the same pathway.

**Outline:** 1. Aug 2019 and the inertia-decline literature. 2. Model:
swing integrator, response envelopes, LFDD; validation T1–T4 (the
credibility anchor); the no-retuning governance. 3. The survival
definition (§1 of the part-2 run report, quoted verbatim — the
definition is the contract). 4. Pathway results: the band, the
inversion, the fixed-demand probe, holdings variants. 5. Module 6:
hours-below-floor vs share with the UNCONSTRAINED caveat as a
structural point, not a footnote. 6. What moves the number (holdings,
damping composition, synchronous residue — mapping sensitivities
≤1 year). 7. Implications for response-product sizing (Kathryn lead). 8. Limitations (demand enters only via damping; no relay-trip
feedback; envelope convention).

---

## P-Q9 — "LCOE is not the price at the socket" (wave 4, Stage 7)

**Venue:** Energy Economics; Joule if the decomposition lands cleanly.
**Thesis:** same fleet, per-tech LCOE vs delivered system £/MWh, the
gap fully decomposed (backup, balancing, curtailment, transmission
approximation, stability services — Module 6's costed line item added
back where Module 4 omitted it). The most transferable teaching
artefact; the Energy Trap thesis as a computation.
**Outline sketch:** decomposition identity (Σ components = total,
reconciled — the Stage 7 acceptance test IS the paper's table),
per-scenario results (FES/CCC/RS), the LCOE-gap anatomy chart, policy
reading (Kathryn lead), limitations.

---

## P-Q10 — "Who pays when the wind blows? Capture prices,

## cannibalisation, and the permanent subsidy floor" — WAVE 1

**Kathryn's angle:** CfD/REMA design, negative-price hours, the
merchant-renewables financing debate — her core territory.
**Venue:** Energy Economics or Energy Policy.
**Thesis (Stage 2, pinned):** modelled capture ratio falls 1.00→0.53
over 10→60 GW wind (Module 1 chart); observed 2024 GB capture 0.899
(D3 convention) anchors the model; the mechanism (zero-marginal-cost
capacity displaces mid-merit, widening gas's price-setting role) with
the Stage 2 definitional honesty carried into print: price-setting
share quoted as 93.89 % model / [89.4, 99.8] definitional band — the
"~97 %" folk number sits inside the spread and is not printable
unqualified.
**Needs:** ready now. The pooled-curtailment revenue deviation must be
stated (or fixed) as in P-Q2.

**The case for the paper, from a skeptical perspective (added
2026-07-03 at Richard's request — design the paper around these):**

- _"Hirth said this in 2013; the cannibalisation literature is
  mature."_ The literature established the concept, mostly on
  German/Nordic data. What does not exist: a GB-specific
  quantification validated against an observed outturn year, explicit
  about its definitional sensitivity, and reproducible from a public
  checkout. The contribution is the rate, the mechanism decomposition,
  and the audit trail — not the concept.
- _"Merit-order toy models prove whatever their authors want."_ Three
  built-in defences most papers in this space lack: (1) **the model's
  bias runs against its own thesis** — the £0 floor / no-negative-
  prices simplification understates cannibalisation (real GB has
  growing negative-price hours), so the capture-decline curve is a
  LOWER bound; a skeptic who corrects the simplification strengthens
  the conclusion. (2) **We audit our own side's folk number first**:
  the "~97 % gas price-setting" claim is shown definition-sensitive
  across [89.4, 99.8] % before any of our results are argued —
  visible self-constraint buys credibility no extra modelling can.
  (3) **The validation anchor was not tuned to**: observed 2024
  capture (0.899) and price statistics emerge from dispatch
  arithmetic + fuel/carbon prices; price formation was never
  calibrated against the quantity predicted; every number is
  pinned and the packs checksummed.
- _"CfDs exist precisely for this — so what?"_ The payload: if
  capture falls structurally with penetration, the CfD is not a
  temporary de-risking bridge but a permanent structural transfer,
  and the floor's size is a function of the buildout target itself.
  "Will renewables become subsidy-free?" becomes arithmetic — the
  merchant revenue gap at 40/50/60 GW — and REMA options can be
  sorted into those that address the mechanism vs relabel it
  (Kathryn lead).
- _"Zero-marginal-cost displacement is obvious."_ The non-obvious
  specific: added wind displaces the MID-MERIT, not the peak — gas's
  energy share collapses while its price-setting role widens. That
  inversion is what "renewables are the cheapest generation" readers
  consistently miss, and the two-curves-one-axis chart is the
  persuasive core.
- What a rejecting skeptic must then hold: either the GB merit order
  does not work the way observed 2024 dispatch and prices say it
  does, or a mechanism whose modelled bias understates their
  objection somehow overstates it.

Also: four fights we're picking
----

1. "Renewables are the cheapest form of generation." This is the load-bearing sentence of UK energy policy marketing. It's an LCOE claim — cost per unit produced. The paper shows that what a wind farm's output is worth falls structurally as penetration grows, so the cost-of-production number and the value-delivered number diverge, and the divergence is a function of the buildout target itself. That doesn't make the sentence false; it makes it incomplete in a way that changes its policy meaning. The trade bodies and DESNZ comms will not enjoy this.

2. "Subsidies are training wheels." The entire CfD political settlement rests on support being transitional. The paper's arithmetic says the revenue gap isn't an immaturity problem that learning curves fix — it's structural, caused by correlated weather meeting marginal pricing, and it deepens with each gigawatt of the targets. Permanent price floors, sized by the target. That's contentious with everyone who has said "subsidy-free by the 2030s."

3. "Building renewables decouples bills from gas." The counterintuitive mid-merit result says the opposite: gas sets the GB price in ~9 of 10 hours and more as wind grows, so consumer exposure to international gas prices persists through the buildout. This contradicts the central retail pitch for the transition, and it's the claim most likely to draw hostile technical review — which is why it carries the definitional band rather than the folk "97%."

4. Quietly, it's also contentious with the anti-renewables side: observed 2024 capture is 0.90 — mild. We correct their favourite exaggerations too (the 97% number gets tightened, not amplified). Anyone hoping for a polemic will find the numbers smaller than the rhetoric they're used to.

**Outline:** 1. Cannibalisation literature + the GB debate. 2. Method:
SRMC model, SMP conventions and their documented limits, capture
accounting definitions (pinned). 3. Validation: 2024 observed capture,
price-level proxies, the definitional-band honesty table. 4. Results:
capture vs penetration, the revenue-gap trajectory, gas price-setting
persistence. 5. Financing implication: why merchant renewables need
floors indefinitely (Kathryn lead). 6. Limitations (£0 floor / no
negative prices — bounds the cannibalisation estimate LOW, state
directionally).

---

## Suggested next actions (supervisor can execute without Richard)

1. Draft P-Q4 and P-Q10 skeletons (results and figures exist, pinned).
2. Queue the wave-2 work packages (ELCC runner; nuclear availability
   profiles; DSR activation) into the stage plan after Stage 5 opening
   — each is days-scale and independently reviewable.
3. Q8 current-holdings variant run as a cheap Stage 6 follow-on
   (already in the ledger).

Decisions only Richard can take: Kathryn invitation (series vs
per-paper), open-sourcing for the methods venue, AI-disclosure wording,
venue final calls, and whether book-launch timing constrains wave-1
submission dates.
