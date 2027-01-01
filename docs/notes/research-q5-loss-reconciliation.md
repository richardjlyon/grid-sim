# Q5 — Which CCC loss figure governs at 2050?

Every figure below is marked **[T]** transcribed from a published CCC table,
sheet or sentence, or **[C]** constructed here by arithmetic on transcribed
figures, with the arithmetic shown. The distinction matters more than usual in
this note: **the CCC publishes no transmission-and-distribution loss figure or
rate for any year, in any of its four CB7 artefacts.** Every loss number in
this note, on both sides of the argument, is a residual.

This note exists to close the gate at task 1.4 of
`openspec/changes/ccc-2050-demand-losses`, which held that no `annual_scale`
may be set until the two CCC loss figures are reconciled.

---

## 1. Verdict

**The two figures are not two readings of the system. One of them is wrong,
and it can be shown to be wrong from the CCC's own published numbers.**

Sheet 7.5.3 implies **85.555 TWh** of losses at 2050 **[C]**. Sheet 10.4
publishes `Electricity 1 → Losses` = **105.770 TWh** **[T]**. The gap is
20.2 TWh and it is fully explained. About 17 TWh of it is electrolyser
conversion loss that has been booked inside the *electricity* Losses node,
because the Sankey's electrolysis arrow carries the **hydrogen coming out**
(72.40 TWh) rather than the **electricity going in** (89 TWh). The rest is
scope: 4.00 TWh of generation the diagram does not draw, 1.71 TWh of net
exports it does not draw either, and the difference between gross and final
demand.

**The recommendation is not to choose a loss figure at all.** Anchor the 2050
scenario on the **supply side**, where the two CCC datasets agree to within
0.3%:

| Route | Supply-side total at 2050 | Source |
|---|---:|---|
| Sheet 7.5.3 | 866.58 TWh available (generation 868.29 + imports 82.43 − exports 84.14) | **[C]** from **[T]** sheet values |
| Sheet 10.4 | 864.29 TWh (859.04 into `Electricity 1` + 5.25 hydrogen-fired routed direct) | **[C]** from **[T]** flows |
| Report prose | "by 2050 … 864 TWh generated" | **[T]**, CB7 §10.2.1 |

The disagreement between the two datasets is 2.29 TWh, or **0.26%** **[C]**.
The disagreement on losses is 20.2 TWh, or 24% of the smaller figure. Anchoring
where the sources agree, rather than adjudicating where they disagree, removes
the whole question from the critical path.

If the scenario must nonetheless carry an explicit loss quantum on its current
gross-demand construction, that figure is **85.555 TWh (9.87%)** — **not**
91.08. Section 4 explains why, because the investigation behind this note
recommended 91.08 and that recommendation is wrong.

---

## 2. The error in Figure 10.4: the electrolysis arrow carries hydrogen, not electricity

Three independent proofs, all from CCC publications.

**(a) The CCC publishes the electrolyser efficiency, and it fits to two decimal
places.** The methodology report gives electrolyser efficiency of 75% (2030),
77% (2035), 78% (2040), **81% (2050)** **[T]**, Table 12.2 "Key assumptions in
the Balanced Pathway – Hydrogen". CB7 states twice that **89 TWh** of
electricity goes to hydrogen production in 2050 **[T]**. Then:

- 89 × 0.81 = **72.09 TWh** of hydrogen, against the Sankey's drawn 72.40 and
  Table 7.7.1's published "electrolysis (TWh) = 72" **[C]**;
- 72.40 ÷ 0.81 = **89.383 TWh** of electricity, against the prose's 89 **[C]**.

The circle closes in both directions. The arrow is measured in hydrogen.

**(b) The diagram's sibling arrows are unambiguously output.**
`Gas CCS → Hydrogen 1` is 29.17 **[T]**, matching Table 7.7.1's "methane
reformation with CCS = 29 TWh" of hydrogen *produced* **[T]**. The `Gas CCS`
node balances exactly — 142.514 in against 42.40 + 29.17 + 13.694 + 57.25 out
**[C]** — so its conversion losses are already booked separately at
`Gas CCS → Losses`, which means the 29.17 must be hydrogen out, not gas in.
`BECCS` balances exactly too (101.952 both ways) **[C]**. By the diagram's own
convention the third arrow into `Hydrogen 1` is hydrogen as well.

