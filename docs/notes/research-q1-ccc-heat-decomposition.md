# Q1 — Does the CCC publish buildings heat separately? Findings

## 1. Verdict

**Yes for homes, no for other buildings, and not as heat — as electricity.** The CCC's full dataset splits residential buildings into three subsectors, two of which are heat (`Heat in existing homes`, `Heat in new homes`) and one of which is everything else (`Other home energy use`), each with its own 2050 electricity figure. So the heat *electricity* component of the published total can be **transcribed** for homes — 140.09 TWh of the 692 TWh — but commercial and public buildings are not split at all, and the CCC nowhere publishes **delivered heat** in TWh, which is what our overlay is parameterised on.

The single biggest uncertainty is therefore the **conversion from electricity to delivered heat**: the CCC publishes no coefficient of performance, no seasonal efficiency, and no heat quantum for buildings. The only published handle is a whole-economy "ambient heat" flow of 176.76 TWh in the Sankey diagram, which is not split between homes, other buildings and industry.

My recommendation (Section 4) is to sidestep that gap entirely by reconciling on **electricity** rather than on delivered heat.

## 2. The numbers

### 2a. Buildings electricity at 2050 — the decomposition (all TRANSCRIBED)

Source: `The-Seventh-Carbon-Budget-full-dataset.xlsx`, sheet **`Subsector-level data`**; filter `scenario = Balanced Pathway`, `country = United Kingdom`, `variable = Energy: gross demand electricity`, `year = 2050`. Row numbers in that sheet given for exactness.

| Sector | Subsector | 2050 electricity (TWh) | Sheet row |
|---|---|---|---|
| Residential | Heat in existing homes | **108.814** | 29615 |
| Residential | Heat in new homes | **31.277** | 30343 |
| Residential | Other home energy use | 94.618 | 31071 |
| Non-residential | Commercial | 92.659 | 28159 |
| Non-residential | Public | 28.072 | 28887 |

**DERIVED (addition only):**
- Residential heat electricity = 108.814 + 31.277 = **140.091 TWh**
- Residential total = 234.709 TWh; non-residential total = 120.731 TWh; all buildings = **355.440 TWh**
- Heat's share of the 692.025 TWh our scenario uses: **20.2 %**
- Non-heat remainder after deleting residential heat only: **551.934 TWh**

**Independent cross-check (TRANSCRIBED, and it matches exactly):** `Charts-and-data` workbook, sheet **`10.4`** (Figure 10.4, energy-system Sankey), row 32, flow `Electricity 2 → Buildings`, 2050 column = **355.44 TWh**. Two different publications of the same quantity agree to the pence, which is good evidence the subsector rows are the real decomposition and not a presentational artefact.

### 2b. Scope and loss basis

- **Scope is United Kingdom, not GB.** The `country` column contains only `United Kingdom` at economy, sector and subsector level. There is no GB variant and no devolved split in this workbook. (TRANSCRIBED.)
- **The figures are final demand — at the meter, before network losses.** Two pieces of evidence. First, at sector level `Energy: final demand electricity` and `Energy: gross demand electricity` are **identical** for both buildings sectors (difference 0.00 TWh; they differ only for Fuel supply and Engineered removals, which consume electricity indirectly). Second, Figure 10.4 puts losses on a separate branch: `Electricity 1 → Losses` = **105.77 TWh** in 2050, upstream of the `Electricity 2` node that feeds the sectors. Box 10.2 (p. 367) states explicitly that transmission and distribution losses fall *between* the secondary and final stages. (Both TRANSCRIBED; the 0.00 difference is DERIVED by subtraction.)
- Confirming the totals: `Energy: final demand electricity` summed over all sectors = **682.40 TWh**, matching the report's "Final demand for electricity reaches 683 TWh" (p. 372). Gross = **692.03 TWh**, matching "274 TWh in 2023 to 692 TWh in 2050" (p. 207). Our scenario's 692.025 is the gross figure. (DERIVED sums; report sentences TRANSCRIBED.)

