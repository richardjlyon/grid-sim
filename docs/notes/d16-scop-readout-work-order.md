# D16 follow-on work order — seasonal-COP (SCOP) read-out — ready to dispatch (written 2026-07-06)

The pasteable implementer instruction for the SCOP read-out: a **reporting**
addition to the D16 geothermal continuum, no new physics. Motivated by the correspondent
the correspondent's reply (thread "private thread", [redacted-email] ↔
[redacted-email], 2026-07-06) asking for seasonal COP to be investigated — answer his
mechanism in his own units. Parent: `d16-geothermal-source-temperature.md`
(the physics, already landed, commit 2fa9fc7). **Status: awaiting Richard's
dispatch decision.**

---

Task: add a seasonal-COP (SCOP) read-out to the geothermal continuum (grid-sim).

You are a Rust implementer in `/Users/rjl/Code/grid-sim`. This is a
**read-out, not new physics.** The heating overlay already computes, per
half-hour and per resource depth, the delivered heat and the electricity each
heat-pump technology draws — that machinery is calibrated and committed (D9 +
D16). Your job is to surface the seasonal-average COP that is *already latent*
in those series, per depth, and pin it. Do NOT change how COP, source
temperature, demand, or storage are computed. If you find yourself editing the
COP curve, the gradient, the schema, or the dispatch, STOP — you have
misread the task.

Definition (the only one permitted): the seasonal COP of a technology at a
depth is the heat-weighted average COP actually delivered over the pinned
1985–2024 trace —

    SCOP = (Σ delivered_heat over all periods) / (Σ heating electricity over all periods)

read from the SAME `HeatingOverlay` that produces the committed continuum
(`grid-core/src/heating.rs`: `HeatingOverlay.delivered_heat`,
`.electrical_total`, and the per-entry `.electrical`). Include the RHPP
deratings — this is the AS-DELIVERED figure (the ~2.65 the field trials
report), not a nameplate. Do not re-derive it from the COP curve by a
separate path; compute it from the overlay series so it CANNOT drift from the
electricity already in the pinned peak/storage run. (`implied_spfh2` at
`heating.rs:1371` is the existing heat-weighted-COP helper and the calibration
reference — reuse or mirror it, but the reported number must reconcile with the
overlay totals by test 2 below.)

Scope: physical only. No £. **No cooling** (the correspondent's separate, larger point —
out of scope here; a different subsystem). No schema change. No new
dependency. No new data pack.

Load-bearing safety property (red-green): the committed D16 continuum pins in
`grid-adequacy/tests/geothermal_depth.rs`
(`continuum_curve_peak_and_storage_vs_depth_pinned`) and the D9 pins in
`grid-adequacy/tests/heating.rs` stay BIT-IDENTICAL. This change adds a
reported quantity; it moves no existing number. If any committed pin moves,
STOP and report — you have accidentally changed the physics.

Acceptance tests (failing first — write and watch them fail before implementing):

1. **Calibration anchor.** All-ASHP delivered SCOP over the pinned trace
   reproduces the committed calibration point (the RHPP-anchored as-delivered
   SPF; derive the exact expected value from the existing `implied_spfh2`
   /derating machinery and pin it to 1e-9). This is the "our model is honest
   about air-source" check — it should land near the field median 2.65, not
   the nameplate.
2. **Consistency with the continuum (the anti-drift pin).** At every depth in
   the D16 grid, `Σ delivered_heat / SCOP` equals the overlay's own
   `Σ electrical_total` for the heating entry to 1e-9. This ties SCOP to the
   exact electricity behind the peak/storage numbers already sent externally —
   they are one run, two lenses.
3. **Monotonicity.** All-GSHP SCOP rises WEAKLY with depth (mirror of the
   pinned peak falling weakly with depth). Same depth grid as the parent test.
4. **Direct-use cap.** At/above the direct-use crossover depth, GSHP SCOP → the
   district/pass-through effective COP (the `cop_const` path, capped at 15) and
   never diverges (no COP→∞). Deep all-GSHP SCOP == the all-district SCOP,
   consistent with the parent test's endpoint-meet.
5. **Determinism.** Two identical runs give bit-identical SCOP.

Deliverable: the SCOP-vs-depth curve as a PINNED table alongside the existing
continuum — all-ASHP, all-GSHP across the committed depth grid (1 m → 3000 m),
all-district — every quoted number pinned in
`grid-adequacy/tests/geothermal_depth.rs` (extend the existing test or add a
sibling in the same file). Plus a short run-report note
(`docs/notes/d16-scop-readout-run-report.md`) with the table and the standing
caveats (physical only; no cooling; gradient centre 25 °C/km, BGS band
26–35 stated; idealised steady source). These are the numbers the figure and
the reply to the correspondent will quote.

Before done: `cargo fmt`, `cargo clippy -D warnings`, `cargo test` all green;
the D16 and D9 committed pins confirmed bit-identical; reviewer gate before any
commit. Report the SCOP table and explicit confirmation that no committed pin
moved.

---

## Why this exists (for the reviewer and the record)

the industry correspondent's central request was that seasonal COP be investigated. The
simulator already models heat-pump efficiency against the actual half-hourly
weather across 40 years — the cold-snap COP collapse is already inside the
committed peak/storage continuum — but we have never PRINTED the resulting
seasonal-average COP. That single number is how a heat-pump/geothermal
engineer reads the argument: SCOP ≈ 2.65 (air-source, field-anchored) → rising
through the ground-source depths → the pass-through cap at direct use. It is
the same curve as the D16 Δpeak-vs-depth result, expressed in the correspondent's units;
plotting both on one figure demonstrates the two views are one measurement.

This is deliberately a read-out, kept minimal (CLAUDE.md §2): the physics
landed in D16. The genuinely larger, separate piece the correspondent raised — summer
cooling with the resource as source/sink/store — is NOT this work order and
remains unmodelled (stated as an uncounted, lower-bound benefit).
