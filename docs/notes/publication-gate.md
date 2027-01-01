# Publication gate

> **In force from 19 December 2026 (approved by Richard).** It applies to every number re-pinned from that date. Results: `docs/notes/publication-gate-results.md`. Check 4 was run on 20 December 2026 against the Royal Society, NESO and the Climate Change Committee (`docs/notes/independent-check.md`): it is **unmet for the 162 GW backup figure** and partly met for store sizes, the shortfall energy and one Clean Power 2030 figure.

A Grid Sim number clears all five checks before it goes on gridsim.co.uk, into a report, or into the Pinned Findings Register. Record the result of each check beside the number's pinned test.

| # | Check | Passes when |
|---|---|---|
| 1 | **Tests** | `tools/test.sh --full` passes, including the reconciliation, must-fail, direction and physical checks. A scenario whose own test is `#[ignore]`d for a finding fails this check. |
| 2 | **Rough sum** | A hand calculation sits beside the number. If the two differ by more than 20%, the difference is explained in writing. |
| 3 | **Sensitivity table** | Every input with no published source is listed, with how far it moves the number across a plausible range. Any that moves it more than 10% blocks publication until it is sourced, or disclosed next to the number. |
| 4 | **Independent model** (headline numbers) | A second model, built from the publisher's own inputs and not Grid Sim's, gives a comparable answer. The present PyPSA check does not count: it reads Grid Sim's inputs. Done by running the publisher's own scenario in Grid Sim and comparing with what the publisher's model published, against pass marks fixed beforehand (`independent-check.md`). |
| 5 | **Blind hostile review** | One is run before each numbered release, as on 19 December 2026. |

Practical point: `scripts/check-stale-figures.py` catches old figures left on the site, but needs the private site repository. It cannot run in CI, so run it by hand before publishing.

## Worked examples

Checks 2 and 3 only, for the three high-urgency items. **None of the three clears the gate.** Ranges were measured on the committed scenarios with one input changed at a time.

### A. CCC 2050 backup: 161 GW, and 93 GW with "all four advantages"

**Check 2: passes.**

| GW | 161 case | 93 case |
|---|---|---|
| Highest demand in 40 years | 245.2 | 227.9 (overnight charging) |
| Less nuclear, BECCS and other firm plant | −17.8 | −17.8 |
| Less all storage at full power | −42.0 | −42.0 |
| Less the Committee's flexibility | – | −32.6 |
| Less interconnectors, all importing | – | −27.9 |
| **Rough sum, with no wind at all** | **185** | **108** |
| Model | 161 | 93 |
| Rough sum above model | 15% | 16% |

Some wind always blows, so the rough sum should come out higher. Passing here shows the arithmetic is sound. It says nothing about the charging profile, which is inside the first row. Check 3 catches that.

**Check 3: fails on charging shape and plant outages.**

| Input with no published source | Range tried | 161 GW becomes | Change | Over 10%? |
|---|---|---|---|---|
| Charging shape | Element Energy 2019; DfT 2017 at 7 kW | 124; 132 | −23%; −18% | **Yes** |
| Charging shape, limit case | Flat | 107 | −33% | **Yes** |
| Plant availability (now 100%) | 90%; 80% | 181; 205 | +12%; +28% | **Yes** |
| Storage may charge from spare plant | Allowed | 147 | −9% | No |
| Heavy goods vehicles (19% of charging) | Left out | 146 | −9% | No |
| Extra charging energy in the cold | None | 153 | −5% | No |
| Storage size | Half; double the energy | 169; 154 | +5%; −4% | No |
| Network losses (now 10.95%) | 7.2%, as in FES | 154 | −4% | No |
| Delivered heat | +10% | 167 | +4% | No |
| Hot-water share (now 17%) | 10%; 25% | 164; 158 | ±2% | No |
| Wind output | The CCC's; DESNZ 2025 | 159; 158 | −1%; −2% | No |

| Input with no published source | Range tried | 93 GW becomes | Change | Over 10%? |
|---|---|---|---|---|
| Charging shape | Element Energy 2019; flat | 72; 72 | −23% | **Yes** |
| Charging shape | DfT 2017 at 7 kW | 73 | −21% | **Yes** |
| Wind output | The CCC's | 91 | −2% | No |

