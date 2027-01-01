# EV overlay — data package

Task 1 of `openspec/changes/ev-demand-overlay/tasks.md`. Every figure marked
**[T]** transcribed from a published source or **[D]** derived here by stated
arithmetic. No engine code may consume any of this until both gates below are
closed.

---

## Gate 1.1 — the road-EV quantum. **CLOSED, by transcription.**

The design deferred this as the change's central unknown and expected to need
a bracket. It does not: the CCC publishes surface transport split by subsector,
and the split settles the question outright.

**[T]** `The-Seventh-Carbon-Budget-full-dataset.xlsx`, sheet
`Subsector-level data`, filter `scenario = Balanced Pathway`,
`country = United Kingdom`, `sector = Surface transport`, `year = 2050`:

| Subsector | electricity TWh | hydrogen TWh | oil TWh |
|---|---:|---:|---:|
| Car | 87.4279 | 0.0000 | 1.679 |
| HGV | 28.7561 | **0.0000** | 0.755 |
| Van | 27.7982 | 0.0000 | 0.965 |
| Rail | 10.7430 | 1.1465 | 0.634 |
| Bus | 4.8461 | 0.0000 | 0.214 |
| Other surface transport | 2.8379 | 0.0000 | 0.000 |
| Motorcycle | 0.4296 | 0.0000 | 0.012 |
| **Total** | **162.8388** | 1.1465 | |

**The HGV question answers itself.** Heavy goods draw 28.7561 TWh of
electricity and **zero hydrogen** in the Balanced Pathway at 2050. The CCC's
heavy fleet is battery-electric, so HGV belongs inside the derated quantum and
no bracket is needed for it. Rail is the only subsector using hydrogen at all.

**[D]** Road-EV quantum, the sum of car, van, HGV, bus and motorcycle:

> **149.2579 TWh, consumption-side.**

**Excluded, with reasons:**

- **Rail, 10.7430 TWh** — electrified track drawing from overhead line or third
  rail, not a battery. Its consumption does rise slightly in cold (resistance,
  auxiliary heating) but not through battery chemistry or cabin heating off a
  traction pack, and no published curve covers it. Excluding it understates
  cold demand: adequacy-FAVOURABLE.
- **Other surface transport, 2.8379 TWh** — the CCC does not define this
  subsector's composition. All electric, no oil, which suggests light rail or
  tram. Excluded for the same reason as rail, same direction.

**One bias to declare when this is used.** The derating curve will be derived
from light-vehicle data. Applied unchanged to HGV, it likely OVERSTATES the
cold response of heavy goods, because cabin heating is a small share of a large
tractive load. Direction: adequacy-ADVERSE, against the pathway. Two mitigations
are available and one must be taken: give HGV its own segment with a declared
milder curve, or report the excluding-HGV case (120.5018 TWh) as the other end
of a bracket. **Do not apply the car curve to 149.2579 TWh and quote a single
number.**

## Gate 1.2 — the temperature-derating curve. **CLOSED.**

**Source.** Wu, Q. and Zhu, Y. (2025), "Effects of ambient temperature on
electric vehicle electricity consumption are reduced in a warming world",
*iScience* 28, 113328, doi `10.1016/j.isci.2025.113328`. Zotero `FWGCK2XC`,
PDF attached and extracted.

**How the licence problem dissolved.** The design named a commercial
telematics analysis as its primary source and could not verify its terms.
This peer-reviewed paper takes that same study as its benchmark — Argue
(2023), 5.2 million trips from 4,200 vehicles across 102 make-model-year
combinations — fits a global response function to it through a meta-analysis
of further studies, and deposits the result under **CC BY 4.0** (Zenodo
record 15755862, confirmed from the record's own metadata). So the curve is
citable, transcribable, peer-reviewed, and rests on the very dataset the
design wanted.

**[T]** The curve is the mean over the **233 published 0.5-degree grid cells**
in the box lon [−8, +2], lat [50, 59] — Great Britain — from `Figure 1.rar`,
`Predicted_Optimum_Temperature_Gradients_-48_60.csv`. Transcribed into
`data/reference/ev-fleet.toml` as 36 three-degree bands.

**GB optimum temperature: 21.4545 °C** (range 21.2171 to 21.6549 across the
233 cells — near-uniform, so one national curve is a fair simplification and
the spread is recorded so the claim can be checked).

Extra consumption over the optimum, the bands that matter for a GB winter:

| band °C | −12 to −9 | −9 to −6 | −6 to −3 | −3 to 0 | 0 to 3 | 3 to 6 | 18 to 21 |
|---|---:|---:|---:|---:|---:|---:|---:|
| extra % | 41.66 | 34.58 | 27.58 | 21.59 | 16.48 | 12.38 | 0.08 |

**The published curve is MILDER than the interim guess.** The indicative
measurement had used a piecewise reading of secondary anchors that put
roughly +25% at 0 °C; the published GB figure is +16.5% for 0 to 3 °C and
+21.6% for −3 to 0 °C. Re-running on the real curve lowers the 2010 peak
under unmanaged charging from 214.5 to 207.3 GW excluding heavy goods, and
from 226.8 to 217.8 GW including them. **The earlier figures overstated the
effect and are superseded.**

**Three biases declared in the reference file** and to travel with any use:
the underlying fleet is passenger cars, so applying it unchanged to heavy
goods overstates their cold response (adequacy-ADVERSE); the response is
fitted against monthly means and the overlay applies it to daily means, which
samples the cold tail more often than the fit saw; and the authors state
battery ageing is not modelled, which they say may understate long-term
temperature impacts (adequacy-FAVOURABLE).

**Second source, already in hand.** The paper's own meta-analysis cites
Yuksel and Michalek (2015), *Environmental Science & Technology* 49:3974–3980,
the standard regional-temperature study, and Steinstraeter et al. (2021),
*World Electric Vehicle Journal* 12:115, on low-temperature range. Cross-check
against the paper's prose: it reports range falling up to 30% in moderately
cold regions and up to 50% in colder ones, and temperature adding 11.7% to
global EV electricity historically. The GB curve tells the same story in
reciprocal units.

## Gate 1.3 — does the 2024 base shape carry an EV signature? **OPEN, expected trivial.**

Design §8 requires this check before the carve-out can be trusted: if the 2024
demand shape already contains a temperature-responsive EV signature, carving
the quantum out pro rata and adding a shaped overlay would double-count the
shape.

Expected to pass trivially — battery vehicles were a low single-digit
percentage of the GB fleet in 2024, so their contribution to that year's
half-hourly shape is negligible. **Expected is not measured.** The check is a
characterisation assertion on the 2024 trace and belongs with the other parse
pins.

## Gate 1.4 — plug-in arrival distribution. **OPEN.**

DfT *Electric Chargepoint Analysis 2017: Domestics*, Open Government Licence.
Licence is not in doubt; the transcription has not been done. Needed for the
unmanaged charging profile.

---

## Status

**Two gates of four closed, including both that were blocking.** The quantum is
transcribed and the HGV ambiguity is resolved by the CCC's own hydrogen column.
The derating curve is transcribed from a peer-reviewed, CC BY 4.0, GB-specific
source, which also dissolved the licence problem that had stalled the build.

Remaining: gate 1.3 (confirm the 2024 base shape carries no EV signature —
expected trivial, not yet measured) and gate 1.4 (the plug-in arrival
distribution, DfT under the Open Government Licence, no licence doubt).
**Neither blocks engine work.** Schema and engine can now start.
