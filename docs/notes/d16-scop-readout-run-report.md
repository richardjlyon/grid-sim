# D16 SCOP read-out — run report (2026-07-06)

Work order: `d16-scop-readout-work-order.md` (parent physics:
`d16-geothermal-source-temperature.md`, landed at commit 2fa9fc7).
A **read-out, not new physics**: the seasonal-average delivered COP
latent in the committed heating-overlay series, surfaced per resource
depth and pinned. Motivated by the industry correspondent's request that
seasonal COP be investigated (thread "private thread", 2026-07-06) — the D16 Δpeak-vs-depth
continuum expressed in his units.

## Definition

`SCOP = Σ delivered_heat / Σ heating electricity` over the pinned
1985–2024 trace (701,280 half-hours), read from the SAME
`HeatingOverlay` that produces the committed peak/storage continuum
(`HeatingOverlay::seasonal_cop()`, grid-core). AS-DELIVERED: the RHPP
to-median deratings (ASHP 0.823, GSHP 0.732) are inside the electrical
series — this is the field-trial figure, not a nameplate.

## The table (RS-37y, all pinned in `grid-adequacy/tests/geothermal_depth.rs::scop_vs_depth_pinned`)

Assumptions as the committed D16/D9 pins: quantum 410.5 TWh
record-mean, electrified_share 0.5, DHW fraction 0.170, reference COP
parameters, gradient centre 25 °C/km.

| Portfolio | Depth (m) | Seasonal COP (delivered) |
|---|---|---|
| all-ASHP | — | 2.651 |
| all-GSHP | 1 | 2.810 |
| all-GSHP | 15 | 2.970 |
| all-GSHP | 100 | 3.151 |
| all-GSHP | 250 | 3.484 |
| all-GSHP | 500 | 4.024 |
| all-GSHP | 750 | 4.359 |
| all-GSHP | 1000 | 5.018 |
| all-GSHP | 1250 | 7.824 |
| all-GSHP | 1500 | 10.667 |
| all-GSHP | 1750 | 10.845 |
| all-GSHP | 2000 | 15.000 |
| all-GSHP | 3000 | 15.000 |
| all-district | — | 15.000 |

(Full-precision values are in the pin; the table rounds to 3 d.p.)

## Readings

- **The calibration anchor holds.** All-ASHP delivered SCOP = 2.651,
  reproducing the RHPP-anchored calibration point exactly (pinned to
  1e-9 against `rhpp_derating × implied_spfh2` — the D9 edit-6
  machinery) and landing on the RHPP field median 2.65. Unprompted, the
  shallow (1 m) all-GSHP SCOP lands on 2.810 — the RHPP GSHP field
  median is 2.81. The model is honest about both technologies at the
  field-trial end of the curve.
- **One measurement, two lenses.** At every depth,
  `Σ delivered_heat / SCOP` reproduces the overlay's own
  `Σ electrical_total` (the anti-drift pin): the SCOP curve and the
  committed Δpeak/storage continuum are the same run. SCOP rises
  weakly with depth, mirroring the pinned peak falling weakly.
- **The direct-use cap.** From ~2000 m the all-GSHP SCOP sits at the
  district pass-through `cop_const = 15` (delivered-heat basis, ADEME
  operating figure with DECC loss margin) and equals the all-district
  SCOP bitwise-close (< 1e-9) — no COP → ∞; the endpoints meet in
  the correspondent's units exactly as they meet in GW.

## Standing caveats (travel with every quote)

- **Physical only** — no £ anywhere in this read-out.
- **No cooling** — the correspondent's separate, larger point (summer cooling with
  the resource as source/sink/store) remains unmodelled: an uncounted,
  lower-bound benefit.
- Geothermal gradient **centre 25 °C/km** (the correspondent, conservative), BGS
  band **26–35 °C/km** stated (Busby 2014; Busby & Terrington 2017
  adopt 28). The centre under-credits depth.
- **Idealised steady source** — no drawdown, no resource depletion; the
  Kusuda–Achenbach wave is extinguished by ~15 m and the mean warms
  with depth.
- Single-technology portfolios on the RS-37y fleet; no within-day
  behavioural heat profile (v1 convention — understates peaks,
  direction stated).

## Safety property

No committed pin moved: the D16 continuum pins
(`continuum_curve_peak_and_storage_vs_depth_pinned`) and the D9 pins in
`grid-adequacy/tests/heating.rs` run unchanged and green against this
engine — the change adds a reported quantity
(`HeatingOverlay::seasonal_cop()`) and touches no COP curve, gradient,
schema, or dispatch path.
