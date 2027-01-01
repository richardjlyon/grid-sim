# File note — the papers programme as my route through the simulator

Richard Lyon, 2026-07-03 (drafted by the supervisor for my sign-off;
full academic outlines, venues and cross-cutting strategy live in
`docs/notes/academic-papers-plan.md` — this note re-orders that
programme around two additional purposes and is the working sequence).

## Purpose

Three things at once, in this order of priority:

1. **Familiarisation.** I have not yet driven the simulator myself.
   Each paper is specced so that writing it forces me through one new
   subsystem, hands-on, building on the last. By the end of the
   sequence I will have personally exercised every part of the
   instrument.
2. **Validation.** Each paper carries at least one *external*
   validation anchor — an observable or published result the
   simulator's output is checked against that we did not calibrate to.
   The programme cumulatively re-validates the instrument, and my
   independent reproduction of every figure from a clean checkout is
   itself the reproducibility claim the methods paper will make.
3. **Publication.** Venue, co-authorship (Kathryn, per-paper opt-in)
   and outlines per the papers plan. Nothing is quotable except under
   the standing publication rules pinned in the stage run reports —
   each paper below names the rules that bind it.

Rule for me: **I run every headline figure myself before it goes in a
draft.** The commands are in each paper's spec. If I cannot reproduce
a pinned number from a clean checkout, that is a finding, and it goes
to the reviewer gate before anything else happens.

## The sequence

### 1. Q10 — capture prices ("Who pays when the wind blows?")

- **Teaches me:** scenario TOML editing, `grid-cli run` / `sweep` /
  `plot`, the Stage 2 pricing layer (SRMC model, SMP conventions and
  their documented limits), the definitional-honesty discipline.
- **Hands-on:** run the 2024 reference; re-derive the Module 1 chart
  (wind 10→60 GW sweep) myself; recompute the capture ratio curve.
- **Validates:** pricing against observed 2024 — capture ratio 0.899
  (D3 convention), MID price statistics, the gas price-setting band
  [89.4, 99.8] %. Anchors: Elexon MID, ONS SAP — data we validated
  against but did not tune price formation to.
- **Binding rules:** Stage 2 run report ("~97 %" never unqualified;
  definitions pinned); capture-basis rule (Package A review §4, landed
  2026-07-03): the DELIVERED basis is the market-comparable capture
  headline (industry capture/value-factor conventions are metered,
  post-curtailment); label every capture number with its basis;
  potential-basis numbers quotable only paired with the delivered
  counterpart or with direction stated (potential OVERSTATES the
  capture decline at high wind — 60 GW: 0.535 potential vs 0.611
  delivered); revenue-identity claim only with its convention
  dependence; pro-rata-allocation + no-constraint-payments caveats;
  import-convention rule (Package B review §4(b), landed 2026-07-03,
  supersedes the pre-bracket caveat): high-wind CURTAILMENT quoted as
  the convention-labelled min/max bracket (60 GW: 5.3–21.8 TWh;
  40 GW: 0.20–1.18 TWh — frozen is NOT the conservative end at
  moderate capacity); DELIVERED capture spread quoted as a convention
  WIDTH (60 GW: 0.551–0.611), never a correction direction, always
  with the missing-export-price-channel caveat (all variants likely
  UNDERSTATE real high-wind capture); potential-capture invariance
  never quoted as evidence imports don't matter; gas share has NO
  tier-1 bracket (pre-bracket caveat still binds); only the pinned
  40/60 GW bracket values quotable.
- **Status:** ready now. First draft can start immediately; high-wind
  figures use the bracket artefacts (Package B).

### 2. Q2 — diminishing returns to correlated capacity

- **Teaches me:** the sweep machinery in anger; residual-load thinking
  (Module 2 concepts); curtailment accounting and the pooled
  convention; first contact with a tracked deviation doing real work.
- **Hands-on:** per-increment sweep; marginal-vs-average capture from
  the Q10 machinery; curtailment share per added GW.
- **Validates:** dispatch + curtailment accounting for internal
  consistency; against observed constraint-payment magnitudes only as
  a stated copper-plate lower bound (the B6 caveat).
- **Binding rules:** copper-plate bounds quoted with direction of bias
  (single-node discussion, 2026-07-03); CF constraint-curtailment
  freeze caveat (ledger). The post-Stage-5 **GB-2-zone/B6 package**
  later upgrades this paper's bound to a measured bracket — plan the
  robustness section around it.
- **Status:** ready now; B6 bracket retrofits at revision.

### 3. Q4 — one year or forty? (the flagship)

- **Teaches me:** the storage engine end-to-end — multi-year runs on
  the 40-year record, the bisection solver, the timescale
  decomposition (Module 3c), per-year batch mode.
- **Hands-on:** reproduce the pinned overbuild curve (1.15× infeasible
  cliff → 58,432 → 23,872 GWh); re-run the per-year distribution;
  regenerate the 40-year SoC trace and the decomposition chart.
- **Validates:** the Royal Society reproduction (their 60–100 TWh
  hydrogen-LHV ≈ 33–55 TWh_e vs our lean 36.9 — like-for-like rules in
  the Stage 3 report); nadir years against the historical Dunkelflaute
  record.
- **Binding rules:** Stage 3 unit-convention rules; Stage 4 window
  rules (never quote the synoptic/seasonal split without the window;
  quotable invariants listed there).