**(c) The hydrogen totals add up only if all three arrows are hydrogen.**
Table 7.7.1 at 2050 gives 72 TWh electrolytic plus 29 TWh from methane
reformation **[T]**. The Sankey's three inflows to `Hydrogen 1` are
72.40 + 29.17 + 4.35 (BECCS) = 105.92 TWh **[C]**.

**The consequence.** `Electricity 1` balances exactly, 859.040 in and 859.040
out **[C]**, so `Electricity 1 → Losses` is a plug: whatever the other arrows
do not account for lands there. Booking 72.40 against an actual draw of 89.383
pushes the missing **16.983 TWh** into that plug. Corrected on the diagram's
own scope, the electricity losses are 859.04 − 677.145 − 89.383 − 3.724 =
**88.788 TWh, 10.34%** **[C]**.

**Two supporting checks.** At 2025 the same node is 34.221 TWh on 312.871 TWh
generated = **10.94%** **[C]** — and there is no electrolysis at 2025, so that
figure is uncontaminated. A grid that moves from 10.94% losses to 12.31% over
twenty-five years of network reinforcement is not credible; 10.94% to 10.34%
is. Separately, the same construction as sheet 7.5.3 at 2035 gives
525.480 − 443.541 − 29.0 = **52.939 TWh, 10.07%** **[C]**, against 9.87% at
2050 — two years landing within 0.2 percentage points.

**Caveat, stated plainly.** The 89.383 figure is constructed (72.40 ÷ 0.81),
not transcribed, and the CCC does not state the heating-value basis of its 81%.
If that basis differs from the one assumed elsewhere in the model, the split
between "electrolysis loss" and "network loss" moves — though the total the
fleet has to generate does not, which is the second reason to anchor on supply.

---

## 3. The reconciliation

Every line is exact arithmetic on published CCC numbers. No plugs.