### 2c. Electrified share of building heat at 2050

**TRANSCRIBED**, Table 7.2.1 "Key values in the Balanced Pathway for residential buildings" (p. 161):

| | 2025 | 2030 | 2035 | 2040 | **2050** |
|---|---|---|---|---|---|
| Proportion of homes with a heat pump | 2% | 6% | 26% | 52% | **80%** |
| Proportion of homes with a low-carbon **electrified** heating system | 9% | 16% | 39% | 68% | **100%** |

The unrounded 2050 values are in the charts workbook, sheet **`7.2.4`**, rows 15 and 17: heat pump **79.66 %**, low-carbon heating **100.00 %**.

**TRANSCRIBED**, Table 7.9.1 (p. 253): share of **commercial** heat delivered by low-carbon technology reaches **100 %** by 2050 (35 % in 2025); **public sector** likewise **100 %** (3 % in 2025). Note the corrections log revises the 2030/2035/2040 entries of this row (public 23 % / 71 %; commercial 43 % / 75 % / 87 %) but leaves 2050 at 100 %.

The report's own words: "Low-carbon heating is installed in all homes by 2050. In our pathway, this is all electric with no role for hydrogen in home heating" (p. 162).

**Residual non-electric heat energy in 2050 (TRANSCRIBED, same subsector sheet, other fuel variables):** existing homes still burn 6.16 TWh bioenergy, 0.57 TWh gas, 0.02 TWh oil. Commercial retains 0.31 TWh oil, 0.25 bioenergy, 0.10 gas, 0.11 solid; Public 0.63 TWh oil, 0.03 gas. So "100 % low-carbon" is not "100 % electric" — about 6.8 TWh of residential heat is biomass, roughly 5 % of that subsector.

### 2d. Technology split — ASHP / GSHP / heat networks

The CCC gives this **only at 2040**, and only as shares of systems installed, not of heat or electricity. **TRANSCRIBED**, report pp. 163–166:

- Individual heat pumps — **75 %** of low-carbon heating systems installed by 2040. Within that: **air-source 94 %, ground-source 0.4 %, hybrids 6 %**.
- Communal heat pumps — **3 %**
- Low-carbon heat networks (district heating) — **9 %**
- Direct electric heating (resistive and storage) — **13 %**

For non-residential: "Heat networks deliver **22 %** of heat demand in non-residential buildings by 2040" (p. 254). "By 2040, **88 %** of non-residential heating is delivered by low-carbon sources, compared to 24 % today."

