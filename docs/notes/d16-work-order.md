# D16 work order — ready to dispatch (written 2026-07-06)

The pasteable implementer instruction for D16 (geothermal depth/temperature
continuum). Spec: `d16-geothermal-source-temperature.md`. **Status: awaiting
Richard's dispatch decision** (do it via role agents under the reviewer gate,
his stated preference). If the implementer has no web access, split off the
BGS data-pinning as a data-engineer step first.

---

Task: implement D16 — the geothermal depth/temperature continuum (grid-sim engine).

You are a Rust implementer in `/Users/rjl/Code/grid-sim`. Authoritative
spec: `docs/notes/d16-geothermal-source-temperature.md` — read in full; it
governs. First sanity-check it against the code (where source temperature is
computed in `grid-core/src/heating.rs`, the sink/COP-curve model, the
`district_geothermal` `cop_const` path). If the note contradicts the code or
is physically wrong, STOP and report — do not implement around a defect.

What to build: give the ground-source heat pump a source temperature that
rises with depth via the geothermal gradient: `T_source_mean(z) =
T_surface_mean + gradient × z`. The existing Kusuda–Achenbach damping already
flattens the seasonal swing at depth and the existing COP curve already
rewards a warmer source — reuse both unchanged; feed them a warmer input. Add
the direct-use handoff: when source temperature ≥ sink temperature, no heat
pump is needed — hand off continuously to the district/pass-through effective
COP (no discontinuity, no COP→∞).

Schema (option A, minimal): add an optional `resource_depth_m` field to the
`gshp` heating entry. Absent ⇒ today's behaviour exactly. Bump
`SCHEMA_VERSION` (currently 7) to the next free value — coordinate with the
adopted-but-unbuilt D10 EV overlay which also wants v8; take v8 if you land
first, else v9.

Data (cited, licence-checked, checksummed): pin the UK geothermal gradient
from BGS (Geothermal Map of the UK / heat-flow dataset; Busby source family,
already in our pack). the industry correspondent's 25 °C/km as the conservative CENTRE, BGS
~26–28 up to 35+ as the stated BAND ("centre used, band stated"). Pin the
surface mean and the direct-use threshold. Do NOT re-derive the COP curves
(Ruhnau/When2Heat + RHPP) — calibrated, stay as-is.

Load-bearing safety property (red-green): with `resource_depth_m` absent or
at the shallow 1 m default, the committed pins in
`grid-adequacy/tests/heating.rs` stay BIT-IDENTICAL: baseline peak
92.238714905744…, heated (0.70/0.20/0.10) peak 113.4466987983204, storage
23,872 / 40,224 GWh. If any committed number moves, STOP and report — do not
silently re-pin (a deliberate re-pin is Richard's call).

Acceptance tests (failing first): the five in Rule 4 — invariance-at-default
(the safety pin), monotonicity (deeper ⇒ weakly lower all-GSHP peak),
direct-use limit (deep enough ⇒ matches `district_geothermal` within
tolerance), determinism, calibration anchor against a real installation IF
supplied (else ignored placeholder + flag the anchor is owed).

Deliverable: the continuum curve — peak-residual delta and 40-year storage
requirement vs resource depth, shallow loop → warm aquifer → direct-use, on
the RS-37y fleet — every quoted number pinned, plus a short run-report note.
Physical only: no £ (Q11/Stage-7), no cooling (out of scope).

Before done: `cargo fmt`, `cargo clippy -D warnings`, `cargo test` all green;
committed pins confirmed unmoved; reviewer gate before any commit. Report the
continuum numbers and explicit confirmation the committed pins are
bit-identical. Reproduction harness (untracked):
`grid-adequacy/tests/geothermal_depth_probe.rs` — replace with the proper
acceptance tests.

---

## The finding that motivated this (exploratory probe, 2026-07-06)

an industry correspondent (company on file) critiqued the Q11 geothermal run: our GSHP
result under-credits mid-depth geothermal. Confirmed by probe: our model
pins the ground source at the ~10.5 °C surface annual mean regardless of
depth (Kusuda–Achenbach damps only the seasonal swing; NO geothermal
gradient). So sweeping loop depth cuts the all-GSHP peak delta only from
+22.16 GW (1 m) to a ~+19.7 GW floor (saturating ~5–15 m) — the dominant
term is the lift to the ~50 °C radiator, not the source. The model has the
two endpoints (shallow GSHP; district COP≈15/direct-use) but not the warm
middle. D16 adds the gradient so the middle earns its credit — the ch. 27
(book) / Q11 (paper) deliverable, and the substance of the reply to the correspondent.

Cooling (the correspondent's points 3 & 5) is NOT modelled at all — a larger separate
subsystem; the book states it as an uncounted benefit (lower-bound framing).

the correspondent collaboration: land the physics on public BGS/UK-site numbers first,
THEN show him the continuum curve and ask for one the company (on file) installation as
the validation anchor. Reply to the correspondent is drafted-pending (thread
"private thread", [redacted-email] ↔ [redacted-email]).