| Line | TWh | Running | Rate |
|---|---:|---:|---:|
| Sheet 10.4, `Electricity 1 → Losses` at 2050, as published **[T]** | | **105.770** | 12.31% of 859.04 |
| less electrolyser conversion loss wrongly inside it (89.383 electricity in − 72.40 hydrogen out, at the CCC's own 81%) | −16.983 | 88.788 | **10.34%** of 859.04 |
| plus generation sheet 10.4 omits (868.29 − 859.04 − 5.25 hydrogen-fired routed direct to `Electricity 2`) | +4.000 | 92.788 | |
| less net exports, which sheet 10.4 does not draw at all (imports 82.43 − exports 84.14) | −1.710 | 91.078 | 10.51% of 866.58 |
| less the gross-versus-final demand basis (692.025 gross rather than 682.395 final, of which sheet 10.4 already routes 3.724 to synthetic fuel), and the rounding of electrolysis electricity to the published 89 | −5.523 | **85.555** | **9.87%** of 866.58 |

105.770 − 16.983 + 4.000 − 1.710 − 5.523 = 85.555 **[C]**. The two routes are
reconciled to three decimal places.

### The same thing as two balance sheets

| | Sheet 7.5.3 + full dataset | Sheet 10.4 as published |
|---|---:|---:|
| Generation | 868.29 **[T]** | 859.04 into `Electricity 1` **[C]** |
| Imports | +82.43 **[T]** | not drawn |
| Exports | −84.14 **[T]** | not drawn |
| **Available** | **866.58** **[C]** | **859.04** |
| To final consumers | 692.025 gross demand **[T]** | 677.145 `→ Electricity 2` **[T]** |
| Hydrogen-fired power delivered direct | (inside the above) | 5.25 **[T]** |
| To electrolysis | 89.0 (**electricity**) **[T]** | 72.40 (**hydrogen out**) **[T]** |
| To synthetic fuel | (inside gross demand) | 3.724 **[T]** |
| **Residual = losses** | **85.555 (9.87%)** **[C]** | **105.770 (12.31%)** **[T]** |

The two demand entries differ in kind: one is electricity in, the other is
hydrogen out. That single inconsistency is 84% of the 20.215 TWh gap **[C]**.

### An exact tie that confirms the reading

`Electricity 1 → Electricity 2` (677.1451338738594) plus `Hydrogen 1 →
Electricity 2` (5.25) equals the full dataset's economy-wide
`Energy: final demand electricity` at 2050 (682.3951338738594) to fourteen
significant figures **[C]** from **[T]** values, and the same holds at 2025
(278.64975608 in both). So the Sankey's electricity demand side *is* final
demand, and the 692.025 the scenario uses is a different quantity — gross
demand.

---

## 4. Correction to the investigation's own recommendation: do not use 91.08

The investigation that produced this note recommended 91.08 TWh as the figure
to use "if a loss quantum is nonetheless required". **That recommendation is
wrong for this scenario and must not be carried forward.** The reconciliation
above is sound; the fallback drawn from it is not.

91.078 TWh sits on a **final-demand** basis with net exports removed. Check it:

    available            866.580
    less losses           91.078
    = consumption        775.502   [C]

and 775.502 is exactly final demand 682.395 + electrolysis 89.383 + synthetic
fuel 3.724 **[C]**. But the scenario is built on **gross** demand:

    gross demand         692.025
    plus electrolysis     89.000
    = consumption        781.025   [C]

The two consumption figures differ by **5.523 TWh** **[C]**. Put another way,
781.025 + 91.078 = 872.103 TWh, which exceeds the 866.58 TWh actually available
by the same 5.523 **[C]** — the balance does not close. Using 91.08 alongside a
gross-demand target would double-count the fuel-supply and engineered-removals
electricity that gross demand already contains.

**On the gross-demand basis the scenario actually uses, the consistent figure
is 85.555 TWh (9.87%)** — which is simply 866.58 − 781.025 **[C]**, the figure
already in `openspec/changes/ccc-2050-demand-losses/design.md`. The 20 TWh
challenge from sheet 10.4 does not survive; the design's original number does.

Two loss figures are therefore defensible, and which one is right depends
entirely on which demand basis sits beside it:

| Demand basis | Consumption | Losses | Available | Grossing-up factor |
|---|---:|---:|---:|---:|
| Gross demand + electrolysis (**what the scenario uses**) | 781.025 | **85.555** | 866.580 | 1.1095 |
| Final demand + electrolysis + synthetic fuel | 775.502 | 91.078 | 866.580 | 1.1174 |
| Sheet 10.4 as published — **do not use** | 753.269 | 105.770 | 859.040 | 1.1404 |

All **[C]**. The two defensible factors differ by 0.7%; the contaminated one
differs from the scenario's by 2.8%, which is the whole substance of the
question.

---

## 5. Does the Sankey's rounding note rescue 105.77?

No — and this matters, because the cheap way to dismiss 105.77 would be to say
it is rounded, and that route is closed.

Sheet 10.4's Note 2 reads: "Useful energy and losses are illustrative estimates
and have been rounded to the nearest 100 TWh" **[T]**. The methodology report
resolves which losses it means:

> "The Sankey diagrams also include an estimate of the amount of final energy
> that is converted into useful energy to meet demand for energy services …
> **These estimates are rounded to the nearest 100 TWh.** … These useful energy
> demands are not calculated in our models, but instead are estimated based on
> the typical energy efficiencies of the predominant technologies used in each
> sector."
> — **[T]**, methodology report p. 48

The rounding therefore governs the **right-hand half** of the diagram: the
`Energy services` and `Losses 2` nodes, where the CCC applied coarse sector
efficiencies. It does not govern `Electricity 1 → Losses`, which is upstream
and is fixed by the node balance rather than estimated.

Empirically the sheet is not rounded to 100 anywhere: `Energy services` totals
969.89 TWh and `Losses 2` totals 473.43 TWh at 2050 **[T]**. **105.770 is a
precise number. It is simply measuring the wrong thing.**

---

## 6. What is actually inside the Losses node

The node is a single sink for the whole system's conversion and network losses,
fed at 2050 by five arrows **[T]**:

| Feeding arrow | TWh | What it is |
|---|---:|---|
| `Electricity 1 → Losses` | 105.770 | the electricity vector's residual |
| `Hydrogen 1 → Losses` | 40.720 | hydrogen conversion, storage and transport |
| `BECCS → Losses` | 58.556 | thermal conversion in biomass-with-CCS plant |
| `Gas CCS → Losses` | 57.250 | thermal conversion in gas-with-CCS plant |
| `Bioenergy 1 → Losses` | 11.266 | thermal conversion in unabated bioenergy |
| **total → `Losses 2`** | **273.562** | |

So at the aggregate level the node mixes thermal conversion with wires. The
sub-flow that matters here, `Electricity 1 → Losses`, is specific to the
electricity vector, but it is still a mixture of six things:

1. transmission and distribution losses — the thing we want;
2. storage round-trip losses. Sheet 7.5.3 Note 2 is explicit: "Figures are
   before losses through transmission, distribution, **and storage**" **[T]**.
   With 42.03 GW of grid storage at 2050 **[T]** this is not negligible, and
   the CCC does not separate it;
3. power-station own use, which the CCC nowhere isolates;
4. the electrolyser conversion loss, ~16.98 TWh **[C]** — which should not be
   here at all;
5. net exports, 1.71 TWh **[C]** — the diagram draws no trade, so they have
   nowhere else to go;
6. any generation the diagram omits, 4.00 TWh relative to sheet 7.5.3 **[C]**.

**Even corrected, this is not a wires loss rate.** Items 2 and 3 remain inside
it and the CCC publishes no split. Any scenario header quoting 85.555 or 9.87%
must say that it is a residual containing storage round-trip losses and station
load, not a transmission-and-distribution figure.

### A caution about sheet 10.4's general reliability

Every node in the 2050 diagram balances to zero except one: **`Hydrogen 1` is
105.920 in against 123.918 out, short by 17.998 TWh — exactly the
`Hydrogen 1 → Other 2` flow** (hydrogen into ammonia and methanol for shipping)
to five decimal places **[C]**. `SAF 2` is short by a trivial 0.043. So the
diagram contains at least one genuinely unbalanced node of 18 TWh. That is a
general reason not to treat any of its residual nodes as authoritative, and it
is independent of the electrolysis finding above.

---

## 7. Which side of the meter is our demand shape on?

**`underlying_demand` is a generation-side quantity and must be matched against
the CCC's supply side (866.58 TWh), not against 692.025 or 682.395.**

Verified arithmetically from the project's own 2024 pack (GB 2024, **[C]** from
the pack's own **[T]** series):

| Item | TWh |
|---|---:|
| NESO `nd` (national demand) | 230.90 |
| + NESO embedded wind estimate | 16.97 |
| + NESO embedded solar estimate | 13.95 |
| **= `underlying_demand`** | **261.83** |

| Item | TWh |
|---|---:|
| Transmission-metered generation | 204.06 |
| Net pumped storage | −0.60 |
| Net interconnector flows | +33.30 |
| + embedded wind and solar | +30.92 |
| **= total generation + net imports** | **267.68** |
| less `underlying_demand` | −261.83 |
| **= residual** | **5.86** |

That 5.86 TWh residual is the station transformer load already recorded in
`docs/notes/d3-embedded-convention.md`. So:

> `underlying_demand` = total generation + net interconnector imports − station
> transformer load.

It contains transmission, distribution and storage round-trip losses in full,
because it is measured upstream of all of them. It is the direct analogue of
the CCC's "electricity available", less power-station own use.

**Practical consequence for `ccc-2050-demand-losses`.** The 2050 target should
be built from the supply side —

    generation 868.29 + imports 82.43 − exports 84.14 = 866.58 TWh available
    less power-station own use (CCC publishes nothing; GB 2024 outturn 2.5%)

— rather than by grossing up a consumption number. Power-station own use at
2050 is unpublished; it sits inside the CCC's loss residual but outside
`underlying_demand`, so applying the CCC loss figure to `underlying_demand`
without an own-use adjustment overstates the wires losses by roughly 2.5%
**[C]**, GB 2024 outturn. That belongs in the scenario header, not silently
absorbed.

---

## 8. Precision and provenance: these inputs are not yet in the repo properly

**Read this before setting any scenario value from this note.**

The four supply-side inputs the recommendation rests on — **866.58** available,
**868.29** generation, **82.43** imports, **84.14** exports — are traceable in
this repository only to `docs/notes/ccc-2050-independent-audit.md` (§Issue 2)
and to the prose of `openspec/changes/ccc-2050-demand-losses`. **They are not
in `data/reference/pathways-published.toml`, and they are not in any
checksummed data pack.** That file carries the CCC pathway's demand and
capacity but no generation, import or export series at all.

An audit note is a secondary source for this purpose. Before any scenario value
is set from these numbers they must be transcribed into
`data/reference/pathways-published.toml` with sheet and cell references in the
same style as the demand and capacity entries already there, and cross-checked
against the workbook. Until that is done, the figures in this note are
citable as an argument and **not** citable as an input.

Two further precision limits travel with them. The workbook's generation values
are published to two decimal places, so any loss residual derived from them
inherits that precision — the effect on `annual_scale` is in the sixth
significant figure, immaterial to results, but the derivation must say so
rather than imply exactness. And 89.383 TWh, the electricity into electrolysis,
is constructed from an efficiency whose heating-value basis the CCC does not
state (Section 2).

---

## 9. What this finding does not settle

**The CCC's loss rate is still far above NESO's, and this investigation does
not explain why.** The CCC's implied 2050 rate is **9.87%** **[C]**. FES 2025
Electric Engagement carries 14.959 TWh of transmission losses and 41.469 TWh of
distribution losses against 784.736 TWh of system demand — **7.19%** **[C]**,
from the values already in `data/reference/pathways-published.toml`. That is a
**2.7 percentage-point gap between two published GB/UK 2050 pathways**, worth
roughly 21 TWh on the CCC's own supply total **[C]**.

Part of it is definitional: the CCC residual contains storage round-trip losses
and power-station own use, which the FES figures do not, and the two are on
different geographic scopes (UK against GB). But nothing in this investigation
quantifies how much of the 2.7 points that accounts for, and the CCC publishes
nothing that would let it be quantified. **The gap is real, it is unexplained,
and it should be declared in the scenario header rather than left for a critic
to find.** The design's existing decision to prefer the source's own arithmetic
over an imported rate stands — but it stands on consistency, not on the CCC
figure being demonstrably better.

Three other things remain open, all of them because the CCC does not publish
them:

1. **A stated transmission-and-distribution loss rate**, separate from storage
   and own use. None exists in the advice report, the charts workbook, the full
   dataset or the methodology report. The methodology report explains why:
   "As distribution networks are not considered within the BID3 model, we
   worked with DESNZ to estimate the *costs* of reinforcing and maintaining
   distribution networks out to 2050" **[T]** — distribution is a cost overlay,
   not a modelled physical loss.
2. **What the 4.00 TWh of sheet 7.5.3 generation missing from sheet 10.4 is.**
   The likeliest candidate is non-biogenic waste generation — the full dataset
   carries 33.40 TWh of `primary demand non-bio waste` at 2050 **[T]** and
   sheet 10.4 has no waste source node at all — but the CCC does not say.
3. **The heating-value basis of the 81% electrolyser efficiency**, which fixes
   whether the electrolysis loss is 16.98 TWh or something else, and therefore
   how much of the 105.77 is genuinely wires.

### There is no third source

The full dataset workbook has **no loss variable at economy, sector, subsector
or measure level, and no generation or supply variable at all** **[T]**. Its
`Variable definitions` sheet lists 75 variables, of which the only electricity
ones are `final demand electricity`, `gross demand electricity` and `additional
gross demand electricity`. The workbook is a demand-side and emissions-side
dataset only. So the CCC publishes losses in exactly one place — Figure 10.4 —
and that place is the one shown above to be in error.

The September 2025 corrections log touches Figures 1.6, 2.2, 3.1, 3.4, 3.6,
4.6, 4.7, 5.2, 6.4, 7.12.2, 8.3 and 18.4 **[T]**. **It does not touch Figure
10.4, Figure 7.5.3, Table 7.7.1 or Table 12.2.** None of the numbers used here
has been corrected by the CCC.

One further inconsistency, noted for completeness and immaterial at this scale:
the full dataset gives synthetic-fuels gross electricity demand of 2.102 TWh at
2050 **[T]** while sheet 10.4 draws 3.724 TWh from `Electricity 1` to `SAF 2`
**[T]** — a 1.62 TWh disagreement between two CCC sources for the same
quantity **[C]**.

---

## 10. Sources

**CCC (2025) *The Seventh Carbon Budget* — advice report** (PDF).
https://www.theccc.org.uk/publication/the-seventh-carbon-budget/

- §7.5 "Electricity demand", p. 208: "Gross annual electricity demand more than doubles
  by 2050, increasing from 274 TWh in 2023 to 692 TWh in 2050… The production
  of hydrogen from surplus generation accounts for an additional 29 TWh of
  electricity use in 2035 and **89 TWh in 2050**."
- Table 7.7.1 "Key values in the Balanced Pathway for fuel supply", p. 237: "Low-carbon
  hydrogen production: electrolysis (TWh)" = 0 / 3 / 23 / 33 / **72**;
  "methane reformation with CCS (TWh)" = 0 / 11 / 14 / 26 / **29**;
  "Electrolyser capacity (GW)" = 0 / 1 / 8 / 10 / 20.
- §10.2.1, p. 362: "Only 313 TWh of electricity is generated annually" (2025); "By
  2050… **864 TWh generated**"; "**Final demand for electricity reaches 683
  TWh**… An additional **89 TWh of electricity (from surplus generation) is
  used to produce green hydrogen**", with the footnote "The numbers discussed
  here are final energy demands… They may therefore differ from numbers in
  Section 7.5 and Section 7.7, which focus on the gross demand for each form of
  energy."
- Figure 7.5.3 notes, p. 213: "Figures are before losses through transmission,
  distribution, and storage"; "'Other' includes unabated biomass, energy from
  waste, hydro, and combined heat and power. Low-carbon dispatchable includes
  gas CCS and hydrogen"; "Generation includes surplus electricity used for
  electrolytic hydrogen production."

*A caution on the page numbers.* These are printed pages, the convention
`data/reference/pathways-published.toml` already uses (it records Table 7.5.1
at p. 208 and the Figure 7.5.3 notes at p. 213, both of which match). But
`docs/notes/research-q1-ccc-heat-decomposition.md` cites the §10.2.1 "683 TWh"
sentence at p. 372 where this note has p. 362, and the §7.5 "692 TWh" sentence
at p. 207 where this note has p. 208. The ten-page discrepancy is unresolved —
probably printed page against PDF page — so anyone quoting §10.2.1 should check
it against the PDF and say which convention they used.

**CCC (2025) *The Seventh Carbon Budget — Charts and data in the report*, v2**
(.xlsx).
https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget-Charts-and-data-in-the-report-v2.xlsx

- Sheet **`10.4`** (Figure 10.4, energy flow diagram; 2050 in column D, 2025 in
  column C), by `Start → End` label: `Electricity 1 → Electricity 2`
  677.1451338738594; `Electricity 1 → Hydrogen 1` 72.40; `Electricity 1 → SAF
  2` 3.7244070043382282; `Electricity 1 → Losses` **105.77045912180199** (2025:
  34.22147382813837); `Hydrogen 1 → Electricity 2` 5.25; `Hydrogen 1 → Losses`
  40.71968995905108; `Hydrogen 1 → Other 2` 17.99770841247027;
  `Gas CCS → Losses` 57.25; `BECCS → Losses` 58.55624020508801;
  `Bioenergy 1 → Losses` 11.266098672300735; `Losses → Losses 2`
  273.56248795824183; `Gas CCS → Hydrogen 1` 29.17; `BECCS → Hydrogen 1` 4.35.
  Inflows to `Electricity 1` at 2050 (Nuclear 78.81, Offshore wind 509.34,
  Onshore wind 107.42, Solar 92.59, Other renewables 0.42, Gas CCS 42.40, Gas 1
  4.53, Bioenergy 1 2.54, BECCS 11.06 + 9.93) sum to 859.040; at 2025 to
  312.8712299090694. Notes block, Note 2: "Useful energy and losses are
  illustrative estimates and have been rounded to the nearest 100 TWh"; Note 4:
  "For simplicity, small flows of energy (<1 TWh) have been excluded."
- Sheet **`7.5.3`** (Figure 7.5.3, capacity and generation mix), generation mix
  block, 2050 column: Nuclear 78.81, CCS Biomass 9.93, Offshore wind 509.34,
  Onshore wind 107.42, Solar PV 92.59, Low-carbon dispatchable 47.65, Unabated
  gas 0, Other generation 22.55 (**total 868.29**), Imports 82.43, Exports
  −84.14. 2035 column: total generation 510.12, Imports 61.03, Exports −45.67.
  Capacity block, 2050: Grid storage 42.03 GW, Interconnection 27.938 GW.
  **Row and column references still need transcribing — see Section 8.**

**CCC (2025) *The Seventh Carbon Budget — full dataset*** (.xlsx).
https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget-full-dataset.xlsx

- Sheet `Variable definitions`: 75 variables; no loss variable; the
  gross-demand double-counting warning ("They cannot be aggregated across
  energy carriers to economy-wide level as this would incur double counting").
- Sheet `Economy-wide data`, Balanced Pathway, United Kingdom:
  `Energy: final demand electricity` 2050 = **682.3951338738594**, 2035 =
  443.1443261675042, 2025 = 278.64975608093107; `Energy: gross demand
  electricity` 2050 = **692.0252594617826**, 2035 = 443.5405884900234;
  `Energy: primary demand non-bio waste (direct method)` 2050 =
  33.40206276124245.
- Sheet `Subsector-level data`, Balanced Pathway, 2050: `Fuel supply /
  Low-carbon hydrogen supply`, `Energy: gross demand electricity` = **0** —
  which confirms that electrolysis electricity is genuinely outside the 692.025
  and must be added separately, as the scenario does; `Fuel supply / Synthetic
  fuels` = 2.102074585374933.

**CCC (2025) *Methodology report: CCC carbon budgets advice***.
https://www.theccc.org.uk/wp-content/uploads/2025/05/Methodology-report-CCC-carbon-budgets-advice-2025.pdf

- pp. 46–48, Box 1.3 "Measuring energy demand" and "The energy system": the
  primary/secondary/final/useful framework; the "rounded to the nearest 100
  TWh" statement quoted in Section 5; "This wasted energy is added to our
  modelled estimates of losses earlier in the process (for example,
  inefficiencies in using primary sources of energy and transmission losses)."
- p. 345, **Table 12.2** "Key assumptions in the Balanced Pathway – Hydrogen",
  Efficiency (%): **Electrolyser 75% / 77% / 78% / 81%** for 2030 / 2035 / 2040
  / 2050; methane reformation with CCS 80% throughout; biomass gasification
  with CCS 54% / 55% / 56% / 60%.
- p. 344, "Electrolysis": "In the Balanced Pathway there is 10 GW of installed
  electrolyser capacity in 2040, doubling by 2050. This **produces 33 TWh of
  hydrogen in 2040, rising to 72 TWh in 2050**."
- p. 288, "Distribution networks": distribution is costed, not modelled — the
  reason no loss rate is published.
- Searched throughout for a transmission or distribution loss rate: the only
  distribution-loss figure in the document is 20% for **heat networks**, which
  is unrelated.

**CCC (September 2025) *Seventh Carbon Budget and devolved carbon budgets
advice — corrections log***.
https://www.theccc.org.uk/wp-content/uploads/2025/02/Seventh-Carbon-Budget-and-devolved-carbon-budgets-corrections-log.pdf
Full table reviewed; nothing affecting Figure 10.4, Figure 7.5.3, Table 7.7.1
or Table 12.2.

**Within this repository**

- `data/reference/pathways-published.toml` — FES 2025 Electric Engagement 2050:
  `demand_twh` 784.736, `losses_transmission_twh` 14.959,
  `losses_distribution_twh` 41.469 (the 7.19% in Section 9); CCC Balanced
  Pathway 2050: `demand_twh` 692.025, `surplus_electrolysis_excluded_twh` 89.0.
  Carries **no** CCC generation, import or export figures — see Section 8.
- `docs/notes/ccc-2050-independent-audit.md` §Issue 2 — the present, and only,
  home of the 866.58 / 868.29 / 82.43 / 84.14 figures.
- `docs/notes/d3-embedded-convention.md` — the `underlying_demand` definition
  and the 5.86 TWh station transformer load.
- `openspec/changes/ccc-2050-demand-losses/` — the change this note unblocks;
  task 1.4 is the gate, `design.md` D1 the apportionment.
- Project data used for Section 7 only, read-only, from the main checkout:
  `data/packs/2024/processed/demand_2024.parquet` and
  `generation_by_fuel_2024.parquet`.

Working files, scratch only: `/private/tmp/gridsim-research/`.
