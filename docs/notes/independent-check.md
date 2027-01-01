# The independent check (publication gate, check 4)

> **Pass marks fixed on 20 December 2026, before any run.** This file was
> committed with sections 1 to 5 only. The results in section 6 were added
> afterwards; nothing above them was changed after the first run. Agreed
> with Richard the same day: check 4 is to be met by comparing Grid Sim
> with other people's models on their own published inputs.

## 1. What is compared

Three comparisons. In each, the other model was built by someone else from
their own weather, demand and code. Grid Sim is given the same published
scenario and has to reach a comparable answer with its own.

| | Their model | Their published answer |
|---|---|---|
| A | Royal Society, *Large-scale electricity storage* (2023) | The hydrogen store a wind, solar and hydrogen system needs |
| B | NESO, Future Energy Scenarios 2025 (Electric Engagement, 2035 and 2050) and Clean Power 2030 (Further Flex and Renewables) | Yearly output by technology, peak, trade, curtailment |
| C | Climate Change Committee, Seventh Carbon Budget, Balanced Pathway 2035 and 2050 | Yearly output by technology and trade |

The PyPSA comparison is not one of these. It reads Grid Sim's own inputs.

## 2. Rules

1. **Fitted or free.** A row is FITTED when Grid Sim's input was set from
   that very figure. A match there proves nothing and is not counted. A row
   is FREE when Grid Sim has to work the figure out. Only free rows count.
2. **A miss is a miss.** No scenario and no pass mark is changed to turn a
   miss into a pass. A miss is recorded with its cause, where that can be
   traced. A run made to trace a cause is labelled a diagnostic and cannot
   rescue a miss.
3. **Runs.** On the Mac Mini, from branch `fix/hostile-review`, with the
   commit recorded beside each result.
4. **Verdict for each headline number**, one of three:
   - *Met*: every free row that bears on the number is inside its mark.
   - *Partly met*: some are, or the comparison tests only part of what the
     number rests on.
   - *Unmet*: the rows that bear on it miss, or nothing published can test it.

## 3. Comparison A: the Royal Society's hydrogen store

### What the Society published (report pages 20 to 31 and 62; figure 23)

- Demand 570 TWh a year, one modelled 2050 year (AFRY) repeated every year.
  Its highest demand is 98.4 GW.
- Wind and solar only, no imports. 80% wind and 20% solar; the wind 70%
  offshore and 30% onshore. Weather of 1980 to 2016 (Renewables.ninja).
- Hydrogen made at 74% efficiency and burnt at 55% (40.7% there and back),
  with 100 GW of generating plant.
- The smallest store that meets all demand (its "Vmin"), in TWh of hydrogen.
  The report gives the store with 20% added for safety; Vmin is that figure
  divided by 1.2.

| Case | Wind and solar, TWh a year | Electrolysers, GW | Store with 20% added, TWh | Smallest store, TWh |
|---|---|---|---|---|
| A1 | 741 | 89.4 | 123.1 | 102.6 |
| A2 | 760 | 77.7 | 95.6 | 79.7 |
| A3 | 800 | 58 | 76 | 63.3 |

- A4, the threshold: below 703.5 TWh a year of wind and solar, no store of
  any size meets demand. That is 133.5 TWh a year above demand.

### What Grid Sim is given

From the Society: the demand total, the 80/20 and 70/30 shares (read as
shares of energy), the two efficiencies, the 100 GW of generating plant, and
each case's wind and solar total and electrolyser size.

Grid Sim's own, because the Society's are not published or not licensed to
us: the demand shape (2024's, repeated every year as the Society repeated
its one year) and the weather (our ERA5 wind and solar files, 1985 to 2016,
the years the two records share).

The engine gives a store one power rating for both directions. The store is
set to 100 GW, and any surplus above the electrolyser size is removed before
the store sees it, which is what a smaller electrolyser does. Grid Sim's
store units are turned into hydrogen by: units × √0.407 ÷ 0.55.

### Pass marks

| Row | Free? | Pass mark |
|---|---|---|
| A1, A2, A3: smallest store | Free | Within 20% of the Society's smallest store, each case |
| A4: threshold | Free | The supply above demand at which the store ends the record as full as it began is within 20% of 133.5 TWh a year, so a threshold of 676.8 to 730.2 |

Why 20%: it is what the Society itself adds for weather its record did not
contain, and it is the gate's own mark for a rough sum. If Grid Sim cannot
meet demand with 100 GW of generating plant whatever the store, that case is
a miss.

