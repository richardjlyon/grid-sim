# D16 engine package + continuum re-run — run report

2026-07-06 (rust-implementer under supervisor delegation). Implements
`docs/notes/d16-geothermal-source-temperature.md` (design DRAFTED
2026-07-06): the geothermal depth/temperature continuum for the GSHP
heating entry. **Physical only** — no £ (Q11 Stage 7), no cooling
(stated uncounted benefit). Sequencing note: the ordered chain (data
package → engine package → analysis re-run) was executed as ONE
implementer package on supervisor instruction, with the reviewer gate
at the end instead of per-step.

## What landed

- **Schema v8** (`grid-core/src/scenario.rs`): optional
  `resource_depth_m` (metres, `Length`, ADR-4) on gshp
  `[[zones.demand.heating.entries]]`; gshp-only and positive-finite
  validated; v7 files refused with a migration message
  (`SchemaVersion7Superseded`); frozen fixture
  `grid-core/tests/fixtures/v7-gb-2024-reference.toml`; all 14
  committed scenarios migrated version-line-only. The adopted-but-
  unbuilt D10 EV overlay re-targets its bump to **v9**.
- **heating-cop-v2** (`data/reference/heating-cop.toml`): new
  `[geothermal]` section — gradient 25 °C/km centre ([PC26],
  conservative, deliberately below the BGS band; margin direction
  stated), band [26, 35] °C/km ([BUSBY14] "average UK geothermal
  gradient is 26 °C km-1, but locally it can exceed 35"; [BT17] BGS
  model adopts 28), both sources sha256-checksummed, licence-checked
  (NORA © NERC/BGS — the BUSBY15/16 precedent; CC BY 4.0). Every v1
  value untouched; parse pins extended.
- **Engine** (`grid-core/src/heating.rs`): `GroundWave::re_anchored` —
  the same fitted annual harmonic with Kusuda–Achenbach damping/lag
  recomputed at the resource depth (shared helper with
  `fit_ground_wave`, so the datum reproduces the committed wave
  bit-for-bit) and the mean warmed by `gradient × (z − loop_depth)`;
  per-component direct-use handoff at the district
  `cop_const` with the heat-pump COP capped AT `cop_const`; the
  brine offset retained at every depth. Depth echoed per entry in run
  outputs (`resource_depth_m` in the entry summary block), not an
  `overridden` item.

## The two interpretation rulings (spec tensions, resolved conservatively)

1. **Gradient datum.** The note writes `T_mean(z) = T_surface + G·z`,
   but the rule-4 test-1 invariance (and the work order) demands
   bit-identical results at the explicit shallow default (1 m), and
   G × 1 m = 0.025 °C ≫ the 1e-9 pin tolerance. Implemented:
   `T_mean(z) = T_surface_mean + G × (z − loop_depth_m)` — anchored at
   the committed shallow datum. The 0.025 °C convention difference is
   far inside the stated band and under-credits depth (conservative).
2. **Handoff continuity.** A per-half-hour continuous COP handoff is
   impossible with the calibrated curve frozen: the derated GSHP curve
   under its 15 K ΔT floor tops out at 4.611, while the pass-through
   is `cop_const = 15.0`. Implemented exactly the note's mechanism
   ("capped at, then handed to"): per component and per period, curve
   COP (capped at 15) below the crossing, 15 at and above it.
   Continuity holds in the DEPTH aggregate — every half-hour and
   component crosses at its own depth — but the curve has one honest
   step where the binding winter hours flip to direct use (between
   1250 m and 1500 m on this fleet, below). Inventing a bridge regime
   in the 0 < ΔT < 15 K band would both violate the frozen-calibration
   rule and break the explicit-1 m invariance (the floor already binds
   in summer at 1 m).

## The continuum (RS-37y fleet, all-GSHP, pinned)

Baseline (no heating): peak residual **92.239 GW**, 40-year storage
requirement **23,872 GWh** (at the stated 200 GW store-power
convention — the committed D9 pin's convention; the committed 100 GW
rating is power-bound infeasible under all-electrified heating).
Portfolio: 410.5 TWh record-mean delivered heat, electrified share
0.5, DHW 0.170, reference COP parameters, gradient centre 25 °C/km.

| resource | peak GW | Δpeak GW | storage GWh | Δstorage GWh |
|---|---|---|---|---|
| all-ASHP (context) | 115.689 | +23.450 | 43,488 | +19,616 |
| GSHP 1 m (shallow loop) | 114.397 | +22.158 | 41,248 | +17,376 |
| GSHP 15 m (wave dead) | 111.856 | +19.617 | 38,304 | +14,432 |
| GSHP 100 m | 110.704 | +18.466 | 36,672 | +12,800 |
| GSHP 250 m | 108.898 | +16.660 | 34,144 | +10,272 |
| GSHP 500 m | 106.388 | +14.149 | 31,472 | +7,600 |
| GSHP 750 m | 104.374 | +12.135 | 30,656 | +6,784 |
| GSHP 1000 m (warm aquifer) | 104.096 | +11.857 | 30,528 | +6,656 |
| GSHP 1250 m | 103.990 | +11.751 | 28,880 | +5,008 |
| GSHP 1500 m | 96.449 | +4.210 | 26,272 | +2,400 |
| GSHP 1750 m | 96.449 | +4.210 | 26,272 | +2,400 |
| GSHP 2000 m (direct use) | 95.851 | +3.612 | 25,872 | +2,000 |
| GSHP 3000 m | 95.851 | +3.612 | 25,872 | +2,000 |
| all-district (endpoint) | 95.851 | +3.612 | 25,872 | +2,000 |