- **Status:** ready now. This is the paper Kathryn leads the audit
  section for (which studies used which years).

### 4. Q1 — ELCC of the GB wind fleet

- **Teaches me:** the reliability classification and what
  firm/variable actually computes; writing a new harness on existing
  machinery (the ELCC runner is a small wave-2 package — I should
  read its work order and review, not write the Rust).
- **Validates:** THE key external anchor in the sequence — modelled
  ELCC against NESO's published capacity-market de-rating factors,
  which we had no hand in. Agreement or explained disagreement is a
  genuine test of the adequacy engine.
- **Binding rules:** binary-classification caveats
  (reliability-classification note; storage-discharge open question).
- **Status:** needs the ELCC-runner package (days-scale) — queue after
  Stage 5 tags.

### 5. Q7 — what is nuclear worth?

- **Teaches me:** scenario-space design (fleet variants at identical
  adequacy targets); the storage/overbuild/curtailment triangle.
- **Hands-on:** build the 0/10/20/30 GW variant scenarios myself from
  the reference — my first from-scratch scenario authoring.
- **Validates:** solver behaviour across fleet space; the
  non-linearity finding against capacity-expansion literature.
- **Status:** needs the nuclear availability-profiles data package
  (small); physical results now, costs retrofit at Stage 7.

### 6. Q8 — largest survivable loss (stability)

- **Teaches me:** the second engine — swing equation, inertia
  accounting, the response model, and the strongest validation story
  in the project (Aug 2019, T1–T4 at both official inertia bounds).
- **Hands-on:** re-run the Aug-2019 reconstruction and the FES
  pathway; run the current-holdings variant when it lands (it is the
  missing counterpart required before submission).
- **Validates:** against the measured 2019 event (nadir within 6 mHz)
  and the SQSS/FRCR standards framework.
- **Binding rules:** the ENTIRE §2 and §6 of the Stage 6 part-2 run
  report (inverted headline; conditional recovery; no-retuning rule) —
  this paper is where misquoting is most dangerous.
- **Status:** results pinned; needs the current-holdings run
  (cheap, queued).

### 7. Methods paper — the simulator itself

- **Positioned here deliberately:** by this point I have driven both
  engines, the solver, the sweeps and the validation gates — I can
  write it as the operator, not the commissioner. My clean-checkout
  reproductions along the way (papers 1–6) become its reproducibility
  evidence table.
- **Decision I owe it:** open-sourcing (gates the JOSS/SoftwareX venue
  choice) and the AI-assisted-engineering disclosure wording.
- **Status:** write after paper 6; everything it describes is tagged
  by then.

### 8. Q6 — DSR against the decomposition

- **Teaches me:** the D4 policy layer and its Q6 extension (DSR
  activation is the deferred engine work — I read its review).
- **Validates:** the diurnal-band bound (25.4 % pinned) against DFS
  outturn; decomposition reuse from paper 3.
- **Status:** needs DSR activation (wave 2).

### 9. Q5 — electrified heat

- **Teaches me:** the one genuinely new subsystem (heating overlay);
  the EU temperature traces (now banked) as demand drivers.
- **Validates:** demand transformation against CCC/RS electrified-heat
  assumptions; closes the Stage 3 RS-comparison loop (demand-profile
  difference was the main residual gap — pinned finding).
- **Status:** needs the heating-overlay engine package (largest
  remaining build; schedule after Stage 7 opens or alongside).

### 10–11. Q3 (last 10 %) and Q9 (LCOE vs the socket) — Stage 7

- **Teach me:** the cost stack and the LP dispatch mode (rule-based vs
  perfect-foresight gap as a finding).
- **Method already decided (2026-07-03 discussion, to be pinned as the
  Stage 7 methods note):** total annualised system cost ÷ delivered
  energy, additive component decomposition (Σ = total is the
  acceptance test), equal-reliability comparisons, marginal claims by
  scenario differencing ONLY; per-tech LCOE, Hirth value factors and
  LFSCOE reported as bridges; WACC sensitivity prominent. No
  Ueckerdt-style integration-cost attribution as a headline metric.
- **Validates:** cost stack against DESNZ generation costs, contracted
  CfD strikes, and the Subsidy Clock reconciliation; Q9 is the
  capstone — the Energy Trap thesis as a reproducible computation.
- **Status:** Stage 7. Q9 is the terminal paper of the programme.

## Sequencing against the engine programme

Papers 1–3 need nothing and start now. Paper 4 wants the ELCC runner;
5 wants nuclear profiles; 6 wants the current-holdings run — all
small packages to queue once Stage 5 tags (A2 remediation is in
flight). 8 needs DSR activation, 9 the heating overlay, 10–11
Stage 7. The B6 two-zone package (Richard-ratified, post-Stage 5)
retrofits into papers 2 and 1 at revision. Where a paper touches
imports/interconnection, nothing is quotable until `stage-5-validated`
tags.

## Standing disciplines (from the papers plan, restated as mine)

- Every quoted number pinned by a regression test before submission.
- Every paper carries the standing limitations paragraph (end-2024
  fleet convention, tiled demand, copper plate, zero-foresight
  dispatch) adapted to its exposure.
- Licence attributions per pack (NESO FES wording; CC-BY ERA5;
  "Source: ENTSO-E Transparency Platform" where applicable).
- Kathryn invited to the series with per-paper opt-in; she leads the
  market/policy sections named in the plan.