Known beforehand, and which way it leans: the Society's demand is a 2050
shape with electric heating in it, peakier in winter than 2024's. That should
make Grid Sim's store smaller than the Society's, not larger.

Diagnostics that will be reported but cannot rescue a miss: the same cases
on all forty years (1985 to 2024), and with demand that follows each year's
temperature.

## 4. Comparison B: NESO's tables

Scenarios exactly as committed: `fes2025-ee-2035`, `fes2025-ee-2050` (both on
2024's weather) and `cp2030-gb-copperplate` (forty years, yearly mean). The
test is `grid-adequacy/tests/publisher_reconciliation.rs`. Its marks were
written before its first run and stand: **10% or 2 TWh, whichever is larger,
for each yearly energy figure; 5% for peak demand; 1% for yearly demand.**

| Row | Free? |
|---|---|
| Yearly demand | Fitted: demand is scaled to it |
| Offshore wind, onshore wind, solar (output plus stated curtailment) | Fitted: each fleet's output is scaled to it |
| Clean Power 2030 imports and exports | Fitted: the trade rule is sized to them |
| Peak demand | Free |
| Nuclear, biomass, biomass with capture, waste, hydro, gas with capture, unabated gas, hydrogen | Free |
| Net imports, and imports and exports separately (Future Energy Scenarios) | Free |
| Curtailment | Free. New row, same mark |
| Output from storage (Future Energy Scenarios) | Free. New row, same mark |

NESO's figures for the new rows, TWh a year:

| | 2035 | 2050 | Clean Power 2030 |
|---|---|---|---|
| Curtailment (offshore, onshore, solar) | 27.432 | 55.935 | 28.22 |
| Output from storage (batteries and long-duration) | 51.490 | 55.850 | not compared |
| Imports | 41.259 | 63.807 | fitted |
| Exports | 89.085 | 69.453 | fitted |

Known beforehand: both Future Energy Scenarios files have no trade at all
(their cables are switched off), so their trade rows will miss. The files
are on one weather year, 2024, and NESO states an average year.

## 5. Comparison C: the Committee's tables

Scenarios exactly as committed: `ccc-cb7-bp-2035` and `ccc-cb7-bp-2050` (2024's
weather) and `ccc-cb7-bp-2050-40y-heated` (forty years, yearly mean). The
last is the file every published Committee number rests on. Same test, same
marks. Source: the Committee's charts workbook, sheet 7.5.3. The Committee
publishes no peak demand and no curtailment figure.

| Row | Free? |
|---|---|
| Yearly demand | Fitted |
| Offshore wind, onshore wind, solar | Fitted |
| Nuclear, biomass with capture, other generation | Free |
| Low-carbon dispatchable plant (the backup): 20.54 TWh in 2035, 47.65 in 2050 | Free |
| Unabated gas, 2035: 14.19 TWh | Free |
| Net imports, and imports and exports separately (2035: 61.03 and 45.67; 2050: 82.43 and 84.14) | Free |

Two new rows for the forty-year heated file, mark 10%. None of the
Committee scenario files has trade, so the rows above for backup and trade
cannot both match. These two add them up so the comparison does not turn on
that choice:

| Row | The Committee | Grid Sim | Free? |
|---|---|---|---|
| C-short: energy that wind, sun, nuclear and the other steady plant could not supply | Backup output plus imports: 47.65 + 82.43 = 130.08 TWh a year | Backup output plus unserved energy | Free |
| C-spare: energy left over | Surplus sent to electrolysis plus exports: 89 + 84.14 = 173.14 TWh a year | Curtailment | Free |

**The backup capacity itself cannot be tested here.** Nobody else has
published the backup the Committee's system needs over forty winters, or its
peak demand in a cold one. Section 6 says what the 162 GW rests on. One
figure is reported beside it without a pass mark, because the inputs are not
the same: NESO's highest 2050 peak, 143.6 GW (Electric Engagement), against
the yearly peaks of the Committee's system in Grid Sim.

## 6. Results

First run 20 December 2026, on the Mac Mini, at commit `76c4136` (the tests
as first written; the pass marks at `d219826`). Every figure below is from
that first run. Nothing in sections 1 to 5 was changed afterwards. Tests:
`grid-adequacy/tests/independent_check_royal_society.rs` and
`grid-adequacy/tests/publisher_reconciliation.rs`. The values are pinned
(`check4.*` in `grid-adequacy/tests/pins.toml`); a row that missed is an
`#[ignore]`d test carrying what was measured.

**Score: 21 of 62 free rows inside their marks.** The Royal Society 4 of 4;
NESO 10 of 34; the Committee 7 of 24.

### A. The Royal Society: 4 of 4

| Row | The Society | Grid Sim | Difference | Mark | |
|---|---|---|---|---|---|
| A1: store at 741 TWh, 89.4 GW of electrolysers | 102.6 TWh | 106.8 TWh | +4% | 20% | pass |
| A2: store at 760 TWh, 77.7 GW | 79.7 TWh | 91.1 TWh | +14% | 20% | pass |
| A3: store at 800 TWh, 58 GW | 63.3 TWh | 71.5 TWh | +13% | 20% | pass |
| A4: threshold, TWh a year above demand | 133.5 | 129.3 | −3% | 20% | pass |

- In all three cases Grid Sim's store is at its lowest on 25 April 2011. The
  Society names 2009 to 2011 as the years that set its store.
- The forecast in section 3 was wrong: Grid Sim's stores came out larger
  than the Society's, not smaller.
- Grid Sim's highest demand is 103.7 GW against the Society's 98.4. The
  100 GW of generating plant was still enough in every half-hour.

Diagnostics (no pass mark; they cannot rescue or sink a row):

| | A1 | A2 | A3 | Threshold above demand |
|---|---|---|---|---|
| All forty years, 1985 to 2024 | 104.4 | 88.8 | 69.4 | 128.7 |
| Demand that follows each year's temperature | 124.9 (+22%) | 109.0 (+37%) | 88.8 (+40%) | 131.2 |

The second line matters. Grid Sim's own published store sizes are made with
demand that follows temperature. On the Society's cases that method asks for
22% to 40% more store than the Society. The Society says of its own method
that leaving out cold, still spells "will lead to underestimates of the need
for storage on shorter time scales" (page 20). So the direction is the one
the Society expects, but the size of that step has no independent check.

### B. NESO: 10 of 34

Model first, NESO second. TWh a year unless marked.

| Free row | 2035 | 2050 | Clean Power 2030 |
|---|---|---|---|
| Peak demand, GW | 81.7 / 82.0 pass | 142.4 / 143.6 pass | 58.5 / 62.4 **miss** |
| Nuclear | 35.8 / 37.2 pass | 140.5 / 143.4 pass | 22.5 / 25.3 **miss** |
| Waste | 12.0 / 13.1 pass | 10.2 / 9.5 pass | – |
| Biomass | 4.9 / 1.6 **miss** | 4.5 / 0.4 **miss** | 15.0 / 15.6 pass |
| Hydro | 1.4 / 3.9 **miss** | 1.9 / 4.6 **miss** | 2.4 / 3.5 pass |
| Biomass with capture | 15.2 / 26.8 **miss** | 17.0 / 32.6 **miss** | – |
| Gas with capture | 18.5 / 23.6 **miss** | 72.5 / 49.7 **miss** | – |
| Unabated gas | 24.7 / 14.6 **miss** | 9.6 / 0.2 **miss** | 35.7 / 26.8 **miss** |
| Hydrogen | 0.5 / 1.3 pass | 20.2 / 11.7 **miss** | – |
| Net imports | 0 / −47.8 **miss** | 0 / −5.6 **miss** | fitted |
| Imports | 0 / 41.3 **miss** | 0 / 63.8 **miss** | fitted |
| Exports | 0 / 89.1 **miss** | 0 / 69.5 **miss** | fitted |
| Curtailment | 92.9 / 27.4 **miss** | 112.4 / 55.9 **miss** | 28.6 / 28.2 pass |
| Output from storage | 2.0 / 51.5 **miss** | 2.5 / 55.8 **miss** | not compared |

Causes, where traced:

- **No trade.** The two Future Energy Scenarios files have their cables
  switched off. NESO exports 89 and 69 TWh. Add NESO's exports to its
  curtailment and its spare energy is 116.5 and 125.4 TWh; Grid Sim's is
  92.9 and 112.4. So most of the curtailment gap is power NESO sells abroad
  and Grid Sim throws away. The gas rows are high for the mirror reason:
  NESO imports 41 and 64 TWh that Grid Sim has to burn fuel for.
- **Stores do not cycle.** Grid Sim keeps stores for shortfalls, so they give
  2 TWh a year where NESO's give 51 to 56. This is the known limit on the
  storage rule.
- **Plant NESO runs flat out.** NESO runs biomass with capture nearly all
  year, for its negative emissions. Grid Sim treats it as ordinary plant and
  turns it down when wind is plentiful. Hydro is held at 2024's low output.
- **The peak passes are luck, not a test.** 2024's demand shape, stretched to
  NESO's yearly total, happens to land near NESO's peak. No heating or
  vehicle model is involved. For 2030 the same stretch is 6% low.
- **The Clean Power 2030 curtailment pass is fragile.** The file has 46.5 GW
  of offshore wind, the middle of the government's range. NESO's table has
  50.6 GW, which gives 16 TWh a year more. Diagnostic, everything else as
  committed: at NESO's offshore output curtailment is **36.7 TWh against
  28.2, which would miss**, and unabated gas 28.5 against 26.8, which would
  pass.
- One weather year. The two Future Energy Scenarios files run on 2024 only;
  NESO states an average year.

### C. The Committee: 7 of 24

| Free row | 2035 | 2050, weather of 2024 | 2050, forty years, heated |
|---|---|---|---|
| Nuclear | 39.7 / 44.4 **miss** | 71.2 / 78.8 pass | 71.4 / 78.8 pass |
| Biomass with capture | 5.4 / 7.6 **miss** | 4.4 / 9.9 **miss** | 5.0 / 9.9 **miss** |
| Other generation | 28.0 / 29.1 pass | 17.5 / 22.6 **miss** | 20.1 / 22.6 **miss** |
| Backup (low-carbon dispatchable) | 23.5 / 20.5 **miss** | 68.9 / 47.6 **miss** | 94.5 / 47.6 **miss** |
| Unabated gas | 28.0 / 14.2 **miss** | – | – |
| Net imports | 0 / 15.4 **miss** | 0 / −1.7 pass | 0 / −1.7 pass |
| Imports | 0 / 61.0 **miss** | 0 / 82.4 **miss** | 0 / 82.4 **miss** |
| Exports | 0 / 45.7 **miss** | 0 / 84.1 **miss** | 0 / 84.1 **miss** |
| C-short: energy the steady plant, wind and sun could not supply | – | – | 126.2 / 130.1 pass (−3%) |
| C-spare: energy left over | – | – | 161.7 / 173.1 pass (−7%) |

Causes, where traced:

- **No trade**, as in B. The two "net imports" passes are empty: the
  Committee's imports and exports happen to cancel.
- **The backup does the imports' work.** In the forty-year file the backup
  gives 94.5 TWh a year and 31.7 TWh a year still goes unserved. The
  Committee has 47.65 TWh from backup and 82.43 TWh from abroad. The two sums
  are 126.2 and 130.1: the gap wind and sun leave is the same size in both
  models. What differs is who fills it.
- **Nuclear** runs at NESO's 76% availability; the Committee's own table
  implies 82%. **Biomass with capture** gives 44% of its full output over the
  year in Grid Sim and 88% in the Committee's table.

## 7. What this means for each headline number

| Headline number | Check 4 | Why |
|---|---|---|
| **Committee 2050 backup: 162 GW** (141 GW at the GB standard, 76 GW with every advantage) | **Unmet** | Nothing published can test it. See below |
| Committee 2050 shortfall: 1,268 TWh over forty years; hydrogen burnt, 257 TWh a year | **Partly met** | The yearly energy gap agrees with the Committee's own table to 3% (C-short). How much of it is shortfall and how much is imports is not tested: the file has no trade, and the Committee gives no hourly figure |
| Peak demand: 208.7 GW in 2010, 236.0 GW the highest | **Unmet** | No publisher gives a peak for this system. NESO's highest 2050 peak, for a different system, is 143.6 GW |
| Hydrogen store sizes (23.7 TWh; the geothermal store rows; Report No. 5's stores) | **Partly met** | The store sums and the weather pass 4 of 4 against the Society. The published sizes add demand that follows temperature, worth +22% to +40% on the Society's cases and not tested, and the heated ones add the heating model |
| Clean Power 2030 curtailment with no internal wires: 28.4 TWh | **Partly met** | Matches NESO's 28.2 on the committed file. Would miss (36.7) on NESO's own offshore fleet. Gas and nuclear miss |
| Clean Power 2030 with today's and planned wires (53.6 and 32.9 TWh); "the planned wires recover 82%" | **Unmet** | NESO publishes no curtailment by wire case |
| Curtailment and unserved energy of the Future Energy Scenarios and Committee pathway runs | **Unmet** | Curtailment is two to three times NESO's, for the traced reasons |
| Wind study: capture prices; curtailment at 60 and 80 GW | **Unmet** | Nothing published was compared |
| Geothermal: peak penalties | **Unmet** | Rest on the heating model, not tested |
| Frequency and inertia figures | **Unmet** | Tested against the record, not against another model |
| 2024 gas, wind and price figures | Not a check 4 matter | The record itself is the check (gate results, item 10) |

### What the 162 GW rests on

Nobody else has published the backup the Committee's system needs over forty
winters, so the number cannot be compared. It is built from five things:

| | GW | Tested by check 4? |
|---|---|---|
| Highest demand in forty years | 236.0 | **No.** It is Grid Sim's own: 2024's demand shape, heat pumps working harder as it gets colder, vehicles charging as homes did in 2017, and no flexibility |
| Less nuclear and other steady plant, at published availability | −14.4 | Availability is NESO's published figure |
| Less all storage at full power | −42.0 | The Committee's own capacity |
| Rough sum with no wind at all | 179.6 | |
| Model: backup needed, with the wind that actually blew | 162 | The weather record passes against the Society (A). The search itself matches PyPSA step for step, which checks the sums only |

- **The peak carries the number, and the peak has no independent check.**
  Over the forty years the yearly peak runs from 173.4 to 236.0 GW, with
  192.8 in the middle year. NESO's highest 2050 peak is 143.6 GW, for a
  system of similar size (785 TWh a year with electrolysis in it; the
  Committee's is 768 without) but with NESO's own heating, charging and
  flexibility. Grid Sim's mildest year is 21% above it and its middle year
  34% above.
- **What check 4 does support:** the long windless spells in the weather
  record (A), and the size of the yearly energy gap (C-short).
- **What it does not:** how high demand goes on a cold, still evening.
  Grant the Committee's flexibility and the number is 126 GW; managed
  charging, 110; full interconnection, 132; all four advantages, 76.

The one comparison that could test the peak: give Grid Sim's heating and
vehicle method NESO's own 2050 inputs. Richard agreed it on 20 December; its
marks are in section 8 and its result in section 9. It missed.

## 8. Second round: pass marks, fixed before its runs

Agreed with Richard on 20 December 2026, after he had seen section 7: test
the peak on NESO's own 2050 inputs, and give the Committee and NESO
comparisons the publishers' own yearly trade. This section was written and
pushed before either was run. The first round stands as it is: 21 of 62 on
the committed files.

### D. Peak demand, on NESO's 2050 inputs

**The question.** The 162 GW stands on Grid Sim's own figure for demand on
a cold evening. NESO publishes its 2050 peak and what it is made of. Give
Grid Sim's heating and vehicle method NESO's yearly energy and see what
peak comes out.

**NESO's figures** (Future Energy Scenarios 2025, Electric Engagement, 2050;
data workbook tables ED1 and FLX1, version 006):

| | |
|---|---|
| Peak demand | 143.625 GW |
| What NESO says it is | "the highest electricity demand seen across an average weather year", with network losses, "measured after all demand flexibility (other than V2G) eases the demand at peak" (report, page 127) |
| It leaves out electrolysis | 61.635 + 25.383 + 55.457 + 1.15 = 143.625: homes, industry "except Electrolysis", commerce, direct connections |
| Flexibility at peak, other than vehicle-to-grid | 42.680 GW: appliances 5.6, industry and commerce 3.8, smart charging 7.667, heat 25.613 (homes 20.865, others 4.748). It equals NESO's "combined flexibility" 67.007 less vehicle-to-grid 24.327 |
| **Peak before flexibility** | 143.625 + 42.680 = **186.305 GW** |
| Home heat at peak, before flexibility | heat pumps 28.683, resistive 6.313, storage heaters 0.491, district heat 5.392, plus the homes' heat flexibility 20.865 = **61.744 GW** at the meter |
| Vehicles at peak, before smart charging | 2.5 + 11.0 + 7.667 = **21.167 GW** at the meter |
| Yearly demand | 784,736 GWh, of which losses 56,427.559 and electrolysis 81,910 |
| Home heat electricity | heat pumps 58,504.928, resistive 14,642.921, storage heaters 30,116.55, district heat 17,720.246 GWh |
| Vehicle electricity | homes 54,370.4, commerce 77,377.8 GWh |

Check on the reading: NESO's "unconstrained peak electricity demand for
heat" is 80.494 GW; less its heat flexibility that is 54.881; its
heat-at-peak lines in ED1 add to 53.73. So the ED1 peak lines are after
flexibility, as the report says.

**What Grid Sim is given.** The Committee's forty-year heated file as the
template, so the method is exactly the one behind the 162 GW: demand that
follows temperature, the heating overlay with its measured daily shape, and
vehicles charging unmanaged on the measured home shape. No flexibility.
Inputs changed to NESO's, each grossed up for losses by NESO's own yearly
factor (784,736 over 728,308.441):

- Heat pumps and district heat on the air-source curve (the Committee
  file's convention for heat networks); resistive and storage heaters as
  resistive (Grid Sim has no storage heater; NESO counts moving their load
  as flexibility, which this comparison leaves out on both sides). The heat
  delivered is set so each draws NESO's yearly electricity.
- Vehicles: NESO's 131,748.2 GWh.
- Everything else, without electrolysis: 393,665.596 GWh at the meter, on
  the temperature-following shape with 2024's own heating taken out.
- Weather 1985 to 2024. Built in the test, in memory; no committed file
  changes.

**Rows and marks.**

| Row | NESO | Grid Sim | Mark |
|---|---|---|---|
| D1. Peak before flexibility | 186.305 GW | the middle of the forty yearly peaks | 5%, the mark the peak rows already carry |
| D2. Home heat at peak, before flexibility | 61.744 GW | heating's draw at each year's peak half-hour, middle of forty, less the loss gross-up | 10%, the mark a technology row carries |
| D3. Vehicles at peak, before smart charging | 21.167 GW | the same for vehicles | 10% |

"Middle of forty" because NESO's peak is for an average weather year: half
of years above, half below.

Diagnostics, no mark: the lowest and highest of the forty peaks; the
average of the forty; everything else at peak; D1 less NESO's own 42.680 GW
beside 143.625.

**What was already known when these marks were set.** NESO's sums above
(they need no run), and Grid Sim's peaks for the Committee's system: 192.8
GW in the middle year on 768 TWh. Scaled to NESO's 696 TWh that is roughly
175 GW, so D1 was expected to land near the edge of its mark. The marks are
the ones already in use, not chosen to fit.

**What the result will mean, fixed now.**

- D1 passes: peak demand moves from unmet to **partly met**, and so does the
  162 GW. Grid Sim's cold-evening method then agrees with NESO's for an
  average year with no flexibility. Two steps stay untested: from the
  average year to the coldest of forty, and the choice to grant no
  flexibility.
- D1 misses: both stay **unmet**, and the size and direction of the miss are
  reported beside the 162 GW.
- D2 and D3 say where an agreement or a miss comes from. A D1 pass with D2
  and D3 missing in opposite directions is reported as errors that cancel,
  not as agreement.

### E. The first-round comparisons again, with the publishers' trade

**Why.** The first round ran the Committee and NESO files with their cables
off, as committed. That skews the yearly tables: backup and gas do the work
of imports, and power the publisher exports is thrown away.

**What changes.** Nothing committed. The 162 GW is the no-imports figure
and its file stays as it is. In the test, each of the five files (the
Committee's 2035, 2050 and forty-year heated 2050; NESO's 2035 and 2050)
is given a trade series by the rule the Clean Power 2030 file already uses
(`scripts/pathway-supply/build.py`):

    net imports = a × (residual − r0), held within the cables' rating
    residual    = demand − wind − solar − nuclear − other must-take supply

The cables' rating is the publisher's own (the file's switched-off link).
The two free numbers are solved so that imports and exports over the file's
own run equal the publisher's yearly figures.

**Rows.** Imports, exports and net imports become fitted rows and drop out
of the count. Every other row keeps its publisher figure and its mark from
sections 3 to 5. For the forty-year file, C-short becomes backup + imports
+ unserved against 130.08, and C-spare becomes curtailment + exports
against 173.14.

**What it can and cannot show.** The rule assumes the neighbours always
take our surplus and always supply our shortage, whatever their weather.
That is favourable to the pathway. So this round can show whether the
yearly tables agree once trade is in them. It says nothing about whether
imports are there in a cold, still week, and it does not move the verdict
on the 162 GW.

**Reporting.** The score is given as a second line beside the first round's,
never in place of it.

## 9. Second round: results

First runs on 20 December 2026, on the Mac Mini: comparison D at commit
`ed7c6e4`, round two (E) at `ea9dbeb`; the marks at `d773b4f`. Nothing in
section 8 was changed afterwards, except the page number of NESO's
definition (127), found before the run. Tests:
`grid-adequacy/tests/independent_check_neso_peak.rs` and the round-two
tests in `publisher_reconciliation.rs`. Values pinned as `check4.neso_peak.*`
and `check4.trade.*`.

### D. Peak demand on NESO's 2050 inputs: 0 of 3

| Row | NESO | Grid Sim | Difference | Mark | |
|---|---|---|---|---|---|
| D1. Peak before flexibility | 186.3 GW | 169.8 GW | −9% | 5% | **miss** |
| D2. Home heat at peak, before flexibility | 61.7 GW | 49.9 GW | −19% | 10% | **miss** |
| D3. Vehicles at peak, before smart charging | 21.2 GW | 47.6 GW | +125% | 10% | **miss** |

**The verdict, by the rule fixed in section 8: peak demand and the 162 GW
stay unmet.**

What the miss looks like:

- **In total Grid Sim is lower than NESO, not higher.** On NESO's own
  yearly energy, with no flexibility on either side, Grid Sim's
  average-year peak is 16.5 GW below NESO's. This test gives no sign that
  the method overstates the peak as a whole.
- **The parts disagree, and by more than the total.** Against NESO, Grid
  Sim has more than twice the vehicles at peak (+26 GW at the meter), a
  fifth less home heat (−12 GW), and about a third less of everything else
  (65.8 GW against roughly 97 by subtraction). The total is as close as it
  is because these partly cancel. That is not agreement.

Diagnostics:

| | GW |
|---|---|
| Yearly peak: lowest, middle, average, highest of forty | 154.5, 169.8, 171.5, 204.0 (1987) |
| At the peak half-hour, middle of forty, as generated: heat, vehicles, everything else | 53.7, 51.3, 65.8 |
| D1 less NESO's own 42.7 GW of flexibility, beside NESO's 143.6 | 127.2 |
| Peaks between 17:00 and 20:00 | 40 of 40 |

Causes, as far as the files show them (not tested):

- **Vehicles.** Grid Sim gives every vehicle, lorries and company fleets
  included, the home charging shape measured in 2017. At the peak that is
  3.2 times the vehicles' average load. NESO's vehicles before smart
  charging are 1.4 times theirs. 59% of NESO's vehicle energy is
  commercial.
- **Home heat.** At the peak Grid Sim's heat is 3.6 times its average;
  NESO's is 4.5 times. Grid Sim spreads each day's heat as measured in
  heat-pump homes, which is flat. The Committee file's own header says homes
  heated as gas homes are today would be peakier.
- **Everything else.** Grid Sim leaves shops', offices' and factories'
  heating on the ordinary demand shape. NESO has 8 GW of commercial heat
  pumps at its peak, and its figure here includes 9.4 GW of appliance and
  industrial response added back.

**Why NESO says 144 GW and Grid Sim says 236 GW for 2050.** Three steps,
none of them the cold-evening method as a whole:

1. NESO takes off 42.7 GW of flexibility. The 162 GW grants none (with the
   Committee's flexibility the backup is 126 GW).
2. NESO's peak is for an average year. Grid Sim's coldest of forty is 20%
   above its middle year here (204.0 against 169.8) and 22% in the
   Committee's file (236.0 against 192.8). Nothing published tests that
   step.
3. The Committee's system is larger: 768 TWh a year against 696.

**What this means for the vehicles in the Committee's file (rough sum, not a
run).** Its vehicles draw 165.6 TWh a year, 18.9 GW on average. At Grid
Sim's 3.2 times that is about 60 GW at the peak; at NESO's 1.4 times it
would be about 27 GW. The managed-charging case already brackets this: with
it the backup is 110 GW, not 162. The points between were run the same day:
about 5 GW off for each tenth of charging that is managed
(`publication-gate-results.md`, last section).

### E. Round two, with the publishers' trade: 9 of 35

The same rows without trade, in round one: 10 of 35.

| Free row, TWh a year | Without trade | With trade | Publisher | |
|---|---|---|---|---|
| **NESO 2035** curtailment | 92.9 | 31.6 | 27.4 | miss (+15%) |
| output from storage | 2.0 | 0.1 | 51.5 | miss |
| nuclear | 35.8 | 36.2 | 37.2 | pass |
| biomass with capture | 15.2 | 23.8 | 26.8 | miss |
| biomass | 4.9 | 7.3 | 1.6 | miss |
| waste | 12.0 | 19.4 | 13.1 | miss (was pass) |
| hydro | 1.4 | 2.0 | 3.9 | pass (was miss) |
| gas with capture | 18.5 | 9.2 | 23.6 | miss |
| unabated gas | 24.7 | 3.5 | 14.6 | miss |
| hydrogen | 0.5 | 0.0 | 1.3 | pass |
| **NESO 2050** curtailment | 112.4 | 48.3 | 55.9 | miss (−14%) |
| output from storage | 2.5 | 0.2 | 55.8 | miss |
| nuclear | 140.5 | 140.9 | 143.4 | pass |
| biomass with capture | 17.0 | 18.3 | 32.6 | miss |
| biomass | 4.5 | 5.1 | 0.4 | miss |
| waste | 10.2 | 9.8 | 9.5 | pass |
| hydro | 1.9 | 1.8 | 4.6 | miss |
| gas with capture | 72.5 | 36.1 | 49.7 | miss |
| unabated gas | 9.6 | 2.6 | 0.2 | miss |
| hydrogen | 20.2 | 4.4 | 11.7 | miss |
| **Committee 2035** nuclear | 39.7 | 39.6 | 44.4 | miss |
| biomass with capture | 5.4 | 4.5 | 7.6 | miss |
| backup | 23.5 | 4.8 | 20.5 | miss |
| unabated gas | 28.0 | 3.1 | 14.2 | miss |
| other generation | 28.0 | 13.0 | 29.1 | miss (was pass) |
| **Committee 2050, weather of 2024** nuclear | 71.2 | 70.6 | 78.8 | miss (was pass) |
| biomass with capture | 4.4 | 2.2 | 9.9 | miss |
| backup | 68.9 | 17.6 | 47.6 | miss |
| other generation | 17.5 | 6.7 | 22.6 | miss |
| **Committee 2050, forty years, heated** nuclear | 71.4 | 71.3 | 78.8 | pass |
| biomass with capture | 5.0 | 4.7 | 9.9 | miss |
| backup | 94.5 | 47.3 | 47.6 | **pass (was miss)** |
| other generation | 20.1 | 17.0 | 22.6 | miss |
| C-short | 126.2 | 138.9 | 130.1 | pass (+7%) |
| C-spare | 161.7 | 173.1 | 173.1 | pass |

Unserved energy in the forty-year file falls from 31.7 to 9.2 TWh a year.

What it shows:

- **Trade does not make the yearly tables agree.** The score does not
  improve. Section 6 put most of the curtailment gap down to the missing
  trade, and that held. It did not hold for the plant rows.
- **What trade fixes:** curtailment (from two to three times NESO's to
  within 15%, still outside the 10% mark) and the Committee's forty-year
  backup output, which lands on the Committee's own figure.
- **What trade breaks:** gas, gas with capture, hydrogen and the
  single-year backup now run too little. The rule brings imports in whenever
  demand net of wind is high, ahead of home plant. The publishers' models
  bring imports in by price.
- **What trade does not touch:** stores still do not cycle (0.1 to 0.2 TWh
  against 51 to 56), and plant the publishers run flat out still runs
  part-time.
- **C-spare is nearly a sum, not a test.** Once wind, sun, demand and trade
  are all the publisher's, the energy left over follows from the others.
- This round does not move the verdict on the 162 GW (section 8).

### Clean Power 2030: the fleet changed after this round (20 December 2026)

Every Clean Power 2030 row above was judged on the file as it then stood,
with 46.5 GW of offshore wind, and stands as judged. Later the same day
Richard ruled that the files take NESO's own 50.65 GW. On that fleet the
curtailment row (stores idle) is a miss, 36.7 against 28.2; with stores
cycling it is 30.6; gas moves inside its mark. The re-run rows are in
`publication-gate-results.md`, section "Clean Power 2030 on NESO's offshore
fleet".

### The backup figure: both ends

Agreed with Richard on 20 December: the Committee 2050 backup is quoted as a
pair, with the import assumption beside each.

| | No-shortfall | At the GB standard (3 hours a year) |
|---|---|---|
| No imports | 162 GW | 141 GW |
| Cables always deliver their full rating in a shortage | 132 GW | 109 GW |

Grid Sim cannot say where between them the truth lies for 2050. It has the
neighbours as they were in 2024 (five zones, `scenarios/gb-2024-8zone.toml`)
and forty years of their wind and sun (`cf-eu-1985-2024`), but no 2050
fleets or demand for them.
