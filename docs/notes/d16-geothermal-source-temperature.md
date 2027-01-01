# D16 — Geothermal source temperature (depth gradient): the ground-heat continuum

Design note (supervisor draft, 2026-07-06). A D9 heating-overlay follow-on.
Motivated by the industry correspondent's 2026-07-06 critique (thread "private thread")
and the book's ch. 27 ("Heat that never arrives"), which examines and
promotes geothermal. **This note specifies a PHYSICAL extension only (peak
and storage); the £ side is the Q11 Stage-7 costing layer and is out of
scope here.** Sequencing after adjudication: data package → engine package →
analysis re-run → pins, each reviewer-gated (the D9 pattern).

## The gap (why this exists)

The committed overlay (D9) sources a ground-source heat pump (GSHP) from the
Kusuda–Achenbach damped seasonal wave about the **surface annual mean
(~10.5 °C)** at a fixed shallow loop depth (`loop_depth_m = 1.0`). It has NO
geothermal gradient: the source mean does not rise with depth. Consequences:

- GSHP is credited only with removing the *seasonal swing*, not with a
  *warmer source*. Measured (exploratory probe, 2026-07-06): sweeping loop
  depth cuts the all-GSHP peak-residual delta only from +22.16 GW (1 m) to a
  floor ~+19.7 GW (saturating by ~5–15 m) — because the source stays pinned
  near 10.5 °C and the dominant term is the lift to the ~50 °C radiator sink.
- The model therefore has the two ENDPOINTS (shallow GSHP; district
  geothermal at a fixed high effective COP / direct-use) but not the
  **continuum** between them. The air/ground/district trichotomy hides that
  moderate-depth, warmer resources already capture much of the prize —
  exactly the correspondent's point, and a soft spot a hostile reviewer would find in a
  chapter that promotes geothermal.

## What this note does NOT change (the safety spine)

The three committed D9 points — all-ASHP, the 0.70/0.20/0.10 mix, all-district
— and their pins (`heating.rs`: baseline peak 92.238…, heated peak
113.446…, storage 23,872 / 40,224 GWh) MUST stay **bit-identical** when the
new parameter is absent or at its shallow default. The new field defaults to
current behaviour; migration is version-plus-default only (the D9 rule-5
invariance discipline). This is the load-bearing acceptance property.

## Rule 1 — The mechanism (physics)

Source mean temperature rises linearly with depth via the geothermal
gradient:

```
T_source_mean(z) = T_surface_mean + gradient_C_per_km * (z / 1000)
```

The existing Kusuda–Achenbach damping already collapses the seasonal swing to
~0 by ~15 m, so at any resource depth the source is a near-steady
`T_source_mean(z)` (the brine offset convention is retained). The existing
COP curve (quadratic in `dT = T_sink − T_source`) then automatically yields a
higher COP as the source warms — no new efficiency model, the D9-calibrated
curve is REUSED unchanged.

**Direct-use limit.** When `T_source(t) ≥ T_sink(t)` (weather-compensated
radiator temperature), no heat pump is needed: the entry passes heat through
at the district/circulation-pump effective COP (the existing
`district_geothermal.cop_const` regime, or a defensible pass-through). The
transition must be continuous (COP capped at, then handed to, the direct-use
value) — no discontinuity, no COP → ∞. This is the physical unification of
the GSHP and district endpoints the model currently keeps separate.

## Rule 2 — The schema change (adjudicator decides A vs B)

Two options; the adjudicator rules:

- **(A) Minimal:** add an optional `resource_depth_m` (or
  `resource_temperature_c`) field to the existing `gshp` heating entry.
  Absent → the committed shallow behaviour. Least disruption to committed
  scenarios; keeps `district_geothermal` as its own kind.
- **(B) Unifying (recommended for the physics, heavier):** a single
  parameterised `geothermal` kind carrying depth/temperature, spanning
  shallow-GSHP → warm-aquifer → direct-use as one continuum, with
  `district_geothermal` reinterpreted as its direct-use/network endpoint.

Recommend **(A) for this package** (smaller, preserves all committed
scenarios and the district endpoint untouched) with (B) noted as a future
consolidation. Either way the field is optional → schema bump only.
**Schema version: the next free bump — v8 if this lands before the D10 EV
package (which also proposes v8), else v9. Coordinate the bump; do not
collide.**

## Rule 3 — Calibration and references (the authoritative anchors)

Most of this is ALREADY calibrated and pinned; the extension reuses it.