The 93 GW case was not re-run for outages, losses or heat. It also leans on two inputs taken from the CCC: without the flexibility it is 125 GW, and without firm imports 121 GW.

**To publish:** replace the charging profile with a sourced one, put the availability range beside the number, and drop "a floor" and "nothing further to concede".

### B. Clean Power 2030: the planned wire "recovers only a third"

**Check 2: fails.** The model says 34% (3.8 of 11.0 TWh).

Rough sum: Scottish wind is 84.7 TWh a year and Scottish demand 29.6, so about 55 TWh has to leave, an average of 6.3 GW. The main border carries 5.1 GW today and 15.4 GW as planned, more than twice the average flow. Nearly all the wire-caused curtailment should go. Clearing the same inputs jointly, half-hour by half-hour, gives **91%** (9.8 of 10.8 TWh).

Written explanation: the flow rule clears one border at a time. With an unlimited wire it still leaves 58.5 TWh, where a single zone gives 51.3. Those two should match. The "third" comes from the rule, not the grid.

**Check 3: fails on the flow rule.** Other rows use joint clearing.

| Input with no published source | Range tried | Share recovered | Change |
|---|---|---|---|
| **Flow rule** | Joint clearing | 34% → 91% | **+57 points** |
| Planned wire in service | 80%; 60% of rating | 80%; 62% | −11; −29 points (**over 10%**) |
| Imports during surplus | Stopped; stopped plus 8 GW of exports | 90%; 87% | −1; −4 points |
| Offshore wind output | NESO's own | 84% | −7 points |
| Scottish wind | +20%; −20% | 86%; 96% | −5; +5 points |
| North–south split of Scottish onshore | 20% moved south | 94% | +3 points |
| Demand | 315 TWh, not 287 | 90% | −1 point |

The joint sums leave out storage. The levels of curtailment move far more than the share: today's wire ranges from 41 to 100 TWh across these rows, so no level should be quoted.

**To publish:** withdraw "only a third". "About nine-tenths" may replace it once joint clearing is in the engine and its outturn tests pass, with the wire-rating range beside it.

### C. 185.3 GW peak in 2010, labelled "managed overnight charging"

**Check 2: fails.** NESO's own highest-electrification 2050 peak is 143.6 GW, so 185.3 is 29% higher.

Written explanation: the model's 2010 peak builds up as 139.3 GW, then 152.0 with that winter's cold, 168.7 with losses and 217.8 with vehicles. The Committee's 32.55 GW of flexibility brings it to 185.3. Cold explains 13 GW of the gap to NESO. Most of the rest is the charging shape, which adds 49 GW where NESO has 13.5. The label is also wrong: overnight charging gives 211.8 GW. The repository's label is fixed; **the site's is not**.

**Check 3: fails on charging shape.**

| Input with no published source | Range tried | 185.3 GW becomes | Change | Over 10%? |
|---|---|---|---|---|
| Charging shape | Element Energy 2019; DfT 2017 at 7 kW | 152; 161 | −18%; −13% | **Yes** |
| Charging shape, limit case | Flat | 149 | −20% | **Yes** |
| Heavy goods vehicles | Left out | 169 | −9% | No |
| Extra charging energy in the cold | None | 173 | −6% | No |
| Network losses | 7.2% | 178 | −4% | No |
| Delivered heat | +10% | 191 | +3% | No |
| Hot-water share | 10%; 25% | 188; 182 | ±2% | No |

**To publish:** correct the label now. Re-run on a sourced charging profile before quoting the number again.

## Sources for the ranges

- Charging: [Element Energy for National Grid ESO, 2019](https://www.erm.com/contentassets/553cd40a6def42b196e32e4d70e149a1/ev-charging-behaviour-study.pdf), figure 4-10, read by eye (±5%); [DfT Electric Chargepoint Analysis 2017](https://www.gov.uk/government/statistics/electric-chargepoint-analysis-2017-domestics), table DC1.
- Wind: CCC CB7 workbook, sheet 7.5.3; [DESNZ Electricity Generation Costs 2025](https://assets.publishing.service.gov.uk/media/69ba657326909a14239612e3/electricity-generation-costs-report-2025.pdf), table 3.
- NESO peak and vehicles at peak: FES 2025, Electric Engagement 2050, tables ED1 and ES1.
- Availability, storage size, heat and wire-rating ranges are our own choices, not published ranges.