Full-precision pins: `grid-adequacy/tests/geothermal_depth.rs`
(`continuum_curve_peak_and_storage_vs_depth_pinned`). Every number
above is quoted from that pinned table.

**Reading.** The air/ground/district trichotomy is a continuum — the
mechanism an industry correspondent named, quantified on his own conservative
gradient:

- The committed shallow model credits GSHP only with removing the
  seasonal swing: 1 m → 15 m recovers 2.5 GW of the 22.2 GW all-GSHP
  peak penalty and the D16 probe's ~19.6 GW floor is reproduced.
- The gradient does what depth alone could not: by 500 m (a modest
  sedimentary-basin aquifer) the peak penalty is down ~36 % and the
  storage penalty down ~56 % vs the shallow loop; by 1250 m roughly
  half the peak penalty and ~71 % of the storage penalty are gone —
  BEFORE any direct use.
- Between 1250 m and 1500 m the binding winter hours cross into
  direct use and the peak penalty collapses +11.8 → +4.2 GW (the
  stated model step — ruling 2 above; on the BGS 26–35 band this
  crossing shifts shallower).
- By 2000 m (source mean ≈ 60 °C ≥ every sink incl. the 50 °C DHW
  sink + 5 K brine offset) all-GSHP IS the district endpoint, exactly:
  +3.6 GW, +2,000 GWh — the two committed endpoints meet inside one
  parameterisation.

## Acceptance record (D16 rule 4, red-green)

Tests written first and watched failing (compile-level RED naming the
missing API), then implemented:

1. **Invariance (the safety pin)** — absent and explicit-1 m paths
   bit-identical per half-hour (unit + pack-level); the three
   committed D9 pins re-verified UNMOVED: baseline peak
   92.23871490574456, heated-mix peak 113.4466987983204, storage
   23,872 / 40,224 GWh (`grid-adequacy/tests/heating.rs` green,
   asserted at 1e-9).
2. **Monotonicity** — deeper ⇒ weakly lower all-GSHP peak across
   1–3200 m: green.
3. **Direct-use limit** — 3200 m all-GSHP matches all-district within
   the stated 1e-9 GW per-period tolerance (component summation order
   differs, so bitwise equality is not claimed): green.
4. **Calibration anchor** — **OWED**: no real-installation validation
   data supplied (the company (on file) — Richard/the correspondent — or United Downs /
   Southampton / Eastgate published figures). The test exists,
   `#[ignore]`d with the debt named; un-ignore and pin when the data
   arrives.
5. **Determinism (ADR-5)** — two independent loads/runs at 500 m
   bit-identical: green.

Gates: `cargo fmt`, `cargo clippy --workspace --all-targets -D
warnings`, `cargo test --workspace` (release) all green, 2026-07-06.

**One knowing re-pin (recorded, not a result number):** the 8-zone
regression's `PINNED_SCENARIO_SHA256` (grid-cli/tests/
regression_8zone.rs — a FILE-hash guard whose contract names file
changes as re-adjudication events) moved because the v8 version-line
migration changed `scenarios/gb-2024-8zone.toml` by exactly one line.
Old sha recorded in the test comment; all five per-zone RESULT digests
re-verified unmoved. No physical pin moved anywhere in the suite.

## Caveats (travel with every quote — D16 rule 6)

- Physical only: deeper drilling costs more; £ comparison is Q11
  Stage 7, deferred.
- No cooling credit (uncounted benefit; lower-bound framing).
- Idealised steady source at `T_mean(z)` — no thermal drawdown;
  direction: flatters deep geothermal slightly.
- Gradient: centre 25 °C/km used, BGS band [26, 35] stated; a specific
  project's gradient is a scenario input (`resource_depth_m` is the
  per-entry control), not a national constant.
- Standing D9 caveats: no within-day behavioural profile (deltas are
  lower bounds), 2024 non-heat demand tiling, climate-stationary
  intensity, single-zone.
- The direct-use pass-through inherits the district `cop_const`
  delivered-heat basis (ADEME/BRGM operating figure) including its
  network-loss conversion — for a single deep borehole serving a
  building this is a stand-in convention, stated.

## Owed / follow-ons

- The rule-4 test-4 calibration anchor (data package debt, above).
- The ch. 27 continuum figure through the `figures/` pipeline (the
  numbers here are the pinned curve; the figure is presentation).
- Reviewer may want the per-entry effective source mean / damping
  echoed in run outputs alongside `resource_depth_m` (derivable
  deterministically from the echoed depth + committed reference; not
  emitted in this package).
- D10 EV overlay: bump re-targeted to v9 (recorded in docs/03).