1. **Efficiency vs source temperature — REUSED, not re-derived.** The D9
   COP curves (Ruhnau/When2Heat, CC-BY, peer-reviewed) and the RHPP field
   deratings (Lowe et al., UCL/BEIS, ~400 real UK installations) already in
   `data/reference/heating-cop.toml`. The extension only feeds them a warmer
   source; the curve is unchanged.
2. **The gradient — the one new number — from the UK authority, BGS.** The
   BGS Geothermal Map of the UK / heat-flow dataset (data.gov.uk; the same
   Busby/BGS source family already cited for the shallow ground model).
   Central UK gradient ~26–28 °C/km, locally >35 (radiogenic granites, e.g.
   Cornwall); subsurface ~40 °C at 1 km, ~90 at 3 km, ~140 at 5 km. the correspondent's
   25 °C/km is the conservative case → adopt it as the CENTRE, BGS range as
   the stated sensitivity band (the standing "centre used, band stated"
   convention). Data engineer: pin the exact BGS figures, licence-checked
   (OGL/BGS terms), checksummed.
3. **The direct-use endpoint — already ours.** The ADEME/BRGM Paris-basin
   operating figure + the D9 weather-compensated sink model set the
   pass-through regime.
4. **Validation — real operating systems at known depth (the gold
   standard).** Reproduce a real installation's measured seasonal efficiency
   at its known depth/source temperature: UK deep-geothermal with published
   data (United Downs, Southampton, Eastgate) and — the the correspondent collaboration
   — the company (on file)'s own operating projects. A validation pin against ≥1 real
   system is the strongest defence; obtain the data as part of the data
   package (Richard/the correspondent to supply the the company (on file) anchor).

## Rule 4 — Acceptance tests (red-green; the engine package)

1. **Invariance (the safety pin):** field absent / shallow default →
   the three committed D9 points bit-identical (peak + storage). RED if the
   default path shifts any pin.
2. **Monotonicity (property):** increasing resource depth ⇒ source mean rises
   ⇒ GSHP COP rises ⇒ all-GSHP peak-residual delta falls (weakly), until the
   direct-use floor. RED if a deeper resource ever raises the peak.
3. **Direct-use limit:** at a depth where `T_source ≥ T_sink` across the
   record, all-GSHP electrical draw collapses to the district/pass-through
   regime, matching the `district_geothermal` result within a stated
   tolerance. RED if the two endpoints don't meet.
4. **Calibration anchor (if data obtained):** reproduce a real installation's
   measured seasonal efficiency at its known depth within tolerance.
5. **Determinism** (ADR-5).

## Rule 5 — The deliverable (analysis re-run, pinned)

The **continuum curve**: peak-residual delta AND 40-year storage requirement
vs geothermal resource depth/temperature, from shallow ground loop → warm
aquifer → direct-use, on the RS-37y fleet — replacing the three-box
air/ground/district result with the honest slope. This is:

- the ch. 27 figure (house stacked/line language, `figures/` pipeline);
- the substance of the reply to the correspondent (his mechanism, quantified on his
  own gradient);
- a Q11 (geothermal value) analysis artefact.

Pin every quoted number (peak + storage at named depths) per the publication
rule before it is quoted anywhere.

## Rule 6 — Boundaries and honesty caveats (travel with every quote)

- **Physical only.** Deeper drilling costs more; the £ comparison (whole-
  system cost differencing, WACC-banded) is Q11 Stage-7, explicitly NOT in
  this package. Named, deferred.
- **No cooling.** Summer cooling and the heating+cooling-ground-store (the correspondent's
  points 3 & 5) are a separate, larger subsystem (a new demand class) —
  NOT built here. The book states it as an UNCOUNTED benefit (lower-bound
  framing: "we don't even count the summer cooling geothermal provides").
- **Idealised steady source.** The model gives a resource a steady source at
  `T_source_mean(z)`; real deep systems show thermal drawdown over decades.
  State the direction (flatters deep geothermal slightly); a drawdown term is
  out of scope.
- **Gradient spatial variation.** Central + band; a specific project's
  gradient is a scenario input, not a national constant.

## Sequencing

D-note → adjudication (reviewer, ADOPT-WITH-EDITS pattern) → **data package**
(data-engineer: BGS gradient central+band licence-checked/checksummed;
direct-use threshold; ≥1 real-installation validation anchor) → **engine
package** (rust-implementer: schema bump + `T_source_mean(z)` + direct-use
handoff + the five red-green acceptance tests; committed D9 pins unmoved) →
**analysis re-run** (the continuum curve, pinned) → reviewer gate → commit.
On the Q11 path; days-scale. Richard/the correspondent supply the the company (on file) validation
anchor.