**A more useful cut, TRANSCRIBED at 2050** from sheet `Measure-level data` (`variable = Energy: additional gross demand electricity`, i.e. electricity added relative to the CCC's own baseline, so it is a *change* not a level). Residential existing homes, grouped by destination technology (`category6`):

| Destination technology | Added electricity 2050 (TWh) |
|---|---|
| ASHP + inflexible space heating + hot-water store | 60.87 |
| Electric storage heating + flexible SH | 12.31 |
| Hybrid (ASHP + electric hot water) + inflexible SH | 9.19 |
| Heat network | 7.63 |
| ASHP variants, other (new radiators, flexible SH, communal) | −0.06 net |
| GSHP, all variants | **+0.18 net** |
| Electric resistive variants | 1.19 |
| Energy-efficiency and behaviour measures | −3.66 |

Ground-source is essentially absent — 0.18 TWh against 60-odd for air-source. That is the CCC's own portfolio and it is overwhelmingly air-source, which is the unfavourable case for cold snaps.

Non-residential, same variable and year, by named measure: air-to-water heat pumps **+10.75 TWh**, district heat networks **+10.88 TWh**, air-to-air heat pumps **−2.19 TWh** (they displace existing electric heating), electric resistive **+0.56 TWh**; total low-carbon heating **+19.99 TWh**.

### 2e. Delivered heat — the closest published quantities

- **Figure 10.4, sheet `10.4`, row 104: `Ambient heat → Energy services` = 176.76 TWh in 2050** (0 in 2025 — the 2025 diagram appears simply not to show it, which is itself odd given heat pumps exist today). This is the heat lifted out of the air and ground by every heat pump in the economy. It is **not split** between homes, other buildings and industry. (TRANSCRIBED.)
- Same sheet, row 105: `Buildings → Energy services` = **347.90 TWh**, and `Buildings → Losses 2` = **16.59 TWh** in 2050. These sum to 364.49, which equals the buildings gross demand total across all fuels (364.50) — so this is *useful energy from purchased fuel*, with ambient heat bypassing the buildings node entirely. It is not delivered heat.
- Charts sheet **`7.3.3`**, row 22: "Industrial heat pump capacity", unit stated as **TWh**, 2050 = **53.83**. The label says capacity but the unit says energy; on the face of it this is industrial heat-pump *heat output*. (TRANSCRIBED, with the label/unit mismatch noted.)

**DERIVED — a hard published bracket on residential delivered heat.** Since efficiency cannot be below 1, and since the whole economy's ambient heat is 176.76 TWh:

> residential delivered heat lies between **140.09 TWh** (all-resistive floor) and **316.85 TWh** (140.09 + the entire economy's ambient heat, which is impossible because industry and non-residential buildings also run heat pumps).

Equivalently, the CCC's implied residential system-average seasonal efficiency is between **1.0 and 2.26**, and realistically nearer the middle given 13 % direct electric heating. The report's only stated efficiency anchor is qualitative: "heat pumps are around three-to-four times more efficient than gas boilers" (p. 364).

### 2f. Extreme cold

Almost nothing, and what exists is about the *system*, not about heat:

- **The pathway is dimensioned to a 1-in-20 adverse weather year**, modelled hourly to 2050, on the NESO security and quality of supply standard (p. 215, Box 7.5.1 p. 216). (TRANSCRIBED.)
- **The published annual TWh figures are for an average weather year**, not the 1-in-20: "We base our emissions, generation, and variable costs for the Balanced Pathway on the weather corresponding to an average emissions year" (Box 7.5.1). So 692 TWh is a mean-weather number, not a cold-year number. This directly supports the record-mean reconciliation in D1 of the design.
- The 1-in-20 work rests on a **commissioned Newcastle University study — Bloomfield H. (2025), footnote 110, marked "Unpublished."** The weather-adversity basis of the CCC's whole security case is not in the public domain.
- The residential **baseline** assumes "demand for heating slightly declining as the climate warms" (p. 42). The CCC's 2050 heat demand is therefore for a *warmed* 2050 climate.
- Historical emissions charts carry a "temperature-adjusted" series, so the CCC does weather-correct the past — but publishes no degree-day base, no peak heat assumption and no cold-weather coefficient of performance anywhere.

## 3. What is not published

Plainly:

1. **Delivered heat to buildings, in TWh.** Not at any year, not at any sector level. Only the electricity used to deliver it.
2. **Any coefficient of performance or seasonal efficiency**, for any heating technology, at any temperature. Nothing in the report, nothing in the variable definitions, nothing in the measure definitions. The only statement is "around three-to-four times more efficient than gas boilers."
3. **Non-residential buildings heat, separated from other non-residential electricity.** Commercial and Public are single undifferentiated subsectors. The only handle is the +19.99 TWh of *added* low-carbon-heating electricity at 2050; the underlying level is unavailable.
4. **The split between space heating and hot water.** The overlay needs a hot-water fraction; the CCC gives none.
5. **A 2050 technology portfolio.** The ASHP/GSHP/heat-network shares are published for 2040 only, and as shares of installations, not of heat or electricity.
6. **The ambient-heat flow split by sector** — the one number that would let delivered heat be derived cleanly.
7. **Any GB-only or devolved cut** of these figures. UK only, in both workbooks.
8. **Degree-day bases, peak heat demand, or cold-weather efficiency derating.** Nothing.
9. **A heat-in-new-homes technology breakdown.** That subsector is a single measure ("Heat in new build", 31.28 TWh) with no category detail at all.

One further caveat worth carrying: the September 2025 corrections log states that the reports "have not been reissued to include these corrections." One correction concerns non-residential buildings and says it "would also slightly change associated energy demand and cost variables for non-residential buildings" — without quantifying the change. So the 120.73 TWh non-residential figure carries a small, unquantified, acknowledged error. The residential figures are unaffected (the only residential corrections are to an N₂O abatement metric and to a public-spend chart).

## 4. If construction is needed — the route I would recommend

It is needed, but less of it than the design anticipated. Here is the route, in order.

**Step 1 — Take the residential heat electricity as transcribed, and delete exactly that.** 140.091 TWh comes out of the 692.025 TWh total. The non-heat remainder is 551.934 TWh, keeps the 2024 shape, and is scaled as now. This half of the decomposition is the CCC's own number, not ours, and D2's decision gate should record "transcribed" for it.

**Step 2 — Leave non-residential heat inside the remainder, and declare it.** There is no honest way to pull it out: the CCC does not publish it, and any figure we invented would be a construction sitting inside the one part of the change that is otherwise clean. Its magnitude is at least 20 TWh and plausibly 40–60. Leaving it weather-blind **understates** the cold-year peak, which runs in the same favourable direction as the two understatements already named in D5 — so it belongs on that list, as a third named item, not treated as a defect to be patched.

**Step 3 — Reconcile on electricity, not on delivered heat.** This is the substantive recommendation and it changes D2. The overlay is parameterised on delivered heat, and the CCC does not publish delivered heat — but it *does* publish the electricity, which is what the overlay ultimately produces. So: fix the portfolio and the coefficient-of-performance curves first, then solve for the delivered-heat quantum that makes the overlay's **record-mean annual electrical output equal 140.091 TWh**. The CCC's published number becomes the constraint rather than an input, the double-count risk in D1 closes arithmetically at the record mean by construction, and we never have to invent a coefficient of performance the CCC declined to publish.

What this rests on: that the overlay's coefficient-of-performance curves are a fair representation of the 2050 fleet. They are ours, not the CCC's. The calibration transfers that assumption into the heat quantum — a different portfolio gives a different quantum for the same electricity. Which is precisely why D3's sweep matters, and the sweep should now be run **re-calibrating the quantum at each portfolio**, so every portfolio reproduces the CCC's electricity at the mean and they differ only in their cold-snap behaviour. That isolates the thing under test.

**Step 4 — Gate the calibration on the published bracket.** If the calibrated quantum implies a residential system-average seasonal efficiency outside **1.0 to 2.26** (Section 2e), stop — the result contradicts the CCC's own Sankey and something is wrong upstream. This is a real, published, checkable gate, and it is stronger than the "reconcile the annual total" gate in the migration plan because it constrains the *physics* rather than the arithmetic.

**Step 5 — Portfolio, declared from the CCC's own 2040 figures.** Use air-source 94 %, ground-source 0.4 %, hybrids 6 % within heat pumps, and 75 / 3 / 9 / 13 across individual heat pumps, communal, heat networks and direct electric. Declare loudly that these are **2040** shares carried to 2050 because the CCC publishes no 2050 split, and that the 2050 measure-level data corroborates the direction (ground-source contributes 0.18 TWh of added electricity against 60.87 for air-source). This matters for the answer, not just for provenance: an almost-entirely air-source fleet is the case where the cold snap degrades efficiency and raises demand in the same hours.

**Step 6 — Four declarations that must go in the scenario header.**

1. *Heat quantum is calibrated, not transcribed.* The electricity is the CCC's; the heat is ours, derived to reproduce it.
2. *UK heat on a GB temperature trace.* This resolves the design's open question. The existing UK-as-GB convention carries UK quantities unadjusted, and the CCC publishes no GB cut, so consistency says carry the UK heat quantum unadjusted too — but say so, because the temperature trace really is GB-only and the two are on different footings here.
3. *Climate basis mismatch, conservative direction.* The CCC's heat demand is for a warmed 2050 climate (p. 42). Calibrating it against historical degree-days puts a warm-climate heat quantum onto a colder weather record, which **overstates** heat slightly. Conservative, and it partly offsets the non-residential omission in Step 2.
4. *Hot-water fraction is ours.* The CCC publishes no space-heating/hot-water split.

**Step 7 — What I would not do.** Do not try to derive delivered heat from the 176.76 TWh ambient-heat flow. It is a genuinely useful *bound* (Step 4 uses it as one) but allocating it between homes, other buildings and industry requires two unpublished numbers — industry's and non-residential's heat-pump efficiencies — and the resulting quantum would be no better than the calibration in Step 3 while looking considerably more authoritative than it is.

## 5. Sources

| Claim | Location |
|---|---|
| Residential/non-residential 2050 electricity by subsector | `The-Seventh-Carbon-Budget-full-dataset.xlsx`, sheet `Subsector-level data`, rows 28159, 28887, 29615, 30343, 31071 (col G = value); filter Balanced Pathway / United Kingdom / `Energy: gross demand electricity` / 2050 |
| Final vs gross electricity identical for buildings | Same workbook, sheet `Sector-level data`, variables `Energy: final demand electricity` and `Energy: gross demand electricity`, 2050 |
| Variables available at each level | Same workbook, sheet `Variable definitions` |
| Technology detail of added heating electricity | Same workbook, sheet `Measure-level data`, columns `category5`/`category6`/`measure_name`, `Energy: additional gross demand electricity`, 2050 |
| Measure descriptions (A2W, A2A, DH etc.) | Same workbook, sheet `Measure definitions`, rows 123–158 |
| Buildings electricity 355.44 TWh; ambient heat 176.76 TWh; electricity losses 105.77 TWh | `The-Seventh-Carbon-Budget-Charts-and-data-in-the-report-v2.xlsx`, sheet `10.4` (Figure 10.4), rows 32, 98, 104–105, column M (2050) |
| Heat pump 79.66 % / low-carbon heating 100 % of homes, unrounded | Same workbook, sheet `7.2.4` (Figure 7.2.4), rows 15 and 17 |
| Industrial heat pump 53.83 TWh 2050 | Same workbook, sheet `7.3.3` (Figure 7.3.3), row 22 |
| Table 7.2.1 residential key values | `The-Seventh-Carbon-Budget.pdf`, p. 161 |
| Individual HP 75 % / communal 3 % / heat networks 9 % / direct electric 13 %; ASHP 94 %, GSHP 0.4 %, hybrids 6 % | Same PDF, pp. 163–166 |
| "Low-carbon heating installed in all homes by 2050… all electric, no role for hydrogen" | Same PDF, p. 162 |
| Table 7.9.1 non-residential key values; heat networks 22 % of non-res heat by 2040; 88 % low-carbon by 2040 | Same PDF, pp. 253–254 |
| 1-in-20 adverse weather dimensioning; average-weather-year basis for published figures; Bloomfield (2025) unpublished | Same PDF, p. 215 and Box 7.5.1 p. 216; footnote 110 |
| Residential baseline: heating demand declines as climate warms | Same PDF, p. 42 |
| Box 10.2, energy measured at primary/secondary/final/useful with losses between stages | Same PDF, p. 367 |
| Heat pumps "three-to-four times more efficient than gas boilers"; final demand 683 TWh | Same PDF, pp. 364 and 372 |
| Generation figures "before losses through transmission, distribution, and storage" | Same PDF, Figure 7.5.3 notes, p. 213 |
| Reports not reissued; non-residential energy demand carries an unquantified correction | `Seventh-Carbon-Budget-and-devolved-carbon-budgets-corrections-log.pdf`, pp. 1–2 |

Working CSV extracts written to `/private/tmp/gridsim-research/q1/` (scratch only — no repo or vault writes were made).
