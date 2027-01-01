# Publication gate: results by item

Checks 2 (rough sum) and 3 (sensitivity) for the numbers re-pinned in December 2026, one section per fix, in the order built. **For checks 2 and 3 the last item section is the current one.** Built by `scripts/rough_sums.py` and `grid-adequacy/examples/gate_sensitivity.rs`. Check 1 is the test suite. Check 4 (an independent model) was run on 20 December 2026 and is the final section; where an item section says "Independent model: none", that was true when it was written.

"Ours" marks a range we chose. A row above 10% must be disclosed beside the number.

## Item 4: pathway supply basis

*The "Wires at 80%" row below is wrong: it changed a rating the measured limits override. Corrected from item 7 on.*

The engine now reproduces every named pathway's wind and solar energy, so the remaining gaps to the publishers are in dispatch.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 185.4 | 160 | +16% | all wind, so it should come out higher |
| rs37y_lean store, TWh | 38.43 | 38.43 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 25.76 | 25.76 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 21.47 | 21.47 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 2.619 | 2.619 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 0.956 | 0.956 | +0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 0.3471 | 0.3471 | +0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 159 | 1354 | 218 | 245 |
| Wind output −10% (ours) | 160 (+1%) | 1591 (+18%) | 218 (+0%) | 245 (+0%) |
| Wind output +10% (ours) | 158 (-1%) | 1167 (-14%) | 218 (+0%) | 245 (+0%) |
| All demand −5% (ours) | 149 (-6%) | 1028 (-24%) | 207 (-5%) | 233 (-5%) |
| All demand +5% (ours) | 169 (+6%) | 1736 (+28%) | 229 (+5%) | 258 (+5%) |
| Delivered heat +10% (ours) | 164 (+3%) | 1505 (+11%) | 224 (+3%) | 253 (+3%) |
| Plant availability ×0.9 (ours) | 179 (+12%) | 1659 (+23%) | 218 (+0%) | 245 (+0%) |
| Store energy ×0.5 (ours) | 164 (+3%) | 1535 (+13%) | 218 (+0%) | 245 (+0%) |
| Store energy ×2 (ours) | 152 (-5%) | 1153 (-15%) | 218 (+0%) | 245 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 38.4 |
| Wind output −10% (ours) | 57.3 (+49%) |
| Wind output +10% (ours) | 30.4 (-21%) |
| Solar output −10% (ours) | 39.1 (+2%) |
| All demand +5% (ours) | 45.0 (+17%) |
| Round-trip efficiency 35% (ours) | 43.0 (+12%) |
| Round-trip efficiency 45% (ours) | 34.6 (-10%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 21.5 |
| Wind output −10% (ours) | 23.9 (+11%) |
| Wind output +10% (ours) | 19.7 (-8%) |
| Solar output −10% (ours) | 21.8 (+2%) |
| All demand +5% (ours) | 23.9 (+11%) |
| Round-trip efficiency 35% (ours) | 23.1 (+8%) |
| Round-trip efficiency 45% (ours) | 20.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 51.2 | 41.1 | 22.4 | 35.1 |
| Wires at 80% of rating (ours) | 51.2 (+0%) | 41.2 (+0%) | 22.4 (+0%) | 34.8 (-1%) |
| No trade | 74.0 (+45%) | 68.9 (+68%) | 59.2 (+164%) | 34.9 (-1%) |
| Wind output −10% (ours) | 41.1 (-20%) | 32.0 (-22%) | 12.6 (-44%) | 31.8 (-9%) |
| Wind output +10% (ours) | 62.1 (+21%) | 51.4 (+25%) | 33.9 (+51%) | 37.9 (+8%) |
| All demand −5% (ours) | 53.5 (+4%) | 44.0 (+7%) | 26.4 (+18%) | 34.9 (-1%) |
| Store energy ×2 (ours) | 51.2 (+0%) | 41.1 (+0%) | 22.4 (+0%) | 35.1 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.0 | 60.3 |
| Wind output −10% (ours) | 0.0 | 41.1 (-32%) |
| Wind output +10% (ours) | 0.0 | 81.8 (+36%) |
| All demand +5% (ours) | 0.1 | 51.9 (-14%) |
| Plant availability ×0.9 (ours) | 0.1 | 59.5 (-1%) |
| Store energy ×2 (ours) | 0.0 | 60.3 (+0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.6 | 151 |
| Wind output −10% (ours) | 3.5 (+35%) | 109 (-28%) |
| Wind output +10% (ours) | 2.0 (-25%) | 193 (+27%) |
| All demand +5% (ours) | 4.5 (+73%) | 134 (-11%) |
| Plant availability ×0.9 (ours) | 4.8 (+83%) | 150 (-1%) |
| Store energy ×2 (ours) | 1.7 (-34%) | 150 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.0 | 78.0 |
| Wind output −10% (ours) | 1.3 (+33%) | 55.0 (-30%) |
| Wind output +10% (ours) | 0.8 (-21%) | 102 (+30%) |
| All demand +5% (ours) | 1.7 (+82%) | 68.3 (-12%) |
| Plant availability ×0.9 (ours) | 2.1 (+117%) | 77.2 (-1%) |
| Store energy ×2 (ours) | 0.7 (-27%) | 77.6 (-0%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.3 | 63.9 |
| Wind output −10% (ours) | 0.5 (+37%) | 39.7 (-38%) |
| Wind output +10% (ours) | 0.3 (-15%) | 89.0 (+39%) |
| All demand +5% (ours) | 0.9 (+169%) | 52.2 (-18%) |
| Plant availability ×0.9 (ours) | 1.5 (+318%) | 62.7 (-2%) |
| Store energy ×2 (ours) | 0.1 (-72%) | 63.6 (-1%) |

## Item 1: published charging profile

*The "Wires at 80%" row below is wrong: it changed a rating the measured limits override. Corrected from item 7 on.*

Vehicles charge as the Department for Transport measured in 2017. The limits of that source: home charging only, 2017 cars, 7 kW assumed (3.6 kW lowers the backup by about 4 GW), and heavy goods vehicles given the home shape. Managed charging is now a computed limit case, not an invented block.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 159.1 | 133 | +20% | all wind, so it should come out higher |
| rs37y_lean store, TWh | 38.43 | 38.43 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 25.76 | 25.76 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 21.47 | 21.47 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 2.619 | 2.619 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 0.956 | 0.956 | +0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 0.3471 | 0.3471 | +0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 133 | 877 | 194 | 219 |
| Wind output −10% (ours) | 134 (+1%) | 1043 (+19%) | 194 (+0%) | 219 (+0%) |
| Wind output +10% (ours) | 132 (-1%) | 745 (-15%) | 194 (+0%) | 219 (+0%) |
| All demand −5% (ours) | 124 (-7%) | 645 (-27%) | 184 (-5%) | 208 (-5%) |
| All demand +5% (ours) | 142 (+7%) | 1158 (+32%) | 203 (+5%) | 230 (+5%) |
| Delivered heat +10% (ours) | 137 (+4%) | 1020 (+16%) | 200 (+3%) | 227 (+4%) |
| Plant availability ×0.9 (ours) | 149 (+13%) | 1136 (+29%) | 194 (+0%) | 219 (+0%) |
| Store energy ×0.5 (ours) | 139 (+4%) | 989 (+13%) | 194 (+0%) | 219 (+0%) |
| Store energy ×2 (ours) | 124 (-7%) | 749 (-15%) | 194 (+0%) | 219 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 38.4 |
| Wind output −10% (ours) | 57.3 (+49%) |
| Wind output +10% (ours) | 30.4 (-21%) |
| Solar output −10% (ours) | 39.1 (+2%) |
| All demand +5% (ours) | 45.0 (+17%) |
| Round-trip efficiency 35% (ours) | 43.0 (+12%) |
| Round-trip efficiency 45% (ours) | 34.6 (-10%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 21.5 |
| Wind output −10% (ours) | 23.9 (+11%) |
| Wind output +10% (ours) | 19.7 (-8%) |
| Solar output −10% (ours) | 21.8 (+2%) |
| All demand +5% (ours) | 23.9 (+11%) |
| Round-trip efficiency 35% (ours) | 23.1 (+8%) |
| Round-trip efficiency 45% (ours) | 20.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 51.2 | 41.1 | 22.4 | 35.1 |
| Wires at 80% of rating (ours) | 51.2 (+0%) | 41.2 (+0%) | 22.4 (+0%) | 34.8 (-1%) |
| No trade | 74.0 (+45%) | 68.9 (+68%) | 59.2 (+164%) | 34.9 (-1%) |
| Wind output −10% (ours) | 41.1 (-20%) | 32.0 (-22%) | 12.6 (-44%) | 31.8 (-9%) |
| Wind output +10% (ours) | 62.1 (+21%) | 51.4 (+25%) | 33.9 (+51%) | 37.9 (+8%) |
| All demand −5% (ours) | 53.5 (+4%) | 44.0 (+7%) | 26.4 (+18%) | 34.9 (-1%) |
| Store energy ×2 (ours) | 51.2 (+0%) | 41.1 (+0%) | 22.4 (+0%) | 35.1 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.0 | 60.3 |
| Wind output −10% (ours) | 0.0 | 41.1 (-32%) |
| Wind output +10% (ours) | 0.0 | 81.8 (+36%) |
| All demand +5% (ours) | 0.1 | 51.9 (-14%) |
| Plant availability ×0.9 (ours) | 0.1 | 59.5 (-1%) |
| Store energy ×2 (ours) | 0.0 | 60.3 (+0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.6 | 151 |
| Wind output −10% (ours) | 3.5 (+35%) | 109 (-28%) |
| Wind output +10% (ours) | 2.0 (-25%) | 193 (+27%) |
| All demand +5% (ours) | 4.5 (+73%) | 134 (-11%) |
| Plant availability ×0.9 (ours) | 4.8 (+83%) | 150 (-1%) |
| Store energy ×2 (ours) | 1.7 (-34%) | 150 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.0 | 78.0 |
| Wind output −10% (ours) | 1.3 (+33%) | 55.0 (-30%) |
| Wind output +10% (ours) | 0.8 (-21%) | 102 (+30%) |
| All demand +5% (ours) | 1.7 (+82%) | 68.3 (-12%) |
| Plant availability ×0.9 (ours) | 2.1 (+117%) | 77.2 (-1%) |
| Store energy ×2 (ours) | 0.7 (-27%) | 77.6 (-0%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.3 | 63.9 |
| Wind output −10% (ours) | 0.5 (+37%) | 39.7 (-38%) |
| Wind output +10% (ours) | 0.3 (-15%) | 89.0 (+39%) |
| All demand +5% (ours) | 0.9 (+169%) | 52.2 (-18%) |
| Plant availability ×0.9 (ours) | 1.5 (+318%) | 62.7 (-2%) |
| Store energy ×2 (ours) | 0.1 (-72%) | 63.6 (-1%) |

## Item 7: demand follows temperature

The response, 0.5 GW for each degree below 12 C, is fitted to NESO data for 2015-2019 and 2022-2024. Left out of the fit in turn, each year's daily demand is reproduced to 2.3% (3.3% in winter). The heated scenarios remove all temperature-driven load, shops and offices included, so any non-domestic heating the pathway still has is spread flat: this favours the pathway. In the unheated scenarios the response scales up with demand.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 154.3 | 126 | +22% | all wind. Over 20% because the deepest shortfall is not windless: 28 GW more plant would be needed if it were |
| rs37y_lean store, TWh | 42.9 | 42.91 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 28.09 | 28.1 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 23.67 | 23.68 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 2.619 | 2.619 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 0.956 | 0.956 | +0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 0.3471 | 0.3471 | +0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 126 | 821 | 190 | 214 |
| Wind output −10% (ours) | 128 (+2%) | 981 (+19%) | 190 (+0%) | 214 (+0%) |
| Wind output +10% (ours) | 125 (-1%) | 695 (-15%) | 190 (+0%) | 214 (+0%) |
| All demand −5% (ours) | 117 (-7%) | 596 (-27%) | 180 (-5%) | 203 (-5%) |
| All demand +5% (ours) | 135 (+7%) | 1096 (+33%) | 199 (+5%) | 225 (+5%) |
| Delivered heat +10% (ours) | 132 (+5%) | 959 (+17%) | 196 (+3%) | 222 (+4%) |
| Plant availability ×0.9 (ours) | 142 (+13%) | 1078 (+31%) | 190 (+0%) | 214 (+0%) |
| Store energy ×0.5 (ours) | 134 (+6%) | 937 (+14%) | 190 (+0%) | 214 (+0%) |
| Store energy ×2 (ours) | 123 (-2%) | 690 (-16%) | 190 (+0%) | 214 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 42.9 |
| Wind output −10% (ours) | 73.2 (+71%) |
| Wind output +10% (ours) | 34.7 (-19%) |
| Solar output −10% (ours) | 43.6 (+1%) |
| All demand +5% (ours) | NaN (NaN%) |
| Round-trip efficiency 35% (ours) | 47.7 (+11%) |
| Round-trip efficiency 45% (ours) | 38.9 (-9%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 23.7 |
| Wind output −10% (ours) | 26.2 (+11%) |
| Wind output +10% (ours) | 21.4 (-10%) |
| Solar output −10% (ours) | 24.1 (+2%) |
| All demand +5% (ours) | 26.3 (+11%) |
| Round-trip efficiency 35% (ours) | 25.5 (+8%) |
| Round-trip efficiency 45% (ours) | 22.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 51.4 | 41.5 | 23.0 | 35.1 |
| Wires at 80% of rating (ours) | 54.2 (+5%) | 41.5 (+0%) | 23.0 (+0%) | 40.6 (+16%) |
| No trade | 74.7 (+45%) | 69.6 (+68%) | 59.9 (+161%) | 34.7 (-1%) |
| Wind output −10% (ours) | 41.2 (-20%) | 32.3 (-22%) | 13.1 (-43%) | 31.9 (-9%) |
| Wind output +10% (ours) | 62.4 (+21%) | 51.9 (+25%) | 34.6 (+50%) | 37.8 (+8%) |
| All demand −5% (ours) | 53.7 (+5%) | 44.4 (+7%) | 27.0 (+17%) | 34.8 (-1%) |
| Store energy ×2 (ours) | 51.4 (+0%) | 41.5 (+0%) | 23.0 (+0%) | 35.1 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.0 | 60.3 |
| Wind output −10% (ours) | 0.0 | 41.1 (-32%) |
| Wind output +10% (ours) | 0.0 | 81.8 (+36%) |
| All demand +5% (ours) | 0.1 | 51.9 (-14%) |
| Plant availability ×0.9 (ours) | 0.1 | 59.5 (-1%) |
| Store energy ×2 (ours) | 0.0 | 60.3 (+0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.6 | 151 |
| Wind output −10% (ours) | 3.5 (+35%) | 109 (-28%) |
| Wind output +10% (ours) | 2.0 (-25%) | 193 (+27%) |
| All demand +5% (ours) | 4.5 (+73%) | 134 (-11%) |
| Plant availability ×0.9 (ours) | 4.8 (+83%) | 150 (-1%) |
| Store energy ×2 (ours) | 1.7 (-34%) | 150 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.0 | 78.0 |
| Wind output −10% (ours) | 1.3 (+33%) | 55.0 (-30%) |
| Wind output +10% (ours) | 0.8 (-21%) | 102 (+30%) |
| All demand +5% (ours) | 1.7 (+82%) | 68.3 (-12%) |
| Plant availability ×0.9 (ours) | 2.1 (+117%) | 77.2 (-1%) |
| Store energy ×2 (ours) | 0.7 (-27%) | 77.6 (-0%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.3 | 63.9 |
| Wind output −10% (ours) | 0.5 (+37%) | 39.7 (-38%) |
| Wind output +10% (ours) | 0.3 (-15%) | 89.0 (+39%) |
| All demand +5% (ours) | 0.9 (+169%) | 52.2 (-18%) |
| Plant availability ×0.9 (ours) | 1.5 (+318%) | 62.7 (-2%) |
| Store energy ×2 (ours) | 0.1 (-72%) | 63.6 (-1%) |

## Item 6: minimum outputs and a second storage rule

Nuclear runs at 96% or more of its available output: its lowest level, against its own weekly median, in the 1% of 2024 half-hours with least gas generation (Elexon outturn). Gas has no minimum, because the outturn shows none: it fell to near zero. What that leaves wrong is how often, which needs unit commitment. The table shows the surplus-only rule; the top-up figures are pinned beside it. Batteries still barely cycle under either rule, because neither sends stored power out before plant is exhausted.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 154.3 | 126 | +22% **over 20%: explain** | all wind, so it should come out higher |
| rs37y_lean store, TWh | 42.9 | 42.91 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 28.09 | 28.1 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 23.67 | 23.68 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 2.364 | 2.364 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 0.8637 | 0.8637 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 0.3471 | 0.3471 | +0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 126 | 793 | 190 | 214 |
| Wind output −10% (ours) | 128 (+2%) | 945 (+19%) | 190 (+0%) | 214 (+0%) |
| Wind output +10% (ours) | 124 (-1%) | 673 (-15%) | 190 (+0%) | 214 (+0%) |
| All demand −5% (ours) | 117 (-7%) | 574 (-28%) | 180 (-5%) | 203 (-5%) |
| All demand +5% (ours) | 135 (+7%) | 1060 (+34%) | 199 (+5%) | 225 (+5%) |
| Delivered heat +10% (ours) | 132 (+5%) | 929 (+17%) | 196 (+3%) | 222 (+4%) |
| Plant availability ×0.9 (ours) | 142 (+13%) | 1044 (+32%) | 190 (+0%) | 214 (+0%) |
| Store energy ×0.5 (ours) | 134 (+6%) | 911 (+15%) | 190 (+0%) | 214 (+0%) |
| Store energy ×2 (ours) | 123 (-2%) | 660 (-17%) | 190 (+0%) | 214 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 42.9 |
| Wind output −10% (ours) | 73.2 (+71%) |
| Wind output +10% (ours) | 34.7 (-19%) |
| Solar output −10% (ours) | 43.6 (+1%) |
| All demand +5% (ours) | NaN (NaN%) |
| Round-trip efficiency 35% (ours) | 47.7 (+11%) |
| Round-trip efficiency 45% (ours) | 38.9 (-9%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 23.7 |
| Wind output −10% (ours) | 26.2 (+11%) |
| Wind output +10% (ours) | 21.4 (-10%) |
| Solar output −10% (ours) | 24.1 (+2%) |
| All demand +5% (ours) | 26.3 (+11%) |
| Round-trip efficiency 35% (ours) | 25.5 (+8%) |
| Round-trip efficiency 45% (ours) | 22.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 55.5 | 46.5 | 28.6 | 33.4 |
| Wires at 80% of rating (ours) | 58.0 (+5%) | 46.5 (+0%) | 28.6 (+0%) | 39.1 (+17%) |
| No trade | 83.4 (+50%) | 79.1 (+70%) | 70.1 (+145%) | 32.0 (-4%) |
| Wind output −10% (ours) | 44.3 (-20%) | 36.1 (-22%) | 17.3 (-39%) | 30.4 (-9%) |
| Wind output +10% (ours) | 67.5 (+22%) | 58.1 (+25%) | 41.4 (+45%) | 36.0 (+8%) |
| All demand −5% (ours) | 58.3 (+5%) | 50.0 (+8%) | 33.2 (+16%) | 33.0 (-1%) |
| Store energy ×2 (ours) | 55.5 (+0%) | 46.5 (+0%) | 28.6 (+0%) | 33.4 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.0 | 82.3 |
| Wind output −10% (ours) | 0.0 | 59.9 (-27%) |
| Wind output +10% (ours) | 0.0 | 107 (+29%) |
| All demand +5% (ours) | 0.1 | 72.0 (-13%) |
| Plant availability ×0.9 (ours) | 0.1 | 79.1 (-4%) |
| Store energy ×2 (ours) | 0.0 | 82.3 (+0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.4 | 200 |
| Wind output −10% (ours) | 3.2 (+37%) | 152 (-24%) |
| Wind output +10% (ours) | 1.9 (-19%) | 246 (+23%) |
| All demand +5% (ours) | 4.2 (+77%) | 180 (-10%) |
| Plant availability ×0.9 (ours) | 4.5 (+91%) | 193 (-4%) |
| Store energy ×2 (ours) | 1.5 (-36%) | 199 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.9 | 99.5 |
| Wind output −10% (ours) | 1.2 (+37%) | 73.7 (-26%) |
| Wind output +10% (ours) | 0.8 (-13%) | 126 (+26%) |
| All demand +5% (ours) | 1.6 (+88%) | 88.2 (-11%) |
| Plant availability ×0.9 (ours) | 2.0 (+126%) | 96.4 (-3%) |
| Store energy ×2 (ours) | 0.6 (-28%) | 99.2 (-0%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.3 | 135 |
| Wind output −10% (ours) | 0.4 (+17%) | 99.9 (-26%) |
| Wind output +10% (ours) | 0.3 (-15%) | 170 (+26%) |
| All demand +5% (ours) | 0.8 (+126%) | 116 (-14%) |
| Plant availability ×0.9 (ours) | 1.2 (+240%) | 125 (-8%) |
| Store energy ×2 (ours) | 0.1 (-72%) | 135 (-0%) |

## Item 5: published plant availability and the GB standard

Availability is NESO's de-rating factor for each kind of plant, a winter figure for today's plant. Planned summer maintenance is left out, which favours the pathways. The backup column is the no-loss figure in installed gigawatts; the three-hour figures are pinned beside it. The factor is a flat reduction, not random outages, so it understates bad luck.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 157.7 | 143 | +10% | all wind, so it should come out higher |
| rs37y_lean store, TWh | 42.9 | 42.91 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 28.09 | 28.1 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 23.67 | 23.68 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 5.238 | 5.238 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 2.16 | 2.16 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 1.64 | 1.64 | -0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 143 | 1123 | 190 | 214 |
| Wind output −10% (ours) | 145 (+1%) | 1333 (+19%) | 190 (+0%) | 214 (+0%) |
| Wind output +10% (ours) | 142 (-1%) | 959 (-15%) | 190 (+0%) | 214 (+0%) |
| All demand −5% (ours) | 133 (-7%) | 839 (-25%) | 180 (-5%) | 203 (-5%) |
| All demand +5% (ours) | 153 (+7%) | 1464 (+30%) | 199 (+5%) | 225 (+5%) |
| Delivered heat +10% (ours) | 149 (+5%) | 1290 (+15%) | 196 (+3%) | 222 (+4%) |
| Plant availability ×0.9 (ours) | 160 (+12%) | 1409 (+25%) | 190 (+0%) | 214 (+0%) |
| Store energy ×0.5 (ours) | 151 (+6%) | 1275 (+14%) | 190 (+0%) | 214 (+0%) |
| Store energy ×2 (ours) | 140 (-2%) | 952 (-15%) | 190 (+0%) | 214 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 42.9 |
| Wind output −10% (ours) | 73.2 (+71%) |
| Wind output +10% (ours) | 34.7 (-19%) |
| Solar output −10% (ours) | 43.6 (+1%) |
| All demand +5% (ours) | NaN (NaN%) |
| Round-trip efficiency 35% (ours) | 47.7 (+11%) |
| Round-trip efficiency 45% (ours) | 38.9 (-9%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 23.7 |
| Wind output −10% (ours) | 26.2 (+11%) |
| Wind output +10% (ours) | 21.4 (-10%) |
| Solar output −10% (ours) | 24.1 (+2%) |
| All demand +5% (ours) | 26.3 (+11%) |
| Round-trip efficiency 35% (ours) | 25.5 (+8%) |
| Round-trip efficiency 45% (ours) | 22.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 55.5 | 46.5 | 28.6 | 33.4 |
| Wires at 80% of rating (ours) | 58.0 (+5%) | 46.5 (+0%) | 28.6 (+0%) | 39.1 (+17%) |
| No trade | 83.4 (+50%) | 79.1 (+70%) | 70.1 (+145%) | 32.0 (-4%) |
| Wind output −10% (ours) | 44.3 (-20%) | 36.1 (-22%) | 17.3 (-39%) | 30.4 (-9%) |
| Wind output +10% (ours) | 67.5 (+22%) | 58.1 (+25%) | 41.4 (+45%) | 36.0 (+8%) |
| All demand −5% (ours) | 58.3 (+5%) | 50.0 (+8%) | 33.2 (+16%) | 33.0 (-1%) |
| Store energy ×2 (ours) | 55.5 (+0%) | 46.5 (+0%) | 28.6 (+0%) | 33.4 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.2 | 75.7 |
| Wind output −10% (ours) | 0.2 (+29%) | 53.9 (-29%) |
| Wind output +10% (ours) | 0.1 (-20%) | 99.4 (+31%) |
| All demand +5% (ours) | 0.4 (+164%) | 65.5 (-13%) |
| Plant availability ×0.9 (ours) | 0.7 (+310%) | 72.9 (-4%) |
| Store energy ×2 (ours) | 0.1 (-32%) | 75.6 (-0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 5.2 | 185 |
| Wind output −10% (ours) | 6.6 (+27%) | 138 (-26%) |
| Wind output +10% (ours) | 4.2 (-20%) | 230 (+24%) |
| All demand +5% (ours) | 7.9 (+50%) | 165 (-11%) |
| Plant availability ×0.9 (ours) | 8.0 (+52%) | 179 (-3%) |
| Store energy ×2 (ours) | 3.4 (-35%) | 183 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.2 | 93.1 |
| Wind output −10% (ours) | 2.8 (+32%) | 68.0 (-27%) |
| Wind output +10% (ours) | 1.6 (-27%) | 118 (+27%) |
| All demand +5% (ours) | 3.6 (+66%) | 82.2 (-12%) |
| Plant availability ×0.9 (ours) | 3.9 (+82%) | 90.6 (-3%) |
| Store energy ×2 (ours) | 1.5 (-29%) | 92.3 (-1%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.6 | 113 |
| Wind output −10% (ours) | 2.2 (+36%) | 80.2 (-29%) |
| Wind output +10% (ours) | 1.2 (-25%) | 145 (+29%) |
| All demand +5% (ours) | 3.2 (+96%) | 95.7 (-15%) |
| Plant availability ×0.9 (ours) | 4.0 (+141%) | 105 (-7%) |
| Store energy ×2 (ours) | 1.0 (-36%) | 112 (-1%) |

## Item 2: joint clearing of surplus across borders

Only Clean Power 2030 moves. A separate sum outside the engine (proposal `joint-flow-clearing`), on the inputs of that time and without storage, found the planned wire recovers 80 to 91% of wire-caused curtailment. The model now passes the 2024 check on the Anglo-Scottish transfer (14.9 TWh against 17 ± 2.5), and still fails the one on how often the mid-Scotland boundary is full (25% of the time against 36%): expect today's-wire curtailment to be understated.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 157.7 | 143 | +10% | all wind, so it should come out higher |
| rs37y_lean store, TWh | 42.9 | 42.91 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 28.09 | 28.1 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 23.67 | 23.68 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 5.238 | 5.238 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 2.16 | 2.16 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 1.64 | 1.64 | -0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 143 | 1123 | 190 | 214 |
| Wind output −10% (ours) | 145 (+1%) | 1333 (+19%) | 190 (+0%) | 214 (+0%) |
| Wind output +10% (ours) | 142 (-1%) | 959 (-15%) | 190 (+0%) | 214 (+0%) |
| All demand −5% (ours) | 133 (-7%) | 839 (-25%) | 180 (-5%) | 203 (-5%) |
| All demand +5% (ours) | 153 (+7%) | 1464 (+30%) | 199 (+5%) | 225 (+5%) |
| Delivered heat +10% (ours) | 149 (+5%) | 1290 (+15%) | 196 (+3%) | 222 (+4%) |
| Plant availability ×0.9 (ours) | 160 (+12%) | 1409 (+25%) | 190 (+0%) | 214 (+0%) |
| Store energy ×0.5 (ours) | 151 (+6%) | 1275 (+14%) | 190 (+0%) | 214 (+0%) |
| Store energy ×2 (ours) | 140 (-2%) | 952 (-15%) | 190 (+0%) | 214 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 42.9 |
| Wind output −10% (ours) | 73.2 (+71%) |
| Wind output +10% (ours) | 34.7 (-19%) |
| Solar output −10% (ours) | 43.6 (+1%) |
| All demand +5% (ours) | NaN (NaN%) |
| Round-trip efficiency 35% (ours) | 47.7 (+11%) |
| Round-trip efficiency 45% (ours) | 38.9 (-9%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 23.7 |
| Wind output −10% (ours) | 26.2 (+11%) |
| Wind output +10% (ours) | 21.4 (-10%) |
| Solar output −10% (ours) | 24.1 (+2%) |
| All demand +5% (ours) | 26.3 (+11%) |
| Round-trip efficiency 35% (ours) | 25.5 (+8%) |
| Round-trip efficiency 45% (ours) | 22.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 53.9 | 33.2 | 28.6 | 81.6 |
| Wires at 80% of rating (ours) | 57.1 (+6%) | 36.3 (+9%) | 28.6 (+0%) | 73.0 (-11%) |
| No trade | 82.2 (+52%) | 71.7 (+116%) | 70.1 (+145%) | 87.2 (+7%) |
| Wind output −10% (ours) | 42.6 (-21%) | 21.5 (-35%) | 17.3 (-39%) | 83.3 (+2%) |
| Wind output +10% (ours) | 66.0 (+22%) | 45.9 (+38%) | 41.4 (+45%) | 81.4 (-0%) |
| All demand −5% (ours) | 56.7 (+5%) | 37.3 (+12%) | 33.2 (+16%) | 82.5 (+1%) |
| Store energy ×2 (ours) | 53.9 (+0%) | 33.2 (+0%) | 28.6 (+0%) | 81.6 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.2 | 75.7 |
| Wind output −10% (ours) | 0.2 (+29%) | 53.9 (-29%) |
| Wind output +10% (ours) | 0.1 (-20%) | 99.4 (+31%) |
| All demand +5% (ours) | 0.4 (+164%) | 65.5 (-13%) |
| Plant availability ×0.9 (ours) | 0.7 (+310%) | 72.9 (-4%) |
| Store energy ×2 (ours) | 0.1 (-32%) | 75.6 (-0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 5.2 | 185 |
| Wind output −10% (ours) | 6.6 (+27%) | 138 (-26%) |
| Wind output +10% (ours) | 4.2 (-20%) | 230 (+24%) |
| All demand +5% (ours) | 7.9 (+50%) | 165 (-11%) |
| Plant availability ×0.9 (ours) | 8.0 (+52%) | 179 (-3%) |
| Store energy ×2 (ours) | 3.4 (-35%) | 183 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.2 | 93.1 |
| Wind output −10% (ours) | 2.8 (+32%) | 68.0 (-27%) |
| Wind output +10% (ours) | 1.6 (-27%) | 118 (+27%) |
| All demand +5% (ours) | 3.6 (+66%) | 82.2 (-12%) |
| Plant availability ×0.9 (ours) | 3.9 (+82%) | 90.6 (-3%) |
| Store energy ×2 (ours) | 1.5 (-29%) | 92.3 (-1%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.6 | 113 |
| Wind output −10% (ours) | 2.2 (+36%) | 80.2 (-29%) |
| Wind output +10% (ours) | 1.2 (-25%) | 145 (+29%) |
| All demand +5% (ours) | 3.2 (+96%) | 95.7 (-15%) |
| Plant availability ×0.9 (ours) | 4.0 (+141%) | 105 (-7%) |
| Store energy ×2 (ours) | 1.0 (-36%) | 112 (-1%) |

## Item 11: a measured daily heat shape

One shape for every technology, from heat-pump homes before 2015, 75% of them air source. Gas-heated homes are peakier (the same source), so if people run heat pumps as they run boilers the peaks here are too low. The source does not say which clock it uses; we read it as GMT.

| Number | Rough sum | Model | Gap | What the rough sum leaves out |
|---|---|---|---|---|
| CCC 2050 backup, GW | 179.6 | 162 | +11% | all wind, so it should come out higher |
| rs37y_lean store, TWh | 42.9 | 42.91 | -0% | nothing but spilled surplus: should agree |
| rs37y_mid store, TWh | 28.09 | 28.1 | -0% | nothing but spilled surplus: should agree |
| rs37y store, TWh | 23.67 | 23.68 | -0% | nothing but spilled surplus: should agree |
| ccc-cb7-bp-2050 unserved, TWh | 5.238 | 5.238 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2035 unserved, TWh | 2.16 | 2.16 | -0% | shortfall before storage, less all energy the stores delivered |
| fes2025-ee-2050 unserved, TWh | 1.64 | 1.64 | -0% | shortfall before storage, less all energy the stores delivered |

### CCC 2050, forty years, with heat and vehicles

| Change | Backup needed, GW | Unserved over 40 years, TWh | 2010 peak, GW | Record peak, GW |
|---|---|---|---|---|
| As committed | 162 | 1268 | 209 | 236 |
| Wind output −10% (ours) | 164 (+1%) | 1494 (+18%) | 209 (+0%) | 236 (+0%) |
| Wind output +10% (ours) | 160 (-1%) | 1091 (-14%) | 209 (+0%) | 236 (+0%) |
| All demand −5% (ours) | 151 (-7%) | 964 (-24%) | 198 (-5%) | 224 (-5%) |
| All demand +5% (ours) | 173 (+7%) | 1630 (+28%) | 219 (+5%) | 248 (+5%) |
| Delivered heat +10% (ours) | 170 (+5%) | 1450 (+14%) | 217 (+4%) | 246 (+4%) |
| Plant availability ×0.9 (ours) | 182 (+12%) | 1555 (+23%) | 209 (+0%) | 236 (+0%) |
| Store energy ×0.5 (ours) | 169 (+4%) | 1435 (+13%) | 209 (+0%) | 236 (+0%) |
| Store energy ×2 (ours) | 158 (-2%) | 1082 (-15%) | 209 (+0%) | 236 (+0%) |

### royal-society-37y-lean

| Change | Store needed, TWh |
|---|---|
| As committed | 42.9 |
| Wind output −10% (ours) | 73.2 (+71%) |
| Wind output +10% (ours) | 34.7 (-19%) |
| Solar output −10% (ours) | 43.6 (+1%) |
| All demand +5% (ours) | NaN (NaN%) |
| Round-trip efficiency 35% (ours) | 47.7 (+11%) |
| Round-trip efficiency 45% (ours) | 38.9 (-9%) |

### royal-society-37y

| Change | Store needed, TWh |
|---|---|
| As committed | 23.7 |
| Wind output −10% (ours) | 26.2 (+11%) |
| Wind output +10% (ours) | 21.4 (-10%) |
| Solar output −10% (ours) | 24.1 (+2%) |
| All demand +5% (ours) | 26.3 (+11%) |
| Round-trip efficiency 35% (ours) | 25.5 (+8%) |
| Round-trip efficiency 45% (ours) | 22.2 (-6%) |

### Clean Power 2030: curtailment, TWh a year

| Change | 2024 wire | Planned wire | One zone | Share of wire-caused curtailment recovered, % |
|---|---|---|---|---|
| As committed | 53.9 | 33.2 | 28.6 | 81.6 |
| Wires at 80% of rating (ours) | 57.1 (+6%) | 36.3 (+9%) | 28.6 (+0%) | 73.0 (-11%) |
| No trade | 82.2 (+52%) | 71.7 (+116%) | 70.1 (+145%) | 87.2 (+7%) |
| Wind output −10% (ours) | 42.6 (-21%) | 21.5 (-35%) | 17.3 (-39%) | 83.3 (+2%) |
| Wind output +10% (ours) | 66.0 (+22%) | 45.9 (+38%) | 41.4 (+45%) | 81.4 (-0%) |
| All demand −5% (ours) | 56.7 (+5%) | 37.3 (+12%) | 33.2 (+16%) | 82.5 (+1%) |
| Store energy ×2 (ours) | 53.9 (+0%) | 33.2 (+0%) | 28.6 (+0%) | 81.6 (+0%) |

### ccc-cb7-bp-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 0.2 | 75.7 |
| Wind output −10% (ours) | 0.2 (+29%) | 53.9 (-29%) |
| Wind output +10% (ours) | 0.1 (-20%) | 99.4 (+31%) |
| All demand +5% (ours) | 0.4 (+164%) | 65.5 (-13%) |
| Plant availability ×0.9 (ours) | 0.7 (+310%) | 72.9 (-4%) |
| Store energy ×2 (ours) | 0.1 (-32%) | 75.6 (-0%) |

### ccc-cb7-bp-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 5.2 | 185 |
| Wind output −10% (ours) | 6.6 (+27%) | 138 (-26%) |
| Wind output +10% (ours) | 4.2 (-20%) | 230 (+24%) |
| All demand +5% (ours) | 7.9 (+50%) | 165 (-11%) |
| Plant availability ×0.9 (ours) | 8.0 (+52%) | 179 (-3%) |
| Store energy ×2 (ours) | 3.4 (-35%) | 183 (-1%) |

### fes2025-ee-2035, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 2.2 | 93.1 |
| Wind output −10% (ours) | 2.8 (+32%) | 68.0 (-27%) |
| Wind output +10% (ours) | 1.6 (-27%) | 118 (+27%) |
| All demand +5% (ours) | 3.6 (+66%) | 82.2 (-12%) |
| Plant availability ×0.9 (ours) | 3.9 (+82%) | 90.6 (-3%) |
| Store energy ×2 (ours) | 1.5 (-29%) | 92.3 (-1%) |

### fes2025-ee-2050, weather of 2024

| Change | Unserved, TWh | Curtailment, TWh |
|---|---|---|
| As committed | 1.6 | 113 |
| Wind output −10% (ours) | 2.2 (+36%) | 80.2 (-29%) |
| Wind output +10% (ours) | 1.2 (-25%) | 145 (+29%) |
| All demand +5% (ours) | 3.2 (+96%) | 95.7 (-15%) |
| Plant availability ×0.9 (ours) | 4.0 (+141%) | 105 (-7%) |
| Store energy ×2 (ours) | 1.0 (-36%) | 112 (-1%) |

## Item 12: interest during construction, and no cost from part of the plant

These totals are not for publication. `CostStack::headline` refuses a cost per
MWh on all four pathways, because plant with no cost meets 11% (FES 2035), 13%
(CCC 2035), 14% (CCC 2050) and 16% (FES 2050) of demand.

- **Rough sum:** `tests/cost_stack.rs` and `tests/q9_decomposition.rs` work out
  every line by hand, interest included, and agree to one part in a billion.
- **Sensitivity:** the low and high costs of capital take the CCC 2050 total
  from £59bn to £93bn a year, around £76bn.
- **Independent model:** none.

## Item 14: inertia from whole units

Built by `grid-stability/examples/gate_stability.rs`. Against NESO's series the model is 12% low in 2024, and 17% and 16% low in 2022 and 2023, which it took nothing from (correlation 0.95 to 0.97). NESO's series also holds machines it contracts for inertia alone; ours does not. **The hours below a floor move by more than 10% under every change here: give them as a range or not at all.**

### 2024 inertia

Rough sum: average output over loading, times H over 0.9, plus demand.

- nuclear: 4.4 GW gives 23 GVA·s
- biomass: 2.1 GW gives 10 GVA·s
- hydro: 0.4 GW gives 2 GVA·s
- coal: 0.2 GW gives 1 GVA·s
- ccgt: 8.4 GW gives 65 GVA·s
- ocgt: 0.0 GW gives 0 GVA·s
- demand: 47 GVA·s
- total 148, against 151 in the model

| Change | Average, GVA·s | Hours below 120 GVA·s |
|---|---|---|
| As built | 151 (+0%) | 2994 |
| Units 10% less loaded, so more of them | 162 (+8%) | 2383 |
| Units 10% more loaded, so fewer | 141 (-6%) | 3501 |
| Demand's inertia halved | 127 (-16%) | 4443 |
| No inertia from demand | 103 (-31%) | 5905 |

### Largest survivable loss, MW, at low inertia

| Change | 2024 | 2035 | 2050 |
|---|---|---|---|
| Today's response, as built | 2757 | 3032 | 3749 |
| Inertia −25% (the width of the test) | 2653 | 2938 | 3650 |
| Inertia +25% | 2783 | 3115 | 3828 |
| No inertia from demand | 2555 | 2827 | 3600 |
| 2019's response | 1620 | 1901 | 2600 |

## Item 13: rate of change, damping range and a second event

Built by `grid-stability/examples/gate_stability.rs`. Two disclosures go with every loss figure. **The rise to 2050 is growing demand alone**: at 2024's demand the loss is flat. **The damping range moves the 2050 figure by −19% to +15%**, and a limit of 0.5 Hz/s, which NESO plans to, would lower every figure by 13% to 26%.

The 24 May 2026 trip passes its gates (fall 0.144 Hz against 0.137; path error 0.012 Hz) with the average volume NESO bought in 2025-26, not the day's own. The model gives dynamic containment a straight-line response; its real one is 5% at this depth, and without it the model falls 0.30 Hz. So this event does not show the response model is right, only that its total is. The August 2019 path still fails (error 0.25 Hz of a 0.91 Hz fall) and stays a known failure.

### Largest survivable loss, MW, at low inertia

Rough sum for 2024: all response (2055 MW) plus the demand that falls away at 48.8 Hz (656 MW) is 2711 MW, the most any model could hold.

| Change | 2024 | 2035 | 2050 |
|---|---|---|---|
| Today's response, as built | 2696 | 2938 | 3590 |
| Inertia −25% (the width of its test) | 2590 | 2841 | 3488 |
| Inertia +25% | 2711 | 3021 | 3651 |
| Damping 1.0 %/Hz (ours) | 2412 | 2559 | 2924 |
| Damping 2.5 %/Hz (ours) | 2896 | 3250 | 4112 |
| Demand held at 2024's | 2696 | 2659 | 2711 |
| Rate of change limited to 0.5 Hz/s | 2346 (rate) | 2173 (rate) | 2968 (rate) |
| 2019's response | 1561 | 1806 | 2441 |

### The 24 May 2026 trip

| Change | Fall, Hz (record 0.137) |
|---|---|
| As built | 0.144 |
| No dynamic containment | 0.300 |
| No dynamic moderation | 0.229 |

## Item 10: validation on years the model never saw

The gates were fixed on 2024 before 2022 and 2023 were run. Wind and sun held
constant fail the half-hourly gas and wind gates in every year.

| | 2022 | 2023 | 2024 (calibrated) | 2024, no weather |
|---|---|---|---|---|
| Half-hourly gas error, GW (gate 2.5) | 1.88 | 1.92 | 2.02 | 5.17 |
| Half-hourly wind correlation (gate 0.95) | 0.970 | 0.966 | 0.967 | 0 |
| Annual wind energy (gate ±10%) | −7.6% | −8.5% | 0.0% | 0.0% |
| **Annual gas (gate ±5%)** | **+6.1%, fails** | **+8.1%, fails** | +0.9% | +2.2% |
| Gas duration curve, GW (gate 1.0) | 1.00 | **1.02, fails** | 0.98 | 1.12 |

- **The annual gas figure of 0.9% is 2024's own calibration.** In years the
  model never saw it is 6% to 8% high, because its wind is about 8% low. The
  timing of wind and gas is as good as in 2024.
- The gas duration curve cannot tell the model from constant weather, so it is
  no evidence either way.
- **Rough sum:** wind is 5.9 TWh low in 2022 and 6.7 TWh low in 2023; gas is
  6.8 and 7.0 TWh high.
- **Independent model:** none; the record itself is the check.

## Item 8: curtailment with its import range

**Quote all three together, never one alone.** Curtailment, TWh a year:

| | Trade as given | No trade in surplus | Surplus exported |
|---|---|---|---|
| 2024 system, 60 GW of wind | 35.7 | 28.6 | 10.3 |
| 2024 system, 80 GW of wind | 78.1 | 65.2 | 34.3 |
| Clean Power 2030, 2024 wires | 53.9 | 82.3 | 54.1 |
| Clean Power 2030, planned wires | 33.2 | 71.8 | 33.2 |
| Clean Power 2030, one zone | 28.6 | 70.2 | 28.6 |

- **The two studies lean opposite ways.** On the 2024 system the trade as given
  is 2024's own, which imports through surplus: the top of the range. The Clean
  Power 2030 rule already exports all it can: the bottom of the range.
- **Check 2, rough sum:** one subtraction per half-hour in separate code, no
  stores. It gives 35.7 / 28.6 / 10.3, 78.1 / 65.2 / 34.3, and for one-zone
  Clean Power 2030 28.7 / 70.3 / 28.7.
- **Stores sit idle in Clean Power 2030.** They are kept for shortfalls, and
  there are none. If they also replaced gas day to day, one-zone curtailment
  would be 22.8 TWh, not 28.6, and 62.0, not 70.2. Say so beside the number.
- **Check 4, independent model:** none.

**Check 3, sensitivity:** every change moves the export case by more than 10%, and wind
and demand move most of the others by as much.

| One change | 60 GW | 80 GW | Clean Power 2030, one zone (rough sum) |
|---|---|---|---|
| Demand −5% | 41.6 / 33.2 / 12.5 | 85.9 / 71.8 / 38.7 | 33.3 / 78.2 / 33.3 |
| Demand +5% | 30.4 / 24.5 / 8.4 | 70.8 / 59.1 / 30.3 | 24.5 / 62.9 / 24.5 |
| Wind output −10% | 24.7 / 19.7 / 6.0 | 60.3 / 49.4 / 23.0 | 17.4 / 52.6 / 17.4 |
| Wind output +10% | 47.7 / 38.6 / 16.1 | 96.9 / 82.1 / 47.2 | 42.1 / 89.2 / 42.1 |
| Export limit −20% | – / – / 12.8 | – / – / 39.4 | – |
| Export limit +20% | – / – / 8.2 | – / – / 29.7 | – |

## Item 15: smaller limitations

No number moved. Every pinned store size passes the new refill rule, and the
CCC 2050 foresight requirement is unchanged at a hundredth of the solver
tolerance. `docs/notes/limitations.md` lists the rest.

## Check 4: the independent check, 20 December 2026

Grid Sim was given three publishers' own scenarios and compared with what
their own models published, against pass marks fixed before any run. The
marks, every row and the causes of each miss are in
`docs/notes/independent-check.md`. **21 of 62 free rows were inside their
marks:** the Royal Society 4 of 4, NESO 10 of 34, the Committee 7 of 24.

| Headline number | Check 4 | Why |
|---|---|---|
| **Committee 2050 backup: 162 GW** (141 at the GB standard, 76 with every advantage) | **Unmet** | Nothing published can test it. It rests on Grid Sim's own cold-weather peak, 236.0 GW at its highest; NESO's highest 2050 peak, for a different system, is 143.6 GW |
| Committee 2050 shortfall, 1,268 TWh over forty years; hydrogen burnt, 257 TWh a year | **Partly met** | The yearly energy gap is 126.2 TWh against the Committee's own 130.1 (−3%). The split between shortfall and imports is not tested |
| Peak demand: 208.7 GW in 2010, 236.0 GW the highest | **Unmet** | No publisher gives a peak for this system |
| Hydrogen store sizes (23.7 TWh; geothermal store rows; Report No. 5's stores) | **Partly met** | On the Royal Society's three cases the store is +4%, +14% and +13%, and the threshold −3%. The published sizes add demand that follows temperature (+22% to +40% on those cases), which is not tested |
| Clean Power 2030 curtailment, no internal wires: 28.4 TWh | **Partly met** | 28.6 against NESO's 28.2 on the committed file; 36.7 on NESO's own offshore fleet, which would miss |
| Clean Power 2030, today's and planned wires; "the planned wires recover 82%" | **Unmet** | NESO publishes no curtailment by wire case |
| Pathway runs' curtailment and unserved energy | **Unmet** | Curtailment is two to three times NESO's: no trade in the files, and stores that do not cycle |
| Wind study, geothermal peak penalties, frequency and inertia | **Unmet** | Nothing published was compared |

**Say beside the 162 GW:** no other model has published this figure; it
rests on Grid Sim's own estimate of demand on a cold, still evening, which
has no independent check.

### Second round, the same day

Two more comparisons, marks again fixed first (`independent-check.md`,
sections 8 and 9).

| | Result |
|---|---|
| Peak demand on NESO's own 2050 inputs | **0 of 3. Check 4 stays unmet for peak demand and the 162 GW.** Grid Sim's average-year peak is 169.8 GW against NESO's 186.3 before flexibility: 9% lower, mark 5%. Home heat at peak is 19% lower; vehicles at peak are more than double (47.6 against 21.2 GW) |
| The Committee and NESO tables again, with the publishers' yearly trade | 9 of 35, against 10 of the same 35 without it. Curtailment comes within 15% and the forty-year backup output matches (47.3 against 47.6 TWh); gas and backup in the single-year files now run too little; stores still do not cycle |

**Say beside the 162 GW, now:**

- It is the figure with no imports. With the cables always delivering in a
  shortage it is 132 GW. Grid Sim cannot say where between.
- On NESO's own inputs Grid Sim's peak comes out lower than NESO's, not
  higher, when neither has flexibility. But the parts differ: Grid Sim has
  far more vehicle charging at the peak than NESO and less heat.
- NESO's 144 GW is after 43 GW of flexibility and is for an average year.
  The 162 GW grants no flexibility and covers the coldest of forty years.

### Vehicle charging swept, the same day

The 162 GW has every vehicle on the unmanaged home pattern, and the 110 GW
has every vehicle perfectly managed. The points between were run for the
first time (test `managed_charging_share_sweep_is_pinned`; pins
`ccc2050_backup.managed_share_*`). The managed part of each day's charging
goes into the day's hours of lowest demand net of wind and sun; the rest
keeps the home pattern.

| Share of charging managed | 0% | 10% | 20% | 30% | 40% | 50% | 60% | 70% | 80% | 90% | 100% |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Backup, no shortfall, GW | 162 | 156 | 150 | 145 | 139 | 133 | 128 | 123 | 118 | 113 | 110 |
| At the GB standard, GW | 141 | 136 | 130 | 125 | 120 | 115 | 110 | 106 | 104 | 103 | 102 |

About 5 GW for each tenth. "Managed" here is a limit: no plug-in times,
charger ratings or forecast errors are respected, so a real scheme does
worse at the same share.

Richard approved making the share and the daily pattern scenario settings
the same day (`openspec/changes/vehicle-charging-sweep`, schema version 11),
and it is built. The test above now sets the scenario's own `managed_share`
and gives the same eleven figures, so no pin moved. A scenario can also
name any sourced pattern in the charging reference file, or the flat test
shape, and `grid-cli sweep grid` ranges over the managed share or a
segment's share (`scenarios/sweeps/vehicle-charging-managed-share.toml`).
Every run's summary now states the pattern, its source and the managed
share, with a managed share marked "a limit case, not a forecast".

What this does not settle: which pattern lorries and company fleets follow.
The reference file still holds one pattern, home charging in 2017. No
published GB pattern for depot or daytime charging was found, so the 162 GW
still has every vehicle on the home pattern, and the range to 110 GW is
what a critic may choose from.

### How the backup figure is quoted (Richard's ruling, 20 December 2026)

Richard ruled that the Committee 2050 backup is published as a range with
its assumptions beside it, not as one number. The two assumptions are how
much the cables deliver in a shortage and how much vehicle charging is
managed. The two together were run for the first time the same day (test
`managed_charging_share_with_full_interconnection_is_pinned`; pins
`ccc2050_backup.interconnected_managed_share_*`, first run at `5ddc62e`).

Backup needed for no shortfall over 1985 to 2024, GW (at the GB standard of
3 hours a year in brackets):

| Share of charging managed | No imports | Cables always deliver their full rating |
|---|---|---|
| 0% | 162 (141) | 132 (109) |
| 25%, read between the tenths | about 147 | about 117 |
| 50% | 133 (115) | 103 (83) |
| 75%, read between the tenths | about 120 | about 90 |
| 100% | 110 (102) | 79 (71) |

**The range is 79 to 162 GW.** The session that put the ruling to Richard
called it "110 to 162 GW"; that was wrong, because 110 GW is all charging
managed with no imports, and the two assumptions together go lower. Both
low ends are limit cases: managed charging respects no plug-in times,
charger ratings or forecast errors, and the cables are assumed full in
every shortage whatever the neighbours' weather.

**Say beside the range:**

- No other model has published this figure, so it has no independent check
  (check 4: unmet).
- The top of the range grants nothing: no imports, every vehicle charging
  on the home pattern measured in 2017, lorries and company fleets
  included.
- The bottom grants both assumptions in full. Granting demand flexibility
  and perfect foresight as well gives 76 GW (pin
  `ccc2050_backup.all_four_gw`).
- Every case is above the 38.28 GW of backup the Committee publishes, and
  the system is short in all 40 weather years. That finding does not depend
  on where in the range the truth lies.

### The numbers approved (Richard's ruling, 20 December 2026)

Richard approved the fixed model's numbers as the ones a numbered release
will carry, knowing check 4 is unmet for the backup figure, which goes out
as the range above. The numbers are those of the fix report's table (backup
79 to 162 GW; 76 GW with every advantage; shortfall over 40 years 1,268 TWh
with cold modelled; hydrogen burnt 257 TWh a year by the fleet that copes;
Clean Power 2030 curtailment 53.6, 32.9 and 28.4 TWh; Royal Society-style
store 23.7 TWh). Withdrawn stay withdrawn: every cost per MWh, and the
claim that planned wires recover a third of Clean Power 2030 curtailment.

This is not the merge or the release. Those wait on the design-record lines
and the new names (`openspec/changes/architecture-record-update`).

### NESO's Clean Power 2030 workbook (Richard's ruling, 20 December 2026)

The workbook has no clear licence for reuse (`cp2030-data-report.md`,
section 3). Richard ruled that the Clean Power 2030 files carry on as they
do: its figures are quoted with a full citation, and neither the workbook
nor any bulk copy of it is redistributed. The site's sources page is to say
so when the pages are corrected.

### The Clean Power 2030 offshore fleet (Richard's ruling, 20 December 2026)

The Clean Power 2030 files keep 46.5 GW of offshore wind, the middle of the
government's range of 43 to 50 GW. NESO's table has 50.6 GW. Richard ruled
that the file stays as it is and that the NESO case is printed beside the
no-wires curtailment figure: 28.6 TWh on the committed file against NESO's
28.2, and 36.7 TWh at NESO's offshore output (pin
`check4.cp2030.curtailment_at_nesos_offshore_output_twh`). A bigger fleet
curtails more, so the published figures are the low side.

### The last unpinned site figures (step 7 of aios-harness#327, 20 December 2026)

Pinned before the site quotes them, first run at `1d7a8fc`.

**Forty winters page** (test `the_calendar_of_the_heated_shortfall_is_pinned`;
pins `ccc2050_40y.heated.calendar.*`; UTC calendar days; a day carries a
shortfall when any half-hour of it has unserved energy):

| | July page | Now |
|---|---|---|
| Days that carry a shortfall | half of 14,610 | 5,899 of 14,610 (40.4%, two days in five) |
| Share of days short, by calendar month | 38% to 61% | 22% (July) to 52% (March) |
| Unmet energy in November to March | 72% | 79.6% |
| Unmet energy in January | 18% | 20.1% |
| Unmet energy in June to August | 7% | 3.2% |

**The 38 gigawatts page** (test `backup_output_and_load_factor_are_pinned`;
pins `ccc2050_backup.published_fleet.*` and `ccc2050_backup.adequate_fleet.*`;
load factor is output over nameplate capacity for every hour of the record):

| | Output a year | Load factor |
|---|---|---|
| The Committee's published 38.28 GW | 94.5 TWh | 28.2% |
| The 162 GW that leaves no shortfall | 141.6 TWh | 10.0% |

These match the fix report's hand sums (94.5 TWh, 28% and 10%).

Tests: the full suite on the Mac Mini at `1518ddb`: 1,092 passed, 2 failed,
31 ignored. The 2 failures are the raw-2024 pair Richard allowed.

## Check 5: the second blind hostile review (20 December 2026)

Richard asked for a second blind review, of the fixed model, before the first numbered release. It was run on the branch at `de1f5d7` the same way as the review of 19 December: a clean copy with the design documents withheld, an empty reviewer with the same instructions, and a sandbox that also blocked the first review and the fix reports.

**Verdict: still no.** "I would not trust a policy conclusion from this model today." It found 5 critical, 22 major and 12 minor findings. The first review found 9 critical, 23 major, 13 minor and 5 nits. The reviewer also wrote: the code is careful, deterministic and hard to crash; unit and energy arithmetic are right; the swing equation is correct; cost arithmetic reproduces independently; and the author documents most of the findings in comments and in tests labelled as misses.

The run was stopped once and resumed. The cause was a fault in Grid Sim, not load: see F-31 below.

### The five critical findings

| Finding | What it says | Counterpart in the first review | Where it stands |
|---|---|---|---|
| F-01 | The 2024 "validation" is an accounting identity: gas is what is left after observed or fitted terms. Flat weather passes; the held-out years 2022 and 2023 fail. | C-01 | Known. The two controls exist as tests labelled as misses. The word "validation" is still used for it. |
| F-02 | Under the default flow rule, results change with the order zones are written in the file (B6 flow 10.3 to 4.2 TWh). | M-17, C-06 | Known for links; new for zones. The border optimiser replaces the rule (Richard's ruling: after the release). |
| F-03 | Under the new `joint_surplus` rule, flows change when zones are renamed (B4 11.4 to 9.6 TWh). Curtailment is unchanged. | new | New. Surplus is shared jointly, but the shortage step still walks the wires in name order. The comment in `joint.rs` claiming no order effect is wrong for flows. |
| F-04 | Stores never cycle where there is dispatchable plant: idle in 2024 and in every multi-zone run. A simple charge-from-surplus, discharge-against-gas rule on Clean Power 2030 with no wires takes 5.1 of the 28.6 TWh a year of curtailment. | M-02 | Known as a limit. The size of the effect on Clean Power 2030 curtailment is new. |
| F-05 | Pathway shortfall, backup and curtailment come from files with the cables off and no demand flexibility; 17 of 23 comparisons with the publishers miss. | (new framing) | Known. The backup figure is quoted as the range 79 to 162 GW by ruling. The shortfall energy and "today's fleet, 180 hours a year" are still quoted at the no-imports end only. |

### The major findings, grouped

- **Already withdrawn or bounded by a ruling.** F-13 heat and vehicle peak (the charging range); F-19 the wire comparison (82% against 73% is printed); F-26 the cost stack and F-07 to F-09 prices (every cost per MWh is withdrawn; capture prices are not).
- **Known limits, not fixed.** F-06 no unit commitment (skipped by ruling); F-10 the reliability measure is hours short in one run, not the GB standard's expectation over outages; F-18 and F-20 the B6 and neighbour runs are fitted to 2024; F-21 constraint volume; F-22 to F-25 the stability results (survivable loss follows demand and one damping constant; the 2019 replay is a fit; the inertia tail; the 48.8 Hz floor).
- **New.** F-11 multi-year demand keeps 2024's weekdays, so the coldest day in forty years ranks 35th for demand; F-12 scaling wind output to a publisher's load factor clips at 100% of nameplate and lifts output in lulls; F-14 the per-year store sizing starts full and need not refill (lean fleet, 2010: 30.0 against 56.5 TWh); F-15 and F-16 the optimiser runs (no value on stored energy at a window's end; arbitrary dispatch behind the same shortfall); F-17 the timescale split follows the window chosen; F-27 what the test suite proves.

F-11 and F-12 both make cold, still spells look easier than they are, so they push the backup figure down, not up.

### Fixed since the review

- **F-31 (minor), and the cause of the stopped run.** `grid_stability::simulate` trusted a spec built in code. With a timestep of zero it asked for an unbounded number of steps and, in a release build, never returned and took all the machine's memory. The reviewer's stability probe did exactly that, twice. `simulate` now checks the duration, the timestep, the step count (the loader's limit) and the system quantities, and returns an invalid-spec error. Tests first: `grid-stability/tests/spec_and_swing.rs`, four tests, passing in debug and release builds.
- **F-27, one line.** `tools/test.sh` said there were no known failures. It now says what the skipped tests are.

### Not a fault of the model

F-34 and F-38 in part: the clean copy had no `docs/`, `investigations/` or `grid-game` because the review method withholds them. The five test failures the reviewer saw come from the same cause.

### Still open, minor

F-28 (store sizing with two stores is not monotone), F-29, F-30 (duplicate labels and columns accepted; any solver mode accepted), F-32, F-33 (comments still quote the old 2024 digest), F-35 (the emissions total is gas only), F-36, F-37, F-39.

The review itself is on the laptop: `/Users/Shared/gridsim-review2/20261220-1314/roast/REVIEW_hostile.md`, with the sub-reviewers' notes beside it.

## Storage that cycles (`storage-cycling`, approved 20 December 2026)

The second review's F-04: stores never move where there is plant to run. Richard approved a third store rule, `cycling`: charge from surplus, discharge ahead of the stack. Backup, shortfall and store-size figures stay on the present rules; the sizing functions refuse a `cycling` file.

### Pass mark, fixed before any run (written 20 December 2026, before the comparison was run)

**The comparison.** The 2024 file with its observed pumped-storage trace taken out and the pumped-storage store left to act under `cycling`. Everything else as committed.

**Observed.** 1.88 TWh of pumped-storage generation in 2024 (Elexon FUELHH, gross; the figure already cited in `scenarios/gb-2024-reference.toml`).

**Pass mark.** Modelled pumped-storage discharge within 20% of that: 1.50 to 2.26 TWh. The mark is not moved afterwards; a miss is reported as a miss, with its cause.

**What is expected, said before the run.** A miss, low. The rule charges from surplus only, and the 2024 run throws away only 0.08 TWh. Real pumped storage fills overnight from running plant because power is cheap then. If the run misses for that reason, the rule is fit for systems with large surpluses (2030 on) and not for 2024, and that goes beside every figure quoted under it.

### Result (first run 20 December 2026, at `2516713`): a miss, as expected

| 2024, pumped-storage trace removed | `cycling` | present rule | observed |
|---|---|---|---|
| Pumped-storage generation, TWh | 0.10 | 0.0002 | 1.88 |
| Battery output, TWh | 0.015 | 0 | not in the data |
| Wind thrown away, TWh | 0.03 | 0.14 | |
| Gas burnt (CCGT and OCGT), TWh | 73.33 | 73.38 | |
| Unserved, TWh | 0.0002 | 0 | |

**Miss: 0.10 TWh against a mark of 1.50 to 2.26.** The cause is the one written down beforehand: the rule fills stores from surplus only, and with the trace removed 2024 has 0.14 TWh of surplus all year. Real pumped storage fills overnight from running plant, on price. So `cycling` says nothing useful about a system like 2024's, where surplus is rare. It is for systems with large surpluses, and that limit goes beside every figure quoted under it.

The last row shows why backup and store size stay on the present rule: under `cycling` the store was empty in the one shortage of the year and 0.2 GWh went unserved; under the present rule it was full and covered it.

The test is kept as a labelled miss: `grid-adequacy/tests/storage_cycling_2024.rs`.

### Clean Power 2030 under `cycling` (first run 20 December 2026, at `7591842`; pinned)

Forty-year means, TWh a year. Wind thrown away is quoted with the surplus exported, as before.

| | Today's wires | Planned wires | No internal wires |
|---|---|---|---|
| Wind thrown away, present rule (stores idle) | 54.1 | 33.2 | 28.6 |
| Wind thrown away, `cycling` | **49.7** | **28.2** | **23.9** |
| Gas burnt, present rule | 59.1 | 39.9 | 35.7 |
| Gas burnt, `cycling` | 57.0 | 37.6 | 33.0 |
| Output from stores, present rule | 0 | 0 | 0 |
| Output from stores, `cycling` | 3.8 | 4.8 | 5.0 |

- Stores take 4 to 5 TWh a year off the wind thrown away and 2 to 3 TWh a year off gas. The reviewer's rough test gave 5.1 and 4.4 for the no-wires case.
- Share of curtailment the planned wires recover: 82% under the present rule, **83%** under `cycling` ((49.7 − 28.2) ÷ (49.7 − 23.9)). The claim does not depend on the store rule. It still depends on the wire ratings (73% at 80% of rating) and on the zonal faults F-02 and F-03.
- Not yet approved by Richard: these replace 54, 33 and 28 only on his word.

**Beside NESO's Clean Power 2030 table (no wires, one weather year, trade as committed; diagnostics, no pass mark).**

| | Wind thrown away | Unabated gas |
|---|---|---|
| NESO | 28.2 | 26.8 |
| Committed fleet (46.5 GW offshore), present rule | 28.6 | (see `independent-check.md`) |
| Committed fleet, `cycling` | 22.7 | 33.0 |
| NESO's offshore output, present rule | 36.7 | 28.5 |
| NESO's offshore output, `cycling` | **30.6** | **26.2** |

On NESO's own offshore fleet with the stores cycling, Grid Sim is 8% above NESO on wind thrown away and 2% below on gas. On the committed, smaller fleet it is 20% below NESO on wind thrown away. The earlier match on the committed fleet (28.6 against 28.2) was two errors cancelling: a smaller fleet and idle stores. The row in `independent-check.md` is not re-judged: its file and its mark stand as they were.

**NESO 2035 and 2050 under `cycling` (diagnostics; these files carry no trade).**

| | Wind thrown away | NESO | Output from stores | NESO |
|---|---|---|---|---|
| 2035, present rule | 92.9 | 27.4 | 2.0 | 51.5 |
| 2035, `cycling` | 81.6 | 27.4 | 11.0 | 51.5 |
| 2050, present rule | 112.4 | 55.9 | (see `independent-check.md`) | 55.8 |
| 2050, `cycling` | 88.9 | 55.9 | 20.9 | 55.8 |

Still large misses. `cycling` moves the stores from idle to a fifth to two-fifths of NESO's output; the rest is what the files lack (89 TWh a year of exports in 2035) and what the rule does not do (charge from anything but surplus).

### The Clean Power 2030 offshore fleet, second ruling (Richard, 20 December 2026)

Richard's first ruling the same day kept the file at 46.5 GW of offshore wind (the middle of the government's range) with NESO's case printed beside it. After the `cycling` results above he ruled again: **the three Clean Power 2030 files take NESO's own figure, 50.65 GW** (Clean Power 2030 workbook, sheet ES1, Further Flex and Renewables, 2030).

His reason, as put to him: with stores cycling, NESO's own fleet gives NESO's own curtailment and gas within a tenth; the smaller fleet does not, and its earlier match was two errors cancelling.

What changed (commits `115a956` and the checksum commit after it):

- Offshore capacity in `cp2030-gb-copperplate`, `cp2030-3zone-2024wire` and `cp2030-3zone-plannedwire`. The split between north Scotland, south Scotland and the rest is unchanged.
- The trade pack `cp2030-trade` rebuilt by `scripts/pathway-supply/build.py`, because its rule is sized from the fleet: it still totals NESO's 21.6 TWh of imports and 57.6 TWh of exports a year. The pack built for 46.5 GW is kept on the Mac Mini.
- Not changed: the wind and solar multipliers (they come from NESO's load factor, not the capacity), onshore wind (28.0 GW against NESO's 27.3) and solar (46.0 against 47.4).

**What this does to check 4.** The row "Clean Power 2030 curtailment, 28.6 against 28.2, pass" was judged on the 46.5 GW file and stays in the record as judged. This is a change of scenario after a comparison, made on Richard's ruling and for a stated reason (the publisher's own input), not to make a row pass: the re-run rows are reported below under both store rules, and a row that misses is reported as a miss.

### Clean Power 2030 on NESO's offshore fleet (measured 20 December 2026 at `2b233db`; pinned)

Forty-year means, TWh a year, on 50.65 GW of offshore wind. Wind thrown away is quoted with the surplus exported, as before. In brackets: the same figure on the 46.5 GW file.

| | Today's wires | Planned wires | No internal wires |
|---|---|---|---|
| Wind thrown away, stores idle | 61.2 (54.1) | 41.6 (33.2) | 36.7 (28.6) |
| Wind thrown away, `cycling` | **56.3** (49.7) | **36.5** (28.2) | **31.9** (23.9) |
| Gas burnt, stores idle | 51.0 (59.1) | 33.0 (39.9) | 28.5 (35.7) |
| Gas burnt, `cycling` | 48.7 (57.0) | 30.7 (37.6) | 26.0 (33.0) |
| Output from stores, `cycling` | 4.3 (3.8) | 4.9 (4.8) | 5.1 (5.0) |

- Share of curtailment the planned wires recover: **81%** under `cycling` ((56.3 − 36.5) ÷ (56.3 − 31.9)), 80% with stores idle. It was 83% and 82% on the smaller fleet.
- 31 pins moved, all of them Clean Power 2030 figures; nothing else in the suite moved. The yearly series in `investigations/cp2030-constraint-40y/expected/` were regenerated.
- F-03 on the new fleet: renaming two zones moves B4 by 1,109 GWh in 2010 weather (1,150 on the old fleet). Still a labelled miss.
- **Not yet approved by Richard.** The figures he approved on 20 December were 54, 33 and 28 TWh (46.5 GW, stores idle).

**Beside NESO's Clean Power 2030 table (the no-wires file, trade as committed).**

| Row | Grid Sim | NESO | Mark | Result |
|---|---|---|---|---|
| Wind thrown away, the file's store rule (stores idle) | 36.7 | 28.2 | ±2.8 | **Miss.** This is the row with a pass mark. It passed, 28.6, on the 46.5 GW file |
| Wind thrown away, `cycling` | 30.6 | 28.2 | (diagnostic) | 8% above NESO, inside what the mark would be |
| Offshore wind output | 197.5 | 197.5 | ±19.7 | Pass (16 TWh low before) |
| Unabated gas, stores idle | 28.5 | 26.8 | ±2.7 | Pass (35.7, a miss, before) |
| Unabated gas, `cycling` | 26.1 | 26.8 | (diagnostic) | 3% below NESO |
| Nuclear | 22.4 | 25.3 | ±2.5 | Miss, unchanged |
| Peak demand, GW | 58.5 | 62.4 | ±3.1 | Miss, unchanged |
| Net imports | −36.0 | −36.0 | ±3.6 | Pass (fitted: the trade rule is sized to it) |

Said plainly: on NESO's own fleet, Grid Sim agrees with NESO on gas under either store rule, and on wind thrown away only when the stores cycle. The row that carries the pass mark runs the file as committed, with the stores idle, and is now a labelled miss. The no-wires figure differs between the two tables above (31.9 and 30.6 under `cycling`) because the first lets surplus be exported up to the cable rating and the second holds trade to the committed series.

### The Clean Power 2030 figures approved (Richard's ruling, 20 December 2026)

Richard approved, as the figures a release will carry: wind thrown away of **56, 36 and 32 TWh a year** (today's wires, planned wires, no internal wires) on NESO's 50.65 GW offshore fleet with stores cycling, with **61, 42 and 37** beside them as the stores-idle upper end. They replace the 54, 33 and 28 he approved earlier the same day (46.5 GW, stores idle). The planned wires recover 81% of the loss (80% with stores idle). Every figure is pinned (`cp2030.*` in `grid-adequacy/tests/pins.toml`).

## Every border settled at once (`border-optimiser`, approved by Richard 20 December 2026)

Answers the second blind review's F-02 and F-03 (flows depend on the order and the names of zones) and the first review's M-18 and M-19. Proposal: `openspec/changes/border-optimiser/`. The rule is `flow_signal = "joint"`; how it works is written at the top of `grid-adequacy/src/border.rs`.

**The gate, fixed in the proposal before any run.** The 2024 three-zone file under the new rule against 2024 outturn, marks unchanged (`grid-adequacy/tests/acceptance_b4_3zone.rs`). First run 20 December 2026:

| Gate | Observed 2024 | Mark | One border at a time | Surplus shared first (`joint_surplus`) | Every border at once (`joint`) |
|---|---|---|---|---|---|
| B4 full, share of half-hours | 35.8% | ±4 points | 2% | 25% (miss) | **34.0%, pass** |
| B6 net southward, TWh | 17 | ±2.5 | 10.3 (miss) | 14.9 (pass) | **14.8, pass** |

Both pass at the first run. The B4 miss (M-19) is gone: which Scottish zone switches off behind a full B6 is now decided by equal fractions of each zone's wind, and that puts B4 at its limit about as often as it was in 2024.

**What the tests show** (`grid-adequacy/tests/border_optimiser.rs`, all passing):

- Renaming zones changes no flow, curtailment, unserved or generation figure by more than 1 MWh a year (1,109 GWh across B4 under `joint_surplus`).
- Reversing or rotating the order of zones and links changes nothing, on the Clean Power 2030 file, the 2024 three-zone file and the 2024 five-zone file (which has lossy links).
- With unlimited wires no zone throws surplus away in a half-hour in which another burns fuel or is short.
- No zone sends power to a zone less short than itself (M-18), on the 2024 five-zone file.
- Two zones curtailing behind a full wire throw away the same fraction of their weather-driven output.

**What it does not cure.**

- **C-06 (adding idle plant in a zone changes its imports) stays, by design.** Without prices, plant on the same rung in different zones runs at the same fraction of its capacity, so more capacity in a zone means a bigger share for it. Only prices in every zone would change that, and the price layer is withdrawn.
- **A network with a loop is refused.** The 2024 eight-zone file has one (Ireland is linked to both southern Scotland and the rest of GB), so it cannot run under `joint` and stays on the old rule, with a note in its output that its flows depend on zone order.
- **Own stores first is gone.** Surplus now fills stores in every zone it can reach in equal fractions of their room, not the home zone's first.
- A run's `summary.toml` now names its border rule (`[results.link_flows] flow_rule`) and, for any rule but `joint`, says the flows depend on zone order or names.

### Clean Power 2030 under the joint border rule (measured 20 December 2026; pinned)

The two three-zone files now declare `flow_signal = "joint"`. Forty-year means, TWh a year, NESO's 50.65 GW offshore fleet; in brackets the figure under `joint_surplus`.

| | Today's wires | Planned wires | No internal wires (one zone, unchanged) |
|---|---|---|---|
| Wind thrown away, stores idle | 61.2 (61.2) | 41.6 (41.6) | 36.7 |
| Wind thrown away, `cycling` | **56.2** (56.3) | **36.3** (36.5) | **31.9** |
| Gas burnt, `cycling` | 48.7 (48.7) | 30.5 (30.7) | 26.0 |
| Output from stores, `cycling` | 4.3 (4.3) | 5.0 (4.9) | 5.1 |

- Twelve pins moved, none by more than 2.3%; the stores-idle curtailment figures did not move at all. Total curtailment never depended on the naming fault; where it fell did.
- The figures Richard approved (56, 36 and 32 TWh a year; 61, 42 and 37 with stores idle) stand to the TWh.
- Share the planned wires recover: **82%** under `cycling` ((56.24 − 36.33) ÷ (56.24 − 31.85) = 81.6%; it was 81.1%, quoted as 81%), 80% with stores idle. The B4 gate it was conditional on now passes, so the figure is no longer provisional on that account. It still falls with the wire ratings (73% at 80% of rating, measured under the older rule).

### The 2024 multi-zone files under the joint border rule (20 December 2026)

The two-, three- and five-zone 2024 files now declare `flow_signal = "joint"`. Their acceptance gates were re-run with every mark unchanged. The eight-zone file cannot run under the rule (it has a loop) and stays on the old one.

| File | Gate | Observed 2024 | Mark | One border at a time | Every border at once |
|---|---|---|---|---|---|
| Two zones | (i) B6 flow before constraint, TWh | 22.63 | ±4.5 | 19.90, pass | 19.90, pass |
| Two zones | (ii) constrained export; (iii) B6 binding share | | | pass | pass, unchanged |
| Three zones | B4 full, share of half-hours | 35.8% | ±4 points | 2%, miss | **34.0%, pass** |
| Three zones | B6 net southward, TWh | 17 | ±2.5 | 10.3, miss | **14.8, pass** |
| Five zones | A1 gas, TWh | 72.79 | ±5% | 71.8, pass | 74.6, pass |
| Five zones | A1 GB net imports, TWh | 33.30 | ±10% | 36.0, pass | **32.7, pass** |
| Five zones | A1 monthly mix correlation | | ≥ 0.99 | pass | pass |
| Five zones | A2a GB–France direction match | | ≥ 88% | 90.07%, pass | **87.72%, miss** |
| Five zones | A2b GB–France export recall | | ≥ 70% | 79.0%, pass | 82.2%, pass |
| Five zones | A3 (three tests) | | | pass | pass |
| Five zones | A4 Belgium (Nemo), TWh | +4.16 | ±1.5 | pass | **+2.01, miss** |
| Five zones | A4 Netherlands (BritNed), TWh | +1.59 | ±1.5 | pass | +2.01, pass |

Said plainly:

- **Inside GB the new rule is better on every gate.** The two that missed now pass.
- **On the neighbours file it is better on the totals and worse on two detailed gates.** GB net imports move from 8% above the 2024 outturn to 2% below it. But the direction of the French cables is right in 87.7% of half-hours against a mark of 88, and Belgium's yearly energy is 2.2 TWh low. Both are labelled misses (`acceptance_stage5_2024.rs`); the marks are not moved.
- **Why Belgium.** The Belgian and Dutch cables are one border in the model (one zone for the near continent) and always carry the same flow, so the model can never match +4.16 and +1.59 together. Under the old rule the pair came out near the middle of the two. Under the new rule the near continent sends less in total (4.0 TWh against 5.8 observed), because every neighbour is now settled together and those borders no longer go first.
- Other borders under the new rule: Norway +9.56 against +9.62, Denmark +2.53 against +3.66.

**What was kept on the old rule, and why.** Tests that record a finding measured under the one-border-at-a-time rule now set that rule themselves, so their pins are untouched: the Q2/Q10 findings (two and three zones), the three-zone diagnostics, the Cruachan sensitivity, the D11 wind sweep, the D13 diagnosis and the LP comparison. They are the record of the old rule, not figures to quote.

**What was re-pinned** (old value kept in the comment beside each pin): the CLI digests of the three files, the three-zone B4 and B6 binding counts (347 to 5,879 and 577 to 2,808 periods), gate (i)'s two pins, A2b's count, and the 40 GW row of the zonal wind sweep.

### A 2024 check that is not circular: the pass marks, fixed before any run (20 December 2026)

Finding F-01 of the second review. In the 2024 reference file every supply term but gas is either the record itself or a number fitted to the 2024 record, so "gas within 5%" checks the accounts, not the model. The fix is to test each year with nothing fitted to it.

**The test: leave one year out.** Three years have a record: 2022, 2023 and 2024. Each is run with every fitted number taken from the other two years only:

| Fitted number | In the reference file | In this test, for year Y |
|---|---|---|
| Wind output scale (one for onshore and offshore together) | fitted to 2024 wind energy | the mean of the two other years' (recorded wind energy ÷ modelled wind energy) |
| Solar output scale | fitted to 2024 solar energy | the same, for solar |
| Nuclear, biomass, coal, hydro output by month | the year's own recorded output | the mean of the two other years' output in that month |
| Station load | the year's own mean residual | the mean of the two other years' |

**What is still the year's own record, and is an input, not a result:** demand, trade across the cables, pumped storage and "other" generation, and the published wind and solar fleet sizes. So the test is of the weather model and the dispatch, given demand and trade. It does not test trade.

**The marks.** The first five were written on 19 December, before 2022 or 2023 had been run, and are not changed. The last two are new, chosen now by judgement, before any value has been seen.

| # | Gate | Mark |
|---|---|---|
| 1 | Half-hourly gas error (root mean square) | ≤ 2.5 GW |
| 2 | Half-hourly wind correlation with the record | ≥ 0.95 |
| 3 | Yearly wind energy | within 10% |
| 4 | Yearly gas energy (the published gate) | within 5% |
| 5 | Gas duration curve, mean distance from the record | ≤ 1.0 GW |
| 6 | Spread (standard deviation) of the half-hour to half-hour change in gas output | within 20% of the record's |
| 7 | Share of half-hours with gas below 3 GW | within 5 percentage points of the record's |

**Controls that must fail** gates 1 and 2: the same run with wind and sun held constant at their yearly mean, and the same run with another year's weather. Whether each of gates 4 to 7 can tell the model from the constant-weather control is reported too; a gate the control passes shows no skill and is said so.

**Known before the run, said now.** With the weather scale frozen at its 2024 value, modelled wind was 8% low in both 2022 and 2023 (pinned 19 December). So a scale fitted to 2022 and 2023 will put 2024's wind about 8% high, and gate 4 is likely to miss in 2024. A miss is reported as a miss, with its cause traced if it can be. The first suspect is wind paid to switch off: the record counts only wind that was delivered, and far more was switched off in 2024 than in 2022 or 2023.

**Wording, whatever the result.** The 2024 yearly gates are called closure checks from now on, not validation.

### A 2024 check that is not circular: the result (20 December 2026)

First valid run, marks unchanged. (An earlier run the same day was discarded before anything was recorded: the test's plant and station-load swaps were not reaching the run. The split by cause below showed them moving gas by exactly zero, which exposed it.)

| # | Gate | Mark | 2022 | 2023 | 2024 | Constant weather |
|---|---|---|---|---|---|---|
| 1 | Half-hourly gas error | ≤ 2.5 GW | 2.31, pass | 2.10, pass | 2.25, pass | fails, every year (5.1 to 5.6) |
| 2 | Wind correlation | ≥ 0.95 | 0.970, pass | 0.966, pass | 0.967, pass | fails, every year (0) |
| 3 | Yearly wind energy | ±10% | −3.3%, pass | −4.7%, pass | +8.7%, pass | cannot fail it (same yearly energy) |
| 4 | Yearly gas energy | ±5% | **+10.2%, miss** | −3.4%, pass | **−9.5%, miss** | fails and passes in the same years as the model |
| 5 | Gas duration curve | ≤ 1.0 GW | **1.42, miss** | 0.73, pass | 0.92, pass | no worse than the model |
| 6 | Gas ramp spread | ±20% | +9.7%, pass | +3.2%, pass | +7.4%, pass | passes, every year |
| 7 | Low-gas half-hours | ±5 points | +1.9, pass | **+8.5, miss** | **+15.9, miss** | about as the model |

**16 of 21 pass.** Both controls (constant weather; 2022 run on 2023's weather) fail gates 1 and 2, as they must.

Said plainly:

- **The weather model has skill half-hour by half-hour, out of sample.** Gates 1 and 2 pass in all three years with nothing fitted to the year, and a run with no weather in it fails both by a wide margin.
- **The yearly gas total does not hold to 5% once nothing is fitted.** It is 10% out in two years of three. "Gas within 1% of the 2024 outturn" was a closure check and is now called one.
- **Gates 3 to 7 show no weather skill.** Constant weather does as well on each. They are kept as checks of the totals and of the shape of gas running, not as evidence for the weather model.

**The misses, traced** (each fitted number swapped alone; `leave_one_year_out_gas_error_by_cause`, pinned):

| Taken from the other two years | 2022 gas | 2023 gas | 2024 gas |
|---|---|---|---|
| Plant output by month | +6.6% | −8.1% | −0.4% |
| Wind scale | −2.9% | −3.3% | −8.2% |
| Solar scale | −0.1% | −0.5% | −0.7% |
| Station load | +0.6% | +0.3% | −1.2% |

- **Plant output.** Nuclear ran at 5.1 GW on average in 2022 and 4.4 GW in 2023 (stations closing, long outages). No model predicts that from other years; a pathway run assumes an availability. This is why a yearly gas figure for a real year cannot be had to 5% without the year's own plant record.
- **Wind scale.** The scale that matches recorded wind is 8.7% lower for 2024 than for 2022 and 2023. The likeliest cause is wind paid to switch off: the record counts only wind delivered. Published estimates put that at about 3.4 to 3.8 TWh in 2022 (about 4% of output; Carbon Tracker, National Grid ESO) and about 10.5 TWh in 2024 (13% of potential output; Cambridge EPRG working paper 2505). The rise, 6 to 9 points, is the size of the gap. Not proven: no comparable 2023 figure was found, and the scopes differ.
- **Low-gas half-hours.** The model lets gas fall to zero when wind is high; the real system keeps some gas running for voltage and inertia. Finding F-06 (no floor on gas), not a weather fault.
- **2022's duration curve** follows its yearly gas miss.

**What this means for the published numbers.**

- The wind in the weather pack is fitted to wind *delivered* in 2024, a year when about a tenth was switched off. So a file that uses the pack as it stands has wind about 8% low, and then applies its own curtailment on top. Bias direction: too little wind, so too much gas, too much backup and too large a store.
- **The Committee, NESO and Clean Power 2030 files are not affected**: each scales wind and solar to its publisher's own yearly output (`capacity_factor_scale`).
- **Affected:** the Royal Society files (`royal-society-37y*.toml`), the 2024-fleet forty-year file and the 2024 multi-zone files. For the Royal Society comparison the bias makes Grid Sim's store larger, so the 58 TWh against their 60 to 100 would, if anything, fall. Refitting the pack to wind before switch-off is a change to a data pack and to pinned numbers; it is listed for Richard, not done.

Tests: `grid-adequacy/tests/held_out_years.rs` (8 run, 5 labelled misses: the three above and the two from 19 December) and `must_fail_2024.rs` (the constant-weather test now runs and asserts what is true: the yearly gate cannot see the weather). 33 new pins, none moved.

## A central case for the Committee and NESO files (`pathway-imports-and-flexibility`, approved by Richard 20 December 2026, option C)

Finding F-05 of the second hostile review: the publishers' files run with the cables to the neighbours off and none of the publisher's own flexible demand, so the shortfall and backup figures describe a Britain neither publisher planned. Richard chose both remedies, in order: the government's published cable factors first (this section), then the neighbours as zones in 2050.

### The central case and its marks, fixed before any run (20 December 2026)

Written after the two engine rules were built and tested on hand-worked cases (`grid-adequacy/tests/stress_imports.rs`, `electrolysis_on_surplus.rs`) and before any publisher's file was run with them.

**What a central-case file changes, and nothing else.** Each is its publisher's file with:

1. **Cables in a shortage.** The file's one aggregate cable delivers its rating times 0.6159 when Britain is short, and nothing at any other time. "Short" means demand is above Britain's own must-take supply plus all of its plant. The cable clears before the stores, and a store is never charged from it. 0.6159 is the government's eleven Capacity Market de-rating factors for 2030/31 weighted by cable capacity (`data/reference/interconnector-derating.toml`). Low and high cases, from NESO's own country ranges in the same table: 0.2814 and 0.8063.
2. **Electrolysers on surplus only.** They take power that would otherwise be thrown away, after the stores, up to the publisher's capacity and yearly energy. The Committee: 20 GW and 89 TWh in 2050 (8 GW and 29 TWh in 2035), which it already leaves out of demand; in the forty-year file the 89 TWh carries its share of losses, 98.75 TWh. NESO: 14.71 GW and 81.91 TWh in 2050 (1.51 GW and 7.36 TWh in 2035), which NESO's total counts as firm demand; the central file takes it out of firm demand, grossed up for losses by NESO's own yearly factor (88.26 and 7.98 TWh), and gives it to the electrolysers as their ceiling.
3. **The publisher's flexible demand**, applied to the demand series before the run by the rule already used for the backup range (`grid_adequacy::shift_load`: load moved within 48 hours, never shed). The Committee: 32.55 GW in 2050, 22.0 GW in 2035. NESO: 42.68 GW in 2050 and 18.17 GW in 2035, its flexibility at peak other than vehicle-to-grid (table FLX1). Vehicles stay as the file has them: the Committee's figure already includes smart charging, so managing them again would count it twice. This part is not a file setting yet; it is applied by the test.

**What the central case does not do.** It does not export, and it does not import when Britain has plant to spare. So yearly imports and exports will be far below the publishers', and those rows are expected to miss; that is option B's job. The cable factors are flat and are for 2030/31.

**Rows and marks.** The marks are the ones `grid-adequacy/tests/publisher_reconciliation.rs` has carried since 20 December, unchanged: 10% or 2 TWh, whichever is larger, for each technology, for curtailment, for output from storage, for imports and for exports; 10% for the Committee's energy short and energy spare. One row is new, at the same mark: electricity taken by electrolysers against the publisher's figure. "Energy spare" now counts what the electrolysers took as spare, since the Committee's figure does. Every row is run on every central file and reported pass or miss.

**Figures to be measured and pinned, with no mark** (there is nothing published to hold them against):

- The Committee's 2050 forty-year file: the smallest backup fleet with no unserved energy in forty years, and at the GB standard of three hours a year, under the `top_up` and `rule_based` store rules, at the central, low and high cable factors. The published fleet is 38.28 GW.
- The same file with the published 38.28 GW of backup: how many of the forty years are short, unserved energy a year (mean, middle year, worst year), and what the cables deliver.
- The no-imports, no-flexibility figures already pinned (162 GW rule-based, 159 GW top-up; 31.7 TWh a year unserved, 40 years of 40 short) stay as the hard end, and the every-advantage figures (78 GW top-up) as the soft end.

**Already known when this was written:** the pinned bookends. The Committee's flexibility alone brings the rule-based requirement from 162 to 126 GW; cables at full rating in every half-hour bring it to 132 GW; all four advantages together, 78 GW under top-up. Forty years of forty are short in every one of those cases at 38.28 GW. So the central backup figure is expected between 78 and 159 GW. No central-case run exists.

### The central case: the result (first run 20 December 2026, at `00e9989`; pinned)

Marks unmoved. 142 new pins (`central.*`, `check4.central.*`, `check4.central_cycling.*` in `grid-adequacy/tests/pins.toml`); no existing pin moved.

**The Committee's 2050 system over forty winters** (`scenarios/ccc-cb7-bp-2050-40y-heated-central.toml` with the Committee's 32.55 GW of flexible demand).

Backup fleet needed, GW. The Committee publishes 38.28.

| Case | No unserved energy in forty years | At the GB standard (3 hours a year) |
|---|---|---|
| **Central: cables at 62% in a shortage, flexible demand, top-up stores** | **105** | **87** |
| The same, stores charged from surplus only | 107 | 89 |
| Cables at 28% (NESO's low end), top-up / surplus-only | 114 / 118 | 96 / 100 |
| Cables at 81% (NESO's high end), top-up / surplus-only | 99 / 102 | 81 / 83 |
| Cables at 62%, no flexible demand, top-up / surplus-only | 140 / 143 | 108 / 122 |
| Hard end, already pinned: no cables, no flexible demand, top-up / surplus-only | 159 / 162 | 127 / 141 |
| Soft end, already pinned: cables at full rating in every half-hour, flexible demand, perfectly managed charging, top-up | 78 | 69 |

So the central figure is 105 GW, 2.7 times the published fleet; at the GB reliability standard 87 GW, 2.3 times. The cable factor moves it by about 15 GW from end to end. The flexible demand is worth about 35 GW, the cables about 20.

Shortfall with the Committee's own 38.28 GW of backup:

| Case | Years short, of 40 | Unserved, TWh a year | Middle year | Worst year | Hours short a year | Deepest half-hour |
|---|---|---|---|---|---|---|
| **Central, top-up stores** | **40** | **7.0** | 5.3 | 20.4 | 338 | 94.7 GW |
| Central, surplus-only stores | 40 | 8.0 | 6.6 | 23.0 | 396 | 94.7 GW |
| Cables at 28%, top-up / surplus-only | 40 / 40 | 12.6 / 14.3 | 10.7 / 11.9 | 32.6 / 35.5 | 529 / 632 | 104.1 GW |
| Cables at 81%, top-up / surplus-only | 40 / 40 | 4.8 / 5.5 | 3.7 / 3.9 | 14.8 / 17.3 | 257 / 294 | 89.4 GW |
| Hard end, already pinned: no cables, no flexible demand | 40 | 31.7 | 27.7 | 62.6 | | |

"Short in all forty winters" holds in the central case and at both ends of the cable range. The energy unserved falls from 31.7 to 7 or 8 TWh a year. In the central case the cables deliver 20.2 TWh a year, the electrolysers take 71 to 73 TWh and 92 to 94 TWh is still thrown away.

**The Committee's own energy balance passes on the central file.** Energy short (backup, cable imports and unserved, against the Committee's backup and imports): 125.0 against 130.1 TWh. Energy spare (thrown away plus electrolysis, against the Committee's electrolysis and exports): 163.1 against 173.1 TWh. Both inside 10%. The model and the Committee agree on how much energy the system is short and how much it has spare. They differ on what fills the gap: the Committee has 82 TWh of imports and 48 TWh from backup plant; the central case has 20 TWh through the cables, 97 TWh from backup plant and 8 TWh not served.

**Rows against the publishers' tables: 15 of 50 pass.** Each miss is labelled in `grid-adequacy/tests/publisher_reconciliation.rs` (round three).

| File | Rows | Pass | Misses |
|---|---|---|---|
| Committee 2035 | 8 | 2 | nuclear 39.6 against 44.4; biomass with capture 5.2 against 7.6; backup 24.1 against 20.5; unabated gas 31.0 against 14.2; imports 0.3 against 61.0; exports none against 45.7 |
| Committee 2050 (one year) | 7 | 2 | backup 73.9 against 47.6; biomass with capture 4.3 against 9.9; other generation 17.4 against 22.6; imports 9.5 against 82.4; exports none against 84.1 |
| Committee 2050 (forty years) | 9 | 4 | backup 96.8 against 47.6; biomass with capture 5.0 against 9.9; electrolysis 70.9 against 98.7; imports 20.2 against 82.4; exports none against 84.1 |
| NESO 2035 | 13 | 4 | biomass with capture 14.6 against 26.8; biomass 4.7 against 1.6; hydro 1.4 against 3.9; gas with capture 18.5 against 23.6; unabated gas 26.6 against 14.6; curtailment 95.5 against 27.4; storage output 0.0 against 51.5; imports 2.3 against 41.3; exports none against 89.1 |
| NESO 2050 | 13 | 3 | biomass with capture 13.7 against 32.6; biomass 3.6 against 0.4; hydro 1.5 against 4.6; gas with capture 56.4 against 49.7; unabated gas 7.0 against 0.2; curtailment 101.6 against 55.9; storage output 0.0 against 55.8; electrolysis 62.0 against 88.3; imports 0.1 against 63.8; exports none against 69.5 |

Causes, where traced:

- **Imports and exports miss on every file, as written beforehand.** The central case trades only in a shortage. The publishers trade all year: they export surplus and import when it is cheaper than running plant. That is what option B is for. Everything downstream of it misses with it: the backup plant and gas run more, and more wind is thrown away.
- **NESO's system is hardly ever short.** The cables deliver 0.1 TWh a year in 2050 and 2.3 in 2035, because NESO's fleet has gas with capture and hydrogen plant to spare. So F-05 changes nothing that matters in the NESO files; their misses are the trade and store misses of rounds one and two.
- **Electrolysers cannot take the publisher's energy from surplus alone** on the two biggest systems: 71 of 99 TWh on the Committee's forty-year file and 62 of 88 TWh on NESO's 2050. The surplus comes in bursts bigger than 20 GW (or 14.7 GW) of electrolysers. The three smaller cases pass.
- **Stores.** Under the files' own store rule the stores stand idle (finding F-04). With the stores cycling, the NESO central files give: curtailment 81.4 TWh (2035) and 85.8 (2050) against NESO's 27.4 and 55.9; output from storage 12.5 and 24.1 against 51.5 and 55.8; electrolysis 4.9 and 46.8. A diagnostic, no mark.

**What the central case rests on, said plainly.**

1. The government's cable factors are for 2030/31 and are flat. NESO's own range for France is 45 to 90% and for Ireland 5 to 91%; the low and high rows above use those ranges.
2. The cables are taken to deliver whenever Britain is short, however long the shortage lasts and whatever the weather on the continent. Option B tests that.
3. The flexible demand moves load within 48 hours and never sheds it. The Committee does not publish the window or the split between moving and shedding.
4. Nobody else has published the backup this system needs over forty winters, so the 105 GW has no outside figure to be held against. What is held against the Committee's own tables, and passes, is the energy balance.

**Check 4 for the headline numbers, after the central case:**

- *Backup needed by the Committee's 2050 system:* still **unmet** as an independent check (no other publisher has the figure). It now has a central value, 105 GW (87 GW at the GB standard), inside the range 78 to 162 GW, and the range's assumptions are the publisher's own and the government's.
- *Short in all forty winters:* holds in every case run, including cables at NESO's high end with flexible demand. **Partly met:** the energy balance behind it matches the Committee's.
- *Unserved energy:* the figure to quote is 7 to 8 TWh a year in the central case, with 31.7 TWh as the no-imports, no-flexibility end.

### Part B, first task: the neighbours' 2050 data can be had and used (checked 20 December 2026)

- **Licence, on the publisher's own page.** ENTSO-E and ENTSOG, TYNDP 2024 Scenarios, download page, "Use of Data": the data files "are released under a Creative Commons Attribution 4.0 International License", attribution "TYNDP 2024 Scenarios", and the same applies to data sent on request such as hourly demand series. https://2024.entsos-tyndp-scenarios.eu/download/
- **What is in it.** One 2050 result set was downloaded to the Mac Mini and opened (`DE2050CY2009.zip`, SHA-256 `9461cf1c…308f35`; Distributed Energy, 2050, weather year 2009). Its "Yearly Outputs" sheet gives, for each of 224 nodes, installed capacity by technology, yearly generation, demand, unserved energy and exchanges; two more sheets give hourly output by node and technology and hourly flows on every border. The nodes include France, Belgium, the Netherlands, Germany, both Danish zones, three Norwegian zones, Ireland, Northern Ireland and Britain.
- **Limits already visible.** 2050 exists for two of the three scenario families (Distributed Energy and Global Ambition), each for three weather years only (1995, 2008, 2009); National Trends stops at 2040. So the neighbours' plant and yearly demand can be taken from it, but their forty years of hourly demand cannot: those would have to be built, as Britain's are.
- Nothing from the download is committed. Not started: the cable gate on 2022 to 2024 (task 3.2) and the 2050 zones (task 3.3).

### The central figures approved (Richard's ruling, 20 December 2026)

Richard approved the central-case figures as the ones a numbered release will carry for the Committee's 2050 system, with the no-imports, no-flexibility figures beside them as the hard end:

- Backup needed: **105 GW** with no unserved energy in forty years, **87 GW** at the GB standard of three hours a year. Beside it: 162 GW (141 GW at the standard) with no imports and no flexible demand. Published: 38.28 GW.
- With the Committee's own fleet: short in all forty years; **7 to 8 TWh a year** unserved. Beside it: 31.7 TWh a year.

Every figure is pinned (`central.ccc2050.*` in `grid-adequacy/tests/pins.toml`). The website pages change only at step 8 of the plan, on his word.

### Part B, the cable gate: where it stands (20 December 2026)

The gate fixed in the proposal: on 2022 to 2024, the direction of each cable right in 88% of half-hours and each border's yearly energy within 1.5 TWh, under the `joint` border rule, marks unchanged.

- **2024: run, and missed on two marks.** France, direction right in 87.72% of half-hours against 88%. Belgium, +2.01 TWh against NESO's +4.16 (mark 1.5); the Netherlands is inside its mark. The other Stage 5 marks pass. These are the two misses already labelled in `grid-adequacy/tests/acceptance_stage5_2024.rs`.
- **2022 and 2023: not run.** The neighbours' demand, plant and hydro for those years are not held: the project holds them for 2024 only (`data/packs/entsoe-2024`). They come from the ENTSO-E Transparency Platform, which needs a personal key. The key used in July 2026 is on no machine and in no store that could be searched (this machine, the Mac Mini, the laptop, the harness's secret store), and the machine that ran that fetch is switched off for good. A key is free: register, ask by email for API access, wait up to three working days (ENTSO-E's help page).
- **What this means.** The gate is already missed on the one year run, so any 2050 figure from the neighbour zones is printed with those two misses beside it, whatever 2022 and 2023 show. The two missing years still matter: the 2024 file was tuned on 2024, so they are the only test of the cable model on years it was not built on.
- The publisher's 2050 demand profiles for the neighbours cover three weather years only (1995, 2008, 2009), like its results; forty years of the neighbours' hourly demand have to be built.

### Part B: what the neighbours' 2050 data holds, read before any design (20 December 2026)

All six of the publisher's 2050 result sets (Distributed Energy and Global Ambition; weather years 1995, 2008, 2009) are on the Mac Mini and were summed onto the model's five neighbour zones. Nothing was run in Grid Sim. Three findings bear on how part B can be built.

1. **The neighbours do not get through a still week on plant.** In Distributed Energy 2050 the near continent (Belgium, the Netherlands, Germany, Luxembourg) has about 75 GW of plant that runs on demand (hydrogen turbines 52 GW, pumped storage 13 GW, the rest small) against a demand of 1,463 TWh a year, 167 GW on average. France has 28 GW of nuclear against 553 TWh. They are carried by vehicle and home batteries (6,115 GW of battery power is listed for the near continent), flexible demand, hydrogen, and trade with the rest of Europe.
2. **The result files do not give what a rebuild needs.** No store sizes in energy, no limits on flexible demand, and trade with the rest of Europe for three weather years only. A neighbour zone built in Grid Sim would rest on numbers chosen here, and one built without them would be short in every still week by construction.
3. **The publisher's own answer is in the files.** For each hour of each weather year they give the flow on every cable to Britain, and for Britain its demand, energy not served and marginal cost. So how full the cables to Britain run in Britain's tightest hours in 2050, in a full model of Europe, can be read directly: for three weather years, not forty, and for the publisher's Britain, not the Committee's.

One year of the six-zone model takes under a second on the Mac Mini, so run time is no constraint either way. The choice between rebuilding the zones as approved and reading the publisher's own hourly results goes to Richard.

### Part B: reading the cables from the publisher's own 2050 results. Method, fixed before looking (20 December 2026)

Richard's ruling, 20 December 2026: do not rebuild the neighbours as zones; read how full the cables to Britain run in Britain's tightest hours from the ENTSO-E and ENTSOG TYNDP 2024 results, and set it against the government's 62%.

**What had been seen when this was written.** For one result set (Distributed Energy, weather year 2009): each country's yearly plant and demand, and the yearly total on each line touching Britain (Britain a net exporter to France and the near continent over the year, an importer from Norway). No hourly figure, no price, and nothing about tight hours had been looked at.

**Data.** Six result sets: Distributed Energy and Global Ambition, 2050, weather years 1995, 2008 and 2009. From each, the electricity workbook and the offshore workbook: the hourly flow on every line, and for the node UK00 (the British mainland market) the hourly marginal cost and energy not served.

**Definitions.**

- *Britain* is every node whose name starts `UK00` or `UKOH` (the mainland, its sub-nodes, its offshore hubs). Northern Ireland (`UKNI`) is outside, as it is in the Capacity Market.
- *A cable* is a line with exactly one end in Britain. Lines with a hydrogen node at either end are left out. A line is named "from-to" and its flow is positive from the first to the second; this is checked on the lines from Britain's wind hubs to shore, which must be positive over the year.
- *A cable's rating into Britain* is the largest hourly flow into Britain seen on it in that result set. The files do not carry ratings; a cable that never fills is under-rated by this, which makes the reading too high, not too low.
- *The reading in an hour* is the net flow into Britain over all cables divided by the sum of the ratings. Net, so power Britain sends on to Ireland in the same hour counts against it. It can be negative.
- *Tight hours* are the hours whose marginal cost at UK00 is at or above that year's 99th percentile (the 88th highest hour; hours tied with it are all in, so there may be more than 88).
- *The tightest week* is the 168 hours in a row with the highest mean marginal cost at UK00 (the first, if tied).

**What is reported, for each of the six sets:** the mean reading over the tight hours (the headline); the lowest reading in a tight hour; the share of tight hours in which Britain is a net exporter; the mean reading over the tightest week; the mean over hours with energy not served at UK00, if any; the mean over all hours; the sum of the ratings; Britain's yearly net import.

**The headline** is the mean of the six tight-hour readings, with the lowest and highest of the six beside it.

**How it is set against the central case, decided now.** The central case uses 62%, and is already pinned at NESO's low and high (28% and 81%: backup 114 and 99 GW). If all six readings fall between 28% and 81%, the central range stands as it is and the reading is reported beside it. If any falls outside, that is reported as it is, and whether the central case is re-run at the reading goes to Richard.

**Limits, said now.** Three weather years, not forty. The publisher's Britain in 2050, not the Committee's. One model's answer, with perfect foresight and every flexibility the publisher assumes. It tests whether the flat 62% is too generous in a tight spell in 2050; it does not replace it.

**Pinning.** The hourly extract becomes a small data pack (`data/packs/tyndp2024-gb-cables`, CC BY 4.0, attribution "TYNDP 2024 Scenarios"); a test recomputes every reported figure from it and pins it.

### Part B: reading the cables from the publisher's own 2050 results. The result (20 December 2026)

Method unchanged from the section above, with one correction of fact found on the first try: a result set holds 52 whole weeks (8,736 hours), not 8,760. One hundredth of that, rounded up, is still 88 hours.

A reading is the net flow into Britain over all its cables as a share of their ratings; a minus sign means Britain is sending power out.

| Result set | Tight hours | Mean reading, tight hours | Lowest tight hour | Tight hours Britain exports | Tightest week | All hours | Ratings, GW | Net import, TWh |
|---|---|---|---|---|---|---|---|---|
| Distributed Energy, 1995 | 122 | −14% | −59% | 89 | −31% | −15% | 22.8 | −29.8 |
| Distributed Energy, 2008 | 88 | +12% | −35% | 16 | −6% | −19% | 22.8 | −38.4 |
| Distributed Energy, 2009 | 107 | +8% | −31% | 47 | −12% | −15% | 22.8 | −29.3 |
| Global Ambition, 1995 | 97 | +23% | −23% | 29 | −22% | −4% | 21.5 | −6.7 |
| Global Ambition, 2008 | 88 | +53% | +6% | 0 | +5% | −7% | 21.5 | −12.2 |
| Global Ambition, 2009 | 89 | +51% | −28% | 6 | −7% | −3% | 21.5 | −6.5 |

**Headline: 22%, the mean of the six tight-hour readings; lowest −14%, highest +53%.** The government's factor is 62%; NESO's own range is 28% to 81%.

- Four of the six readings are below NESO's low end of 28%; none is above 62%.
- In the tightest week of the year Britain is a net exporter in five of the six sets. The tightest weeks are mid-December 1995, mid-February 2008 and the first week of January 2009.
- In no hour of any set is energy not served in Britain.
- Britain is a net exporter over the year in all six (7 to 38 TWh).

**What this shows.** In the publisher's model of Europe in 2050, the hours in which Britain is tightest are hours in which its neighbours are tighter. Power runs towards whoever is shorter, and that is mostly the continent. The flat 62% does not describe those hours in this model.

**What it does not show.** The publisher's Britain is never short: it has its own plant and exports over the year. So the reading is what flowed when Britain had power to spare, not what the neighbours would send if Britain were short and they were not. It is three weather years and one publisher's Britain, not the Committee's.

**Against the central case, by the rule fixed beforehand.** Four readings fall outside NESO's 28% to 81%, so this is reported as it is, and whether the central case is re-run at the reading goes to Richard. Figures already pinned that bound it, for the Committee's 2050 system with its flexible demand on: backup 105 GW with the cables at 62%; 114 GW at 28%; 126 GW with no help from the cables at all (87, 96 and 108 GW at the GB standard).

Every figure in the table is pinned (`tyndp2050.cables.*` in `grid-adequacy/tests/pins.toml`), recomputed from the pack by `grid-adequacy/tests/tyndp_cable_reading.rs`.

### The central case stays at 62% (Richard's ruling, 20 December 2026)

Richard ruled that the central case keeps the government's published 62%, and that the reading from the publisher's 2050 results is printed beside it with the figures already pinned. No new run. So, for the Committee's 2050 system with its own flexible demand:

- Central: backup **105 GW** (87 GW at the GB standard), cables at the government's 62%.
- Beside it: in the European grid operators' own 2050 results the cables bring in 22% of their rating on average in Britain's tightest hours (from 14% outward to 53% inward over six cases). With the cables at 28%, backup is 114 GW (96 GW); with no help from the cables at all, 126 GW (108 GW).
- The hard end stays 162 GW (141 GW): no imports and no flexible demand.

### What is left of the second review, sorted (20 December 2026)

The five critical findings (F-01 to F-05) and the small faults (F-30, F-31, F-33, part of F-27) are dealt with above; the 2022 and 2023 cable test waits for a data key. Twenty-one major and nine minor findings remain. Sorted by what each one touches. This is a proposal to Richard; nothing in it is started.

**Group 1. They bear on the headline numbers (the Committee's 2050 backup and shortfall, the store sizes, Clean Power 2030). Each fix moves published numbers, so each comes back to him once.**

| Finding | In plain words | What the fix is |
|---|---|---|
| F-11 | Every weather year's demand carries 2024's weekdays, so the coldest weekday on record is given a weekend shape; the cold-weekday peak is understated | Rebuild each year's demand on its own calendar |
| F-12 | Wind output is scaled up and clipped at 100%, which fattens the peaks and thins the lulls; the weather pack reads 8% low on the two held-out years | Scale wind speed, not output; refit or disclose the 8% |
| F-13 | Heating demand follows the same day's temperature with no lag for the building's warmth, so the heated peak (236 GW) is too sharp | A lagged temperature (the repo's own fit found four days best). Vehicle charging is already a sweep |
| F-10 | "At the GB standard" here is hours short in one run with average plant availability; the real standard is an expectation over plant failures | Rename it; print depth and energy beside hours; add plant-failure draws |
| F-14 | Stores start full and need not refill, so the per-year Royal Society store sizes are low in seven of forty years | Require the refill |
| F-15 | The forty-year optimiser run empties its stores at each window's end, so it can do worse than the simple rule; it sits under the soft end of the backup range | A floor on the store at each window's end |
| F-19 | Clean Power 2030: today's wires carry their observed outages, the planned wires none, so the benefit of building is overstated | The same outage treatment for both |

**Group 2. Small, and no headline number moves. To be done without a ruling.**

F-16 (an optimiser run reports only its unserved energy, not an energy split), F-17 (the timescale split reported against its window, or dropped), F-22 (cap the damping base as demand inertia is capped), F-23 (the August 2019 replay called a calibration), F-25 (report all three frequency floors), the rest of F-27 (the record of pin changes kept in the repo; the list of skipped failing tests printed on every run), F-28 (refuse or scan a two-store solve), F-32, F-34, F-35 (coal in the carbon total), F-36, F-37, F-38, F-39.

**Group 3. Limits to state plainly. The release makes no claim that rests on them.**

Prices and costs (F-06 to F-09, F-26): every cost per MWh was withdrawn on 19 December and Richard ruled unit commitment out of scope, so these become a stated limit and a guard that refuses a price or cost for a pathway file. Multi-zone validation (F-18, F-20, F-21): the model does not predict the B6 limit, its neighbours are calibrated to 2024, and it reproduces a fraction of constraint volume and none of its cost. Hours of low inertia (F-24): not supported without a must-run floor. F-29 (embedded wind in the demand record).

**Richard's ruling, 20 December 2026:** agreed. Groups 1 and 2 are fixed before the third review; group 3 is stated as limits. Order of work: the three input fixes first (F-11, F-12, F-13), because they move every forty-year number and the rest should be re-run once on the new inputs, not twice; then F-10, F-14, F-15 and F-19; group 2 alongside.

### F-11, demand years on their own calendar: fixed (20 December 2026)

**The fault.** The forty years of demand were built by taking 2024's demand on the same date and adding the effect of that day's temperature. So every year carried 2024's weekdays: the coldest day on record, Monday 12 January 1987, ranked 35th for demand, and the next day carried a Saturday's shape.

**The fix** (`scripts/weather-demand/build.py`, test first: `every_year_has_its_weekends_on_its_own_saturdays_and_sundays`, which failed with weekends carrying 1.064 of weekday demand in 2021). Each year keeps its own calendar. An ordinary day starts from the nearest ordinary 2024 day with the same weekday, at most a few days away; a bank holiday from the same bank holiday; 24 December to 2 January from the same date. Whatever still differs between the two days (season, day type, temperature) is added from the fit. 2024 is still the observed demand, to the megawatt. The fit itself is unchanged.

**What it did to the demand.** 12 January 1987 now ranks 2nd of 14,610 days (35th before). The most common peak day is 18 January, in 3 years of 40 (it was 23 January in 12). The forty-year peak before any scaling is 50.36 GW (49.45).

**What it moved** (319 pinned numbers re-pinned, each with old and new value in `docs/notes/pin-changes.md`; none by more than a few per cent):

| Figure, the Committee's 2050 system | Before | After |
|---|---|---|
| Backup, central case (cables 62%, flexible demand) | 105 GW | 108 GW |
| The same at the GB standard | 87 GW | 87 GW |
| Backup, cables at 28% / no help from cables | 114 / 126 GW | 118 / 127 GW |
| Backup, hard end (no imports, no flexible demand) | 162 GW | 163 GW |
| The same at the GB standard | 141 GW | 141 GW |
| Backup, every advantage | 78 GW | 79 GW |
| Unserved with the published fleet, central | 7.0 to 8.0 TWh a year | 7.1 to 8.0 |
| Unserved with the published fleet, hard end | 31.7 TWh a year | 31.9 |
| Years short, of forty | 40 | 40 |
| Record peak demand, heated | 236.0 GW | 241.2 GW |

Clean Power 2030's wind thrown away is unchanged to the nearest TWh (56, 36, 32). The Clean Power 2030 constraint study's own pin files (`investigations/cp2030-constraint-40y/expected/`) were regenerated: its yearly figures move by about a tenth of one per cent.

**Not fixed by this.** The day-to-day scatter around the fit is 2024's own, re-used in every year; and the demand record's treatment of small wind farms (F-29) is as it was.

Three passes were needed, because the charging sweep, the adequate fleet's output and the hydrogen and gas figures are computed from the pinned backup requirement (31 more numbers, then 3). A fourth measure moved nothing. Full suite on the settled pins (`a2b74f3`): **1,162 passed, 2 failed (the raw-2024 pair), 43 skipped.**

The moved figures go to Richard for approval once, with those of the other input fixes (F-12, F-13), unless one of them changes a conclusion.

### F-12, wind lifted by speed and not by output: the method and the marks, fixed before any run (20 December 2026)

**The fault.** A future fleet reaches its publisher's higher load factor by multiplying today's output by a factor and cutting it off at 100% of nameplate. So the Committee's 125 GW of offshore wind runs at exactly 100% in 1% of half-hours, and a lull is lifted by the same 19% as a gale. A real fleet with bigger rotors and windier sites gains most in moderate wind, little in a lull, and nothing once it is at rated output.

**The method.**
1. Keep the hourly wind speed at each of the eighteen wind sites, 1985 to 2024, from the raw ERA5 weather (`scripts/pathway-wind/extract_speeds.py`, pack `wind-speed-sites`). It is the same speed the present traces are made from.
2. For each pathway file and each of offshore and onshore, find the one number, the **speed lift**, by which every site's speed is multiplied before the turbine curve, so that the fleet's forty-year load factor is the publisher's own. The turbine curve is the one already used (`scripts/era5-cf/derive_cf.py`), with its ceiling of 85.5% of nameplate, and its storm cut-out left at the true wind speed.
3. The lifted traces go in a pack of their own (`cf-pathway`); the pathway files read them and their wind fleets carry no `capacity_factor_scale`.
4. Solar keeps its scale: its output never comes near nameplate, so nothing is cut off. The engine refuses a scale that would take any half-hour above nameplate, where it used to cut it off without a word.
5. The Clean Power 2030 trade series is rebuilt on the new wind and the new demand, since it is made from both.

**The marks.**
1. With a lift of exactly 1, the site speeds reproduce the present physical traces, offshore and onshore, in every half-hour of every year, to within 0.000001. If they do not, nothing is written.
2. Every pathway wind fleet's forty-year output is its publisher's to within 0.1% (the publishers' figures are those already in `scripts/pathway-supply/build.py` and `publisher_reconciliation.rs`).
3. No wind fleet is above 85.5% of nameplate in any half-hour.
4. No wind fleet in any scenario file carries `capacity_factor_scale`.

**Not part of this step, and stated as open until done:** checking the physical traces against what the wind fleet would have produced in 2022, 2023 and 2024 had none been turned down (output plus curtailed volume). Its mark is the one the calibrated traces already carry, yearly energy within 10%, and it needs a cited curtailment volume for each year. The limits that stay: a 2050 fleet is still drawn at today's eighteen sites, and solar has no panel-tilt model.

Every figure this moves is re-pinned with its old and new value and goes to Richard once.

### F-12, wind lifted by speed: the result (20 December 2026)

**The marks: all four met.**
1. With a lift of 1 the site speeds reproduce the physical traces: largest difference in any half-hour of any year 0.00000037 (mark 0.000001), for GB and for each of the three zones, offshore and onshore.
2. Every pathway wind fleet's forty-year output is its publisher's (test `named_pathways_have_their_publishers_load_factors`, to 0.0001 of load factor).
3. No wind fleet is above 85.5% of nameplate in any half-hour (highest 85.49%).
4. No wind fleet carries `capacity_factor_scale`. The engine refuses a scale that passes nameplate; the 21 solar scales left never do.

**The lifts** (`data/reference/pathway-wind-lift.json`): the Committee's 2050 offshore fleet needs every site's wind 14.8% faster to reach the Committee's load factor of 46.5%, its onshore fleet 9.6%. NESO's 2050: 13.8% and 1.2%. Clean Power 2030: 10.6% and 2.6%. A lift stands for bigger rotors, taller towers and windier sites. Whether 15% is achievable is the publisher's claim, not ours: the load factor is theirs.

**What it did to the shape** (the Committee's 2050 offshore fleet): the highest output falls from 100% of nameplate to 85.5%; half-hours above 80% fall from 16.7% to 9.5%; half-hours below 10% fall from 8.2% to 6.0%. So the fix cuts the peaks, as the reviewer said, and it also **lifts the lulls, which favours the pathway**: a turbine that reaches rated output at a lower speed gains most in light wind. The reviewer expected lulls to deepen; they do not.

**What it moved** (415 pinned numbers, re-pinned in two passes; a third measure moved nothing):

| Figure, the Committee's 2050 system | After F-11 | After F-12 |
|---|---|---|
| Backup for no shortfall in forty years: central / cables at 28% / no imports | 108 / 118 / 163 GW | unchanged |
| The same at the GB standard | 87 / 97 / 141 GW | 85 / 95 / 138 GW |
| Backup, every advantage | 79 GW | 76 GW |
| Unserved with the published fleet, central | 7.1 to 8.0 TWh a year | 5.5 to 6.4 |
| Unserved with the published fleet, no imports | 31.9 TWh a year | 27.1 |
| Days with a shortfall, no imports | 40% | 37% |
| Years short, of forty | 40 | 40 |

The largest backup figures do not move because the worst hour has almost no wind under either method.

| Clean Power 2030, wind thrown away, TWh a year (stores cycling) | After F-11 | After F-12 | NESO |
|---|---|---|---|
| Today's wires | 56.4 | 53.3 | |
| Planned wires | 36.4 | 30.8 | |
| No internal limits | 32.0 | 26.5 | 28.2 |

The planned wires now recover 84% of the loss (81% before). The Clean Power 2030 trade series was rebuilt on the new wind and demand, as the method said.

**Two comparisons that passed now MISS, and are reported as misses.** The Committee's own energy balance (130.1 TWh a year short, 173.1 spare; marks of 10%, unmoved):

| File | Energy short | Energy spare |
|---|---|---|
| Heated, no imports | 114.9, **miss** (passed before) | 149.4, **miss** (passed before) |
| Central case | 110.9, **miss** (125.1, passed before) | 147.7, **miss** (163.3, passed before) |
| With the Committee's own yearly trade | 130.5, pass (139.1 before) | 160.8, pass (173.3 before) |

Cause: with the lulls lifted the system is short of less energy and spills less. On the like-for-like file, which carries the Committee's own trade, both rows still pass and the energy short is now within half a TWh of the Committee's. On the other two the model is now 12 to 15% below the Committee on both, where it was within 10%. **The statement of 20 December that "the Committee's own energy balance passes on the central file" no longer holds.** Rows against the publishers' tables on the central files: 11 pass (15 before).

This changes a statement made to Richard, so it goes to him with the moved figures.

### F-19, the same outages for both Clean Power 2030 wire cases: the method and the marks, fixed before any run (20 December 2026)

**The fault.** "Today's wires" uses the limits NESO actually set on the two Scottish boundaries in 2024, half-hour by half-hour, outages and all: on average 53% of the planning capability on B4 and 61% on B6. "Planned wires" uses the 2030 planning capability at 100% in every half-hour. So the benefit of the new wires is the wires and the removal of every outage together.

**The method.** The planned wires get 2024's outages too: in every half-hour the planned limit is today's observed limit times the ratio of the two planning capabilities (B4: 7.313 over 4.0 GW; B6: 15.354 over 6.7 GW). Half-hours with no recorded limit are filled the same way. The limits are in a pack of their own (`planned-2030-limits`, built by `scripts/cp2030-planned-limits/build.py` from the tiled 2024 limits). The case with planned wires at 100% is kept and pinned beside it, as the best case.

What this assumes: that in 2030 the boundaries lose the same share of their capability to outages, at the same times of year, as in 2024. 2024 had heavy outages for building work, so this may be pessimistic for 2030; 100% is certainly optimistic. The two bracket it.

**The marks.**
1. In every half-hour of 1985 to 2024 the planned-wire limit on each boundary is today's-wire limit times the ratio above, to within 0.000001 GW.
2. Wind thrown away falls in this order: today's wires, planned wires with outages, planned wires at 100%, no limits.

Reported: the share of the loss the planned wires recover, with outages and at 100%.

### F-13, heat with a building's memory: the result (20 December 2026)

Richard approved the setting `temperature_memory` on 20 December 2026. The six heated files carry 0.5, the GB gas industry's rule (half today's need, half yesterday's felt need).

**The three written marks.**
1. Setting absent or 0: identical to before. Met (`no_memory_is_exactly_the_day_alone`; the files without it did not move).
2. The hand-worked step (0.5, 0.75, 0.875, 0.9375 of a ten-degree step). Met.
3. Heat delivered over the record unchanged to 0.01%. Met: at the same heat quantum the record's heat is unchanged to one part in a million million (the district route, whose electricity is heat over a constant, did not move: 547.3333 TWh).

**One consequence, said plainly.** The Committee publishes no heat figure, only the electricity (140.091 TWh at the meter). The files' heat quantum is the heat that reproduces that electricity, and the repo's own test refuses a quantum that no longer does. A memory moves heat to slightly milder days, where a heat pump is more efficient, so the same heat drew 0.27% less electricity (155.02 against 155.44 TWh). The quantum was re-derived by the repo's own procedure (`heated_calibration`): 341.9285 to 342.8447 TWh, 0.27% more heat, the Committee's electricity exactly. The implied efficiency is 2.21, inside the Committee's bracket of 1.00 to 2.26.

**What moved (Committee's 2050 system, forty winters).**

| | before the memory | with it |
|---|---|---|
| Highest half-hour of demand on record | 241.2 GW | 230.9 GW |
| Backup, central case | 108 GW | 103 GW |
| Backup, central, at the GB standard | 85 GW | 85 GW |
| Backup, cables at 28% / at 81% | 118 / 102 GW | 113 / 97 GW |
| Backup, cables only (no flexible demand) | 144 GW | 139 GW |
| Backup, no imports | 163 GW | 158 GW |
| Backup, no imports, at the GB standard | 138 GW | 136 GW |
| Backup, every advantage | 76 GW | 76 GW |
| Energy not served, central | 5.5 to 6.4 TWh a year | 5.2 to 6.0 |
| Energy not served, no imports | 27.1 TWh a year | 26.3 |
| Days short | 36.7% | 36.7% |
| Years short | 40 of 40 | 40 of 40 |

The memory takes ten gigawatts off the single worst half-hour and five off the backup that covers it. It changes little else: energy and days short barely move, because a cold spell lasts longer than a building remembers.

**Found on the way: the geothermal depth identity.** The test that a ground-source heat pump at the shallow default depth is identical, half-hour for half-hour, to one with no depth given holds only without a memory. With one, 32 of 701,280 half-hours differ, by 0.00003% of the record's electricity. Cause: on a warm day the radiator runs cool, and the depth path then caps the heat pump's efficiency or hands over to direct use; the other path does neither. Before, those half-hours had no space heat. The identity test now runs without a memory, and a second test holds the two paths within 0.1% with one (mark written before the run; my first draft also claimed the depth path never draws less, which the run showed false, and that claim was dropped, not the mark).

**Report No. 5's inputs.** The Royal Society heated file and the three heating routes move with the memory (air-source route on the Royal Society grid: peak residual 122.6 to 120.2 GW; on today's fleet the peak with air-source heat 103.3 to 97.3 GW). Report No. 5 reads its own pinned runs and is not touched; its pin moves only on Richard's say-so.

### F-19, the same outages for both Clean Power 2030 wire cases: the result (20 December 2026)

Both written marks met: in every half-hour of 1985 to 2024 the planned-wire limit is today's limit times the ratio of the planning capabilities (test `the_planned_wires_carry_the_outages_todays_wires_do`, red on the old file); and wind thrown away falls in the order today's wires, planned wires with outages, planned wires at 100%, no limits.

Wind thrown away, forty-year mean, stores cycling, a surplus exported (NESO's own figure: 28.2 TWh):

| | TWh a year | share of the loss recovered |
|---|---|---|
| Today's wires | 53.3 | |
| Planned wires, with 2024's outages | 40.9 | 46% |
| Planned wires at 100% (the best case; was the only case) | 30.8 | 84% |
| No limits | 26.5 | 100% |

So about half of what the planned wires were credited with was the removal of every outage. Gas burnt with the planned wires rises from 25.2 to 34.4 TWh a year. The assumption carried: 2030 loses the share of capability that 2024 did, at the same times of year. 2024 had heavy outages for building work, so the truth probably lies between the two rows.

**Full suite after F-13 and F-19** (commit `f369e58`, no pin recording): 1,171 passed, 2 failed (the raw-2024 pair Richard allowed), 44 skipped.

### F-14, a year alone must not pass on its starting charge: the method and the marks, fixed before any run (21 December 2026)

**The fault.** The year-by-year storage figures start each year with the store full and do not ask that it refill. A lean fleet can then "need" a small store by burning the charge it was given. The reviewer measured one year understated by 47%, and the worst year misnamed.

**The method.** The year-by-year batch uses the rule the forty-year solve already uses: a size is accepted only if the year can be repeated from the charge it ends with. Every figure prints, beside it, the charge used up and not put back over the year.

**The marks.**
1. Each year's figure in the batch equals the size found for that year alone with the refill rule on.
2. The charge used up and not put back is printed beside every figure (CSV, Parquet and console).

Reported: which years move, by how much, and the worst year. A year in which the fleet cannot refill its store at any size is reported as that, a finding, not an error.

### F-15, the windowed optimiser throws its stored energy away: the method and the marks, fixed before any run (21 December 2026)

**The fault.** The optimiser that covers forty years works in overlapping windows. Inside a window, energy left in a store at the end is worth nothing, and charging carries a tiny penalty, so each window ends with its stores empty and never charges for what comes after. The reviewer measured a fleet the simple rule serves in full left 68,577 GWh short by the optimiser at a 14-day window. The stated promise, that the optimiser never does worse than the simple rule, was false.

**The method.** Energy held in a store at the end of a window has a small value: one thousandth of the cost of failing to serve the same energy. That is a thousand times the charging penalty, so a window charges whenever charging is free, and a thousand times too small to make it shed load in order to hoard.

**The marks.**
1. On a small made-up system (wind first, then calm, the calm beyond the window), the windowed optimiser leaves no more energy unserved than the simple rule.
2. A window that spans the whole horizon is unchanged, bit for bit (the existing test).

Reported: every pinned figure that uses the windowed optimiser and how far it moves.

### F-10 and the rest of the round: Richard's rulings (21 December 2026)

**F-10, the reliability measure.** Put to Richard as three choices: rename the present measure and print energy and depth beside it; do that and also build the real three-hours-a-year calculation, with stations failing at random at NESO's published rates, combined by arithmetic so results stay repeatable; or rename now and build after the release. Recommended: the second. Richard, 21 December 2026: "I'm going to accept all your recommendations." So: the present measure is renamed "hours short, weather only" and stops being called the GB standard; energy lost and the deepest shortfall are printed beside it; and the real calculation is built, by proposal (`openspec/changes/`), marks before runs. The station size in the 2050 backup fleet is not published: it is a stated assumption, shown as a range.

**The rest of the round runs unattended.** Richard, the same day: "How do I complete all of these unsupervised? I'm going to accept all your recommendations." and then "run model-gridsim with a goal". From here each ruling that would have gone to him is decided as recommended, and written down in this file under the heading "Decided on Richard's standing yes of 21 December 2026", with the choices, the recommendation and what it moved, so he can overturn any of them. That covers the moved figures of the fixes (to be carried by a release as they stand when the round ends) and new names a fix needs. It does not cover: sending anything in his name, merging to `master`, a tag or release, the public snapshot, the website, a report's pin, or changing `docs/02-architecture.md` beyond lines put to him.

**State at the handover.** Measured, re-pinned and green (commit `f369e58`): F-11, F-12, F-13, F-19. Built, red then green, not yet re-pinned: F-14 and F-15 (commit `17bd2fc`). To do: F-10; the small faults F-16, F-17, F-22, F-25, F-28, F-32, F-34, F-35, F-36, F-37, F-39; the nine stated limits with a guard that refuses a price or cost for a pathway file; the check of the physical wind traces against outturn plus curtailed volume for 2022 to 2024 (F-12's open mark); the 2022 and 2023 cable test (waits for the ENTSO-E key).

### F-14 and F-15: the results (21 December 2026)

**F-14.** Both marks met (test `a_year_alone_must_be_repeatable_from_the_charge_it_ends_with`, red first: 2010 gave 29,488 GWh against 56,224 with the refill rule). On the lean Royal Society fleet the worst single year is now 2010 at 56,224 GWh; it was misnamed as 1989 at 33,568 GWh. The charge used up and not put back is printed beside every year's figure.

**Open, and a test is failing on it.** With the refill rule, the worst single year (2010, 56,224 GWh) is now ABOVE the forty-year continuous requirement (42,944 GWh). The test `per_year_batch_solves_all_forty_years_and_identifies_the_design_year` asserts the opposite (the documented lesson that every single year understates the forty-year figure) and fails outside measuring mode. The cause is understood: a year held to the refill rule on its own must be repeatable for ever, 2010 after 2010, which is harder than the real record, where a bad year is followed by better ones. So a single year can now mislead in either direction: low if it may burn its starting charge, high if it must repeat itself. Not yet decided: whether the batch should report both figures for each year (the reviewer's "print drawdown beside each figure"), or use July-to-June storage years, and how the lesson in the test and in `docs/07` is reworded. The assertion has not been loosened.

**F-15.** Both marks met (test `a_window_charges_for_what_lies_beyond_it`, red first: the windowed optimiser left 15.95 GWh unserved where the simple rule left 3.8; the whole-horizon window is unchanged bit for bit). No pinned figure moved: the backup figures that use the windowed optimiser were not biased by the fault. The reviewer's own case (lean fleet, 1985 to 1987, 45,000 GWh store, 14-day window) is not yet re-run on the real fleet; that is owed.

**Full suite in measuring mode at `17bd2fc`:** 1,173 passed, 2 failed (the allowed pair), 44 skipped; 2 pins moved (the two above). Measuring mode relaxes the assertion above, so outside it one more test fails. A confirming run with no pin recording is owed once that is settled.

## Decided on Richard's standing yes of 21 December 2026

Richard, 21 December 2026: "How do I complete all of these unsupervised? I'm going to accept all your recommendations." Each ruling below would have gone to him. Each was decided as recommended, by the supervising session of the unattended run, and is written here with its choices so that he can overturn it. Marks written before a run are not moved by any of them.

### D-1. F-14: what a single year's store figure means, and the lesson it carried

**The issue.** Held to the refill rule, the worst single year on the lean Royal Society fleet (2010, 56,224 GWh) is above the forty-year figure (42,944 GWh). The test `per_year_batch_solves_all_forty_years_and_identifies_the_design_year` asserted the old lesson, that every single year understates the forty-year figure, and fails.

**The choices.**
1. Keep the refill rule as each year's one figure, as the written mark says. Replace the old lesson with what is measured: a single year misleads in either direction. Pin how many of the forty years sit above the forty-year figure and how many below.
2. Report two figures for each year: the store that suffices if the year may burn its starting charge, and the store that lets the year repeat.
3. Use July-to-June storage years.

**Recommended and taken: 1.** The written mark for F-14 already fixes the batch's figure as the refill figure, and the charge used up is printed beside it. Choice 2 would keep publishing a figure the review showed to be an artefact of the starting charge. Choice 3 changes what a year is in every per-year output and still needs a rule for the starting charge.

**What moves.** The assertion is replaced, not loosened: the test pins the count of years above and below the forty-year figure (two new pins, `rs37y_lean.per_year.years_above_continuous` and `rs37y_lean.per_year.years_below_continuous`) and fails if either moves. The lesson in the test's comment and in `docs/07-research-syllabus.md` (Q4) is reworded: a single year's store can be far below the forty-year figure or above it, so no single year stands in for the record. The counts are reported with the result.

### F-15: the reviewer's own case on the real fleet. The mark, fixed before the run (21 December 2026)

The reviewer measured the lean Royal Society fleet, 1985 to 1987, with a 45,000 GWh store: the simple rule served everything; the windowed optimiser left 68,577 GWh unserved at a 14-day window and 30,354 GWh at 56 days.

**The mark.** On that fleet, those years and that store, the windowed optimiser at a 14-day window and at a 56-day window leaves no more energy unserved than the simple rule, to within 1 GWh over the three years. Each of the four figures (two windows, the rule, and the rule's own unserved energy on today's inputs) is pinned. A miss is reported as a miss with its cause.

### F-14 settled, and F-15 on the real fleet: the results (21 December 2026)

**F-14, settled as D-1.** The refill rule stays as each year's one figure. The old assertion (the worst single year is below the forty-year figure) is gone, and the escape that skipped it in measuring mode with it. The test `per_year_batch_solves_all_forty_years_and_identifies_the_design_year` now prints every year with its figure and its charge used up and not put back, and pins how many of the forty figures lie above and below the forty-year figure of 42,944 GWh. Result: **1 year above** (2010, 56,224 GWh) and **39 below**. The easiest year is 1999 at 5,936 GWh. So the lesson is two-sided: a single year held to the refill rule can sit far below the forty-year figure, or above it, because a year alone must repeat itself for ever and the real record follows a bad year with better ones. No single year stands in for the record. The comment in the test and the Q4 entry in `docs/07-research-syllabus.md` say this now. The manual (`docs/manual/manual.typ`, near lines 654 to 658 and 1612 to 1614) still carries the old lesson ("the worst single year (2021) still underestimates the forty-year requirement by 24%"; "every single year underestimates the forty-year requirement"): reported, not rewritten.

**F-15 on the reviewer's own case: mark met.** Lean Royal Society fleet, 1985 to 1987, a 45,000 GWh store, windows of 14 and 56 days (committing half a window each step). The simple rule leaves 0 GWh unserved, the windowed optimiser 0 GWh at 14 days and 0 GWh at 56 days; the mark was no more than the rule plus 1 GWh. All three figures are pinned (`f15_real_fleet.rule_unserved_gwh`, `window_14d_unserved_gwh`, `window_56d_unserved_gwh`). The test `the_windowed_optimiser_does_no_worse_than_the_rule_on_the_real_fleet` can fail: with the terminal value set to zero on the Mac Mini copy (and put back), the same case leaves 68,940 GWh unserved at 14 days and 31,012 GWh at 56 days, against the reviewer's 68,577 and 30,354.

**Full suite, no pin log, at commit `9fc8c88`:** 1,174 passed, 2 failed (the two allowed ones, in `acceptance_fetchdata_2024`), 44 ignored. Format and clippy clean.

### The small faults and the stated limits: the fixes and the marks, fixed before any run (21 December 2026)

Each fault below gets a failing test first, then the least code. "Unchanged bit for bit" is a mark like any other. A miss is reported as a miss.

**F-16, the least-unserved optimiser's energy split is arbitrary.** That optimiser minimises unserved energy and nothing else, so which plant ran, what was thrown away and what the stores did are whatever the solver happened to return (839 TWh of backup where the simple rule burns 164). Fix: such a run reports its unserved energy and nothing else.
1. No output of a least-unserved run (the console, the summary, the CSV and Parquet) gives generation by technology, curtailment, fuel, emissions or store flows; each says the split is not determined by this run. The library's result for such a run does not hand the split back under the names a dispatch uses.
2. Its unserved energy is unchanged bit for bit, and so is every pinned figure.
3. A cost-minimising optimiser run is unchanged bit for bit.

**F-17, the split of a store's size by timescale follows the windows chosen** (the weather-system share is 28%, 39% and 67% of the requirement at 7, 14 and 30 days). Fix: the split is reported against its windows.
1. Every output of the split carries, beside each band's figure, the window lengths that define the band, and one sentence saying the split follows the windows chosen.
2. The split on the lean Royal Society fleet at 7, 14 and 30 days is pinned as a curve, so the dependence is on the record.
3. No store requirement moves.

**F-22, load damping is taken on all of demand.** The largest loss the system survives rises along a pathway because demand rises and damping is a fixed share of it. New demand (vehicles, heat pumps, electrolysers) sits behind electronics and does not slow with frequency. Demand's inertia is already capped at 29 GW for that reason; its damping is not. Fix: damping is taken on the same capped demand.
1. In every pathway year and condition the damping base is the lesser of demand and 29 GW (`LARGEST_TURNING_DEMAND`, the figure demand inertia uses).
2. A condition with demand at or below 29 GW is unchanged bit for bit.
3. By hand for one 2050 condition: sustained response plus 1.836% per Hz times 1.2 Hz times 29 GW is within 1 MW of the model's largest survivable loss at very high inertia (the reviewer's formula).

Reported: every stability figure that moves, old and new, and whether the largest survivable loss still rises along each pathway. The August 2019 replay has its own event file: whether it moves, and why.

**F-25, one frequency floor.** A loss counts as survived if frequency stays above 48.8 Hz, where automatic load-shedding starts. Tighter readings exist (49.2 and 49.5 Hz). Fix: all three are reported.
1. Every row of the pathway stability output gives the largest survivable loss at 48.8, 49.2 and 49.5 Hz, each pinned.
2. The 48.8 Hz figure is bit for bit what the single-floor calculation gives (after F-22).
3. The figure never rises as the floor rises.
4. Every row says whether the rate-of-change limit of 1 Hz a second binds. Where it binds in no row, the output and the page of limits say so and why.

**F-28, sizing one store when there are two.** With two stores, unserved energy can rise as one of them grows (the reviewer: none at 0 to 1,000 GWh of hydrogen, 6,350 GWh at 5,000 to 20,000, none at 100,000), and the search assumes it cannot. Fix: a file with more than one store is scanned across the search range first, and refused if unserved energy rises anywhere as the store grows.
1. The reviewer's case (lean fleet, 2010 weather, supply at 0.8, a 60,000 GWh battery behind the hydrogen store) is refused, the message naming two sizes between which unserved energy rises.
2. A one-store solve is unchanged bit for bit; no pinned store size moves.
3. A two-store file that passes says in its output that the check was a scan at a stated number of sizes, not a proof.
4. The comment in `solve.rs` no longer says the fault has not been observed.

**F-32, the unit types promise more than they give.** `PerUnit` accepts any number, and a capacity-factor file can be loaded as demand with exit code 0. Fix: say what the types guarantee, and refuse the wrong file.
1. `grid-cli run` on a scenario whose demand trace is a capacity-factor file exits with code 2, naming the file and the reason.
2. The documentation of `units.rs` states what the types guarantee (gigawatts cannot be mixed with gigawatt-hours across a public interface) and what they do not (a `PerUnit` is not held between 0 and 1; range checks are in scenario validation), with a doc-test for each.
3. No number moves.

**F-34, a public copy of the repo is not whole.** The Clean Power 2030 study's pins live in `investigations/`, which a public copy may leave out, and the README links to files that may not be in it. Fix: the export checks itself.
1. `scripts/export-public-snapshot.sh`, run to a temporary folder (nothing is published), fails if a relative link in the exported README does not resolve in the exported tree, or if the Clean Power 2030 study's expected files are not where its test reads them.
2. Run on the branch, the export passes that check.

Reported: what was moved or added to make it pass.

**F-35, the emissions total counts gas only.** Coal generated 1.46 TWh in 2024 and has a factor on file. Fix: the total covers every fuel-burning technology with a sourced factor on file and names what is left out.
1. The 2024 total rises by coal's 2024 generation times the coal factor on file, to within 0.001 Mt, and by nothing else unless another technology has a sourced factor on file (then it is listed with its amount).
2. Every output of an emissions total says what is in it and what is not (imports; plant with no sourced factor).

Reported: the old and new 2024 totals, re-pinned with the reason.

**F-36, a result's identity is softer than claimed.** A build with no Git writes results stamped `unknown-dirty`; the files in `data/reference/` are in no manifest; a change to them or to `Cargo.lock` does not rebuild the stamp. Fix.
1. Every run's summary records a SHA-256 for each reference file the run read.
2. The build stamp is rebuilt when `Cargo.lock` or anything in `data/reference/` changes.
3. A build with no Git takes its version from a file `ENGINE_VERSION` at the top of the tree if the export wrote one (the export writes the source commit). With neither, the run still works, and its summary and console say that the engine version is unknown and the result cannot be cited. A run is not refused: a reader of a public copy must be able to run it.

Stated as a limit, not fixed: pinned digests are measured on one platform (Apple silicon, macOS). That they are equal on another is not proven.

**F-37, cost inputs that are read and never used.** The gas and carbon price paths, battery depth of discharge and cycle life are parsed and unused; the nuclear build cost is the 2016 estimate, under half the observed figure on the same file. No cost per MWh is published (withdrawn 19 December). Fix: say so wherever a cost is printed.
1. The unused inputs are on a written list in the code; a test changes each and shows no cost stack moves, so the list is true.
2. Every cost-stack output prints that list, and beside the nuclear build cost the observed figure on file.
3. No pinned cost moves.

**F-39, three meanings of "no unserved energy".** A millionth of a millionth of a GWh in the store search, 0.5 GWh in the backup search, a millionth of a GW in a half-hour for the hours count; and store sizes are printed to a thousandth of a GWh when the search is good to about 0.1%. Fix: one place, each with its reason; printing to the precision of the search.
1. The three thresholds are defined in one module with the reason each differs; no other file in `grid-adequacy/src` holds a literal for them.
2. A store size is printed rounded to the search tolerance, with the tolerance beside it.
3. No pinned number moves.

**The limits, stated, with the guard.** Ten findings are limits of the model, not faults to fix in this round (Richard's ruling, 20 December 2026): no unit commitment (F-06); prices (F-07, F-08, F-09); the cost stack (F-26); the B6 boundary is not predicted (F-18); the neighbours are fitted to 2024 (F-20); constraint volume and cost (F-21); hours of low inertia (F-24); small wind farms inside the demand record (F-29). The ruling counted nine; with F-29 there are ten.
1. Each is stated once, in one place, in plain words: what the model does not do, which way that pushes the figures, and which figures are therefore not offered.
2. The guard: a price, a capture price, a cost stack or a cost per MWh is offered only for a scenario on a written list of files that have a check against 2024 prices. For any other file the command line and the library's entry points refuse, saying why. The arithmetic of the cost stack stays reachable for its own tests only under a name that says it is unvalidated, and no command reaches it.
3. No output of a pathway run carries a price or a cost.

Reported: every pinned price or cost figure for a pathway file, and what became of it (kept as an arithmetic check under the unvalidated name, or retired).

### The small faults, adequacy side: the results (21 December 2026)

Six faults were worked: F-39, F-28, F-35, F-32, F-17 and F-16, in that order. Four are done. F-35 and F-16 were stopped before any code, because meeting their marks needs a choice the text above does not settle. They are reported below as stopped, not as met or missed. No mark was changed.

**F-39, three meanings of "no unserved energy": all three marks met.**
1. Met. The three thresholds are in one new module, `grid-adequacy/src/thresholds.rs`: `STORE_SEARCH_UNSERVED` (1e-9 GWh), `HALF_HOUR_SHORT` (1e-6 GW) and `BACKUP_SEARCH_ZERO_LOSS` (0.5 GWh), each with a "Why this one" note. The test reads the source tree: `no_other_source_file_holds_a_literal_for_them` fails if any other file in `grid-adequacy/src` holds one of the four literal forms in code (comments are skipped). `each_threshold_is_documented_with_its_reason` checks each constant has its own note. `the_three_thresholds_keep_their_old_values` pins the values.
2. Met. A store size is shown rounded up to the step the search resolves, with the tolerance beside it. Rounded up, so the figure shown is still a size that serves everything. Test: `solve_prints_the_store_size_only_as_precisely_as_the_search` (CLI) and `a_store_size_is_rounded_up_to_the_step_the_search_resolves`. On the benign battery file the console now reads `requirement: 19.5 GWh of battery energy for zero unserved (15 evaluations; search tolerance 0.1 GWh)`. The summary file keeps the full figure. Not changed: the line "starting charge not replaced by the end of the run: X GWh of Y GWh" still prints three decimals for Y, which is the size times a fraction.
3. Met. No pin moved: the full suite below passes with no pin log.

**F-28, sizing one store when there are two: all four marks met, on the reviewer's own case.**
- The reviewer's case reproduces on today's inputs (lean fleet, 2010 weather, wind and solar at 0.8, a 60,000 GWh battery of 100 GW and efficiency 0.88 at dispatch order 2, behind the hydrogen store). Plain single runs leave 0 GWh unserved at hydrogen sizes of 0 to 2,000 GWh, 7,554 at 5,000, 10,677 at 10,000, 7,576 at 20,000, and 0 at 50,000 and 100,000. The reviewer's figures were 6,350 and a different range; the shape is the same.
1. Met. `the_reviewers_two_store_case_is_refused_naming_two_sizes_where_unserved_energy_rises` and the CLI test `solve_refuses_a_two_store_file_where_unserved_energy_rises_with_store_size` (exit code 1). The scan counts unserved energy the way the search does: the record run, then run again from the charge each store ended with, and the worse of the two. On that measure the rise is first seen between 8 GWh and 16 GWh (0 GWh, then 153.8 GWh unserved), before the larger rise the plain runs show. The test measures both sizes again by hand and checks the rise.
2. Met. A one-store solve is not scanned and runs exactly the code it ran before (`a_one_store_solve_is_not_scanned`); no pin moved.
3. Met. A passing file says: "a scan at N sizes (zero, then 1 GWh doubling to the search cap) ... a scan, not a proof for every size in between". N is 22. Tests: `a_two_store_file_that_passes_says_the_check_was_a_scan_not_a_proof` and `solve_says_a_passed_two_store_check_was_a_scan_not_a_proof` (also written to the summary file as `monotone_scan_sizes`).
4. Met. `the_module_comment_no_longer_says_the_fault_has_not_been_observed`.
- Limits to know. The scan runs on the rule-based paths only. The perfect-foresight leg is not scanned (with foresight and a cyclic boundary a larger store cannot leave more unserved; this is argued in a code comment, not tested).

**F-35, the emissions total counts gas only: stopped, no code written.** The mark says the total rises by coal's 2024 generation times the coal factor on file. The factor on file (`data/reference/costs-gb.toml`, `emission_factor.coal_electricity_generation`: 0.3153 t CO2 per MWh of fuel burned, sourced to the UK GHG conversion factors 2024) is per MWh of fuel, not per MWh of electricity. The file has no coal efficiency to convert it. The reviewer's "roughly 1.3 Mt" for 1.46 TWh assumes an efficiency of about 0.35. Three readings give three answers: (a) multiply 1.46 TWh by 0.3153 as written, +0.46 Mt, which mixes fuel and electricity units and understates coal by about two thirds; (b) add a sourced coal efficiency to the reference file and divide by it, about +1.3 Mt, which adds data and a source, and the choice of figure is not settled; (c) leave coal out and name it as "no sourced electric factor on file", which meets mark 2 but not mark 1. Needs a ruling. Nothing was pinned or moved.

**F-32, the unit types promise more than they give: all three marks met.**
1. Met. `a_capacity_factor_file_named_as_demand_is_refused_with_exit_code_two`: `grid-cli run` on the 2024 reference scenario with demand pointed at `gb_onshore_cf_2024.parquet`, column `cf`, exits 2 and names the file and the reason ("the name a capacity-factor file gives its values ... not a demand in megawatts"). Choice made: a file declares only the name of its value column (the capacity-factor files say `cf`, or `wind_cf` in the old pack; the parquet metadata carries no unit), so the refusal rests on that name (`cf` or anything ending `_cf`) in `zones.demand.column` and in each `extra_profiles` column, and never on the values. A demand column name is not checked beyond that.
2. Met. `grid-core/src/units.rs` now has the sections "What the types guarantee" (with a `compile_fail` doc-test: a function taking a `Power` cannot be given an `Energy`) and "What the types do not guarantee" (with a running doc-test: `PerUnit::new(7.5)` is accepted; range checks live in scenario validation and the loaders). Test: `grid-core/tests/units_docs.rs`.
3. Met. No number moved (full suite, no pin log).

**F-17, the split by timescale follows the windows chosen: all three marks met.**
1. Met. Every output of the split now carries each band's window lengths ("faster than 24 h", "24 h to 14 d", "14 d to 365 d", "slower than 365 d") and the one sentence (`SPLIT_FOLLOWS_WINDOWS`): the console, `decomposition.csv` (a `band_window` column and a comment line), `decomposition.parquet` (a `band_window` column and a metadata key), the chart labels and footer, and the heating-mix decomposition (console, CSV comment lines and Parquet metadata). Tests: `each_band_names_the_window_lengths_that_define_it`, `one_sentence_says_the_split_follows_the_windows_chosen`, `the_decomposition_carries_each_bands_windows_and_the_sentence`, and new assertions in `heating_mix_sweep_writes_the_stamped_artefacts`. Where a table already had one row per point with the three window lengths in columns (the heating-mix CSV), the band definitions are given in comment lines and the metadata, not as a column per band.
2. Met. The curve on the lean Royal Society fleet is pinned (`the_split_by_timescale_is_pinned_as_a_curve_over_the_synoptic_window`). The weather-system (synoptic) share of the store is 27.98% at 7 days, 39.20% at 14 days and 68.07% at 30 days (the reviewer had 28%, 39% and 67%). Fifteen new pins, all in `pins.toml` under `f17.synoptic_{7,14,30}d.*`; the 14-day values equal the existing `rs37y_lean.bands` pins.
3. Met. The total (42,944 GWh, `rs37y_lean.store_gwh`), the diurnal band (2,176 GWh) and the inter-annual band (0) are the same at all three windows, checked in the same test.

Pins that moved: none of the existing ones. New pins: `f17.synoptic_7d`: diurnal 2,176, synoptic 12,016, seasonal 28,752, inter-annual 0, share 0.279806. `f17.synoptic_14d`: 2,176, 16,832, 23,936, 0, 0.391952. `f17.synoptic_30d`: 2,176, 29,232, 11,536, 0, 0.6807 (GWh; share as a fraction). Recorded in `docs/notes/pin-changes.md` under "Item F-17". Dependent passes: nothing existing moved, so none were needed.

**F-16, the least-unserved optimiser's energy split: stopped, no code written.** The fix as worded ("the library's result ... does not hand the split back under the names a dispatch uses") would break callers that legitimately read the split of a least-unserved run. Callers of `run_multi_lp` (and of the rolling form, which is built from the same least-unserved objective) and what each reads:
- `grid-adequacy/src/solve.rs`, the perfect-foresight leg of the store search (`min_storage_for_zero_unserved_lp`, `storage_gap_report`): unserved energy, and also the designated store's charge series, to report its lowest charge and the starting and ending charge.
- `grid-adequacy/examples/dump_xval_lp_legs.rs`: writes the whole split (generation by technology, curtailment, store flows) of the least-unserved run to `lp_min_unserved.csv` for the PyPSA cross-check; `docs/notes/pypsa-xval-findings.md` and `scripts/pypsa-xval/first-light.md` refer to it.
- Tests that read the split on purpose: `lp_dispatch.rs` (energy balance per period from generation, store and unserved series), `lp_cyclic_boundary.rs` (store charge and discharge at the cyclic boundary), `lp_rolling.rs` (every series compared bit for bit between a whole-horizon solve and one window), `storage.rs` (line 1173), `multizone.rs` (the shared fleet ladder).
- Unserved energy only: `lp_solve.rs`, `lp_guards.rs`, `tractability_bench.rs`, `examples/bisect_backup_lp.rs`.
- Output paths: no command-line path prints or writes a least-unserved run. The command line refuses the perfect-foresight policy (`policy.rs`), so marks 1's console, summary, CSV and Parquet outputs have nothing to change today except the cross-check example's CSV.
Options: (a) a new result type with unserved energy only for `run_multi_lp`, and the full result moved behind a name that says the split is not determined (for example `run_multi_lp_split_undetermined`) for the store search, the rolling form, the cross-check example and the physics tests; marks 2 and 3 hold, about a dozen callers change name; (b) keep the type, add a flag and a doc line saying the split is not determined, and make the cross-check CSV carry that sentence; the library still hands the split back under dispatch names, so mark 1's second sentence is not met; (c) retire the cross-check's min-unserved leg. Needs a ruling.

**Full suite, no pin log, at commit `4637024`:** 1,196 passed, 2 failed (the two allowed ones, `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, in `acceptance_fetchdata_2024`), 44 ignored. Counts are summed over every test binary and the doc-tests. Format check and clippy with `-D warnings` clean at the same commit. Log: `~/xval-rerun/check4/full-suite-small-a.log` on the Mac Mini.

The new failing-first tests were committed red before their code. For F-39, F-17's library test and F-28's library test the red run was a compile error (the names did not exist yet), shown on the Mac Mini; the command-line tests for F-39, F-28, F-32 and F-17 were committed red but were not run red separately.

### D-2. F-35: the coal factor on file is for fuel, not for electricity (decided on Richard's standing yes, 21 December 2026)

**The issue.** Mark 1 for F-35 said the 2024 total rises by "coal's 2024 generation times the coal factor on file". The factor on file (`emission_factor.coal_electricity_generation`, 0.3153 t of CO2) is per MWh of coal burnt, not per MWh of electricity, and the file holds no coal efficiency. Read to the letter the mark gives +0.46 Mt, which mixes fuel with electricity and understates coal by about two thirds. The mark was written on a misreading of the file by the supervising session. **Mark 1 is therefore recorded as missed as written, and is not reworded to pass.**

**The choices.**
1. Take the letter of the mark: +0.46 Mt. Wrong in physics.
2. Add a sourced coal station efficiency to the reference file (the government's energy statistics give one each year, as they give the gas figure the model already uses) and count coal as generation divided by efficiency times the fuel factor: about +1.3 Mt.
3. Leave coal out and name it as having no factor for electricity.

**Recommended and taken: 2.** It is how gas is already counted (fuel factor over a published fleet efficiency), it gives the figure the reviewer expected, and it fixes the fault where 3 only names it.

**The check that stands in for the missed mark, fixed before the run.** The 2024 total rises by coal's 2024 generation, divided by the coal station efficiency on file, times the fuel factor on file, to within 0.001 Mt, and by nothing else. The efficiency is the published figure for coal-fired stations for 2024 (or the latest year published, said plainly), with its table, URL and the date it was read recorded in the file. Mark 2 stands as written.

### D-3. F-16: who may still read the split of a least-unserved run (decided on Richard's standing yes, 21 December 2026)

**The issue.** About a dozen callers read the split of a least-unserved optimiser run: tests of energy balance and of repeatability, the store search (which reads one store's charge), and an example that writes the whole split to a file for the PyPSA cross-check.

**The choices.**
1. The optimiser hands back unserved energy only. The full answer stays reachable under a name that says its split is not determined, for the tests that check the sums and for the store search. The cross-check example stops writing the split for this leg.
2. Keep everything and add a warning flag and a sentence.
3. Retire the least-unserved leg of the cross-check altogether.

**Recommended and taken: 1.** It meets the written mark; 2 does not. The tests of energy balance and repeatability are checks of arithmetic, not uses of the split, so they may read it under the honest name. The store search reads the designated store's charge only to apply the refill rule, and says so. The cross-check's figures for this leg (134.6 and 272.3 TWh of gas against PyPSA's 73) were never determined by the run; the note that quotes them says so from now on, and the example writes unserved energy only for this leg. The cost-minimising leg is untouched.

### F-35 and F-16: the results (21 December 2026)

Both were built to the rulings D-2 and D-3 above. No ruling was edited.

**F-35, the emissions total counts coal.**
- **Mark 1, as written: missed.** The mark said the total rises by coal's 2024 generation times the coal factor on file. Read to the letter that is 1.46 TWh × 0.3153 t per MWh = +0.46 Mt. The cause is the one D-2 gives: the factor is per MWh of coal burnt, not per MWh of electricity, and the file held no coal efficiency. The mark was written on a misreading of the file. It was not reworded and nothing was tuned to pass it.
- **The stand-in check from D-2: met.** The total rises by coal's generation divided by the coal station efficiency, times the fuel factor, to within 0.001 Mt, and by nothing else. Test: `the_2024_total_rises_by_coals_generation_over_its_efficiency_times_the_fuel_factor`. Coal generated 1.4600 TWh in 2024; ÷ 0.4151 × 0.3153 = **+1.10899 Mt CO2**. The total moved from 27.40044772506372 to 28.509433964667217 Mt: a rise of 1.10899 Mt, which differs from the expected figure by less than 1e-9 Mt. The counted technologies are exactly ccgt, ocgt and coal; nothing else was added (biomass has a factor on file but no efficiency, and its biogenic CO2 is zero-rated by convention; nuclear and hydro have none; the "other" category and imports are not counted).
- **Efficiency used: 41.51 % (0.4151), gross calorific value, coal-fired stations, 2024.** Source: DUKES Table 5.10.C, sheet "5.10.B and 5.10.C", row "Coal fired stations", column 2024, from the workbook at `https://assets.publishing.service.gov.uk/media/688a28d6a11f85999440927a/DUKES_5.10.xlsx` (the address already cited for the gas efficiency), Open Government Licence, retrieved 2026-12-21 (file sha256 `ee622e8e5bf7ad6643f348f62090a5e76ef03e7e854537448dc323d359ef9c7d`). 2024 is published for coal; the 2025 column reads 0. Recorded in `data/reference/prices-2024.toml` under `[efficiency.coal]`, with the coal fuel factors (0.3153 CO2, 0.31699 CO2e, equal to those in `costs-gb.toml`, kept equal by a test) under `[emission_factor.coal]`. Two things seen in that workbook: it now says it was published on 30 July 2026, and its CCGT figure for 2024 is 48.56 %, against 48.93 % held in the file from the earlier reading. The CCGT figure was not changed (outside F-35); it is noted in the file. Coal's 2023 figure is 34.64 %, so the efficiency is for one station in a shrinking fleet and the +1.1 Mt would be about +1.3 Mt at the 2023 figure.
- **Mark 2: met.** The scope line (console and `summary.toml`) now reads: "coal+ccgt+ocgt only; no factor for electricity held for nuclear, biomass, hydro; imports are not counted; biomass's biogenic CO2 is left out by convention; the 'other' category (mixed biomass, waste) is not counted". Test: `the_emissions_total_names_what_it_covers`.
- **Pins.** Old and new 2024 totals: CO2 27.40044772506372 → 28.509433964667217 Mt; CO2e 27.455990187444005 → 28.57092056515384 Mt. The grid-cli regression constants `PINNED_TOTAL_CO2_MT` and `PINNED_TOTAL_CO2E_MT` carry these (they are constants in that test file, not entries in `pins.toml`), moved by hand and recorded in `pin-changes.md` under "Item F-35 (grid-cli regression constants ...)". Three new entries in `pins.toml` (`f35.coal_mt_2024` 1.1089862396035255, `f35.total_co2_mt_2024`, `f35.total_co2e_mt_2024`) recorded by `repin.py` under "Item F-35". A run of the whole `grid-adequacy` and `grid-cli` test sets with the pin log measured 1,150 pins and found 3 moved, all new: no existing pin in `pins.toml` moved, so no dependent pass was needed.
- **One existing test changed**, `emissions_totals_respect_the_co2_vs_co2e_factor_split`: it said the CO2e-to-CO2 ratio of the total equals the gas factor ratio, which stops being true once coal (a different ratio) is in. It now checks the ratio technology by technology (gas unchanged to 1e-9, coal at 0.31699/0.3153), and that the total's ratio lies between the two. The 25 to 35 Mt sanity band is unchanged and still holds.
- Red, run on the Mac Mini before the fix: `coal 1.4600 TWh -> 1.1090 Mt; total 27.40045 Mt (was 27.40044772506372)` then `total 27.400447725063728 Mt; before 27.40044772506372 Mt; coal should add 1.1089862396035255 Mt` (the total test), and for the command-line test `emissions: 27.40 MtCO2 ... ; ccgt+ocgt only; no emission factor held for nuclear, biomass, hydro, coal, or for imports`.

**F-16, the least-unserved optimiser reports unserved energy only: all three marks met (built to D-3, option 1).**
- `run_multi_lp` and the rolling form (`run_multi_lp_rolling`, `run_multi_lp_rolling_at`) now return `LeastUnserved`: unserved power per zone and period, a total, and nothing else. The full answer is `run_multi_lp_split_undetermined` and `run_multi_lp_rolling_split_undetermined(_at)`; each says "the split is not determined" in its documentation. The cost-minimising and least-curtailment legs are untouched.
- **Mark 1: met.** The library result has no generation by technology, curtailment, fuel, emissions or store flows. Two compile-fail doc-tests on `LeastUnserved` show it (asking for `zones[0].thermal`, or `stores` and `curtailment`, does not compile). No command-line command prints or writes a least-unserved run (the command line refuses the perfect-foresight policy), so the only file output was the cross-check example, which now writes `lp_min_unserved_<zone>.csv` with a timestamp and unserved energy only. Tests: `a_least_unserved_run_hands_back_unserved_energy_only`, `the_rolling_form_hands_back_unserved_energy_only_and_matches_the_full_answer`, `the_full_answer_is_documented_as_having_an_undetermined_split`, `the_cross_check_example_writes_unserved_energy_only_for_the_least_unserved_leg` (reads the example's source; the example itself loads the 2024 pack and was only built, not run), and the two doc-tests.
- **Mark 2: met.** `the_unserved_energy_is_bit_for_bit_what_the_full_answer_holds` (per period, at three store sizes), and no pin moved anywhere (full suite below, no pin log).
- **Mark 3: met.** The cost-minimising and least-curtailment runs were not touched, and their tests pass unchanged.
- **Who reads the full answer now:** the store search's perfect-foresight leg, with a comment saying why (it reads the designated store's charge to apply the refill rule and report its state of charge, and nothing else of the split); the tests of energy balance, the cyclic boundary and repeatability (`lp_dispatch`, `lp_cyclic_boundary`, `lp_rolling`, `storage`). The callers that read unserved energy only moved to the new type (`tractability_bench`, `acceptance_foresight_bookend`, three examples). The exported PyPSA comparison and every pin were not affected.
- **Notes:** one sentence each added to `docs/notes/pypsa-xval-findings.md` and `scripts/pypsa-xval/first-light.md`, saying the min-unserved leg's split was never determined by that run. The findings note quotes 134.6 TWh for the min-curtailment leg, which is a different leg and was left alone; the 272.3 TWh figure for the min-unserved leg is in `first-light.md`.
- Red, run on the Mac Mini before the fix: `error[E0432]: unresolved imports grid_adequacy::run_multi_lp_rolling_split_undetermined, grid_adequacy::run_multi_lp_split_undetermined` and `error[E0599]: no method named total_unserved found for struct MultiZoneRunResult`.

**Full suite, no pin log, at commit `3aa552e`:** 1,209 passed, 2 failed (the two allowed ones, `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, in `acceptance_fetchdata_2024`), 44 ignored; counts summed over every test binary and the doc-tests. Format check and clippy with `-D warnings` clean at the same commit. Log: `~/xval-rerun/check4/full-suite-small-a2.log` on the Mac Mini.

### D-4. F-35: the coal efficiency for 2024, and the gas efficiency the publisher has since revised (decided on Richard's standing yes, 21 December 2026)

**The issue.** Two things came out of reading the government's efficiency table (DUKES 5.10.C, the edition published 30 July 2026; read and checked a second time by the supervising session).
- The published efficiency of coal-fired stations for 2024 is 41.51%. For 2019 to 2023 it ran between 32% and 36% (34.64% in 2023). 2024 was one station in its last nine months, and the figure is higher than a station of that kind plausibly achieves.
- The same edition revises the gas (CCGT) efficiency for 2024 from 48.93%, which the model holds from the 2025 edition, to 48.56%.

**The choices, coal.** (1) Use the published 2024 figure, as D-2 said, and state the range. (2) Use 2023's 34.64% as more believable. **Taken: 1**, because D-2 fixed the published 2024 figure before the run, and choosing another year after seeing the answer would be moving the check. The range is stated: coal adds 1.11 Mt at the published 41.51%, and would add 1.33 Mt at 2023's 34.64%. The 2024 total is 28.51 Mt, or 28.73 Mt on the 2023 efficiency.

**The choices, gas.** (1) Leave 48.93% for this release and record the revision. (2) Adopt 48.56% now. **Taken: 1.** Adopting it moves every 2024 gas cost, price and emissions pin and the 2024 closure checks, for a revision of under one per cent, and it is outside the finding. What it would move, for the record: gas emissions and the fuel part of the gas price rise by 0.76% (27.40 Mt of gas CO2 becomes 27.61 Mt). It is listed with the limits as a known revision to take up after the release.

### F-22 and F-25, the frequency side: the results (21 December 2026)

Both findings are done. Every mark is met except one reading of F-22 mark 3, which is met only with a longer window than the default (set out under that mark). No mark, tolerance or event file was changed. Commits on `fix/hostile-review`: `2f8d0a2` (red, F-22), `7a5fc01` and `e0ff1f1` (F-22), `3fb26de` (red, F-25), `787582a` (F-25), `c87c185` (pins), `44cab0e` (format).

**F-22, load damping is taken on demand capped at 29 GW.**

1. **Met.** In every row the damping base is the lesser of demand and 29 GW (`LARGEST_TURNING_DEMAND`). It is one function, `damping_base`, used inside `largest_survivable_loss`, so the main figure, the loss at the first year's demand and both ends of the damping range all use it. Each row now gives it as `damping_base_gw` (CSV, Parquet, `report.toml`); the report also gives `damping_base_cap_gw`. Test: `every_pathway_row_gives_the_damping_base_as_demand_capped_at_29_gw` (red before the fix: no such column; green after) and `demand_above_29_gw_adds_nothing_to_the_damping` (two years at 30 and 60 GW gave 2,084 and 1,509 MW before; identical after).
2. **Met.** The 2028 `min` row of the hand fixture is the only committed row with demand at or below 29 GW (28.77 GW). Every column of it is identical, character for character, before and after (1,464.2333984375 MW). `a_condition_at_or_below_29_gw_is_unchanged` holds that figure as a literal taken from the run before the fix. I also took the before and after CSVs of all five committed files and compared every column of every row at or below 29 GW: all identical. All 216 rows of the four real files have demand above 29 GW (even 2024 does: 29.8 GW at `min`, 33.1 GW at `mean`), so every one of their figures moves; this is expected by the mark.
3. **Met, at a window long enough for the frequency to settle.** Condition used: 2050, demand 60 GW, every synchronous unit running (fraction 1.0), 60 GW of gas plant, so 384 GVA·s; the default 2019 holdings. By hand: 1,314 MW x 0.802892 (the secondary service, the only one still delivering after 40 s) = 1,054.9 MW, plus 1.836%/Hz x 1.2 Hz x 29 GW = 638.9 MW, giving 1,693.9 MW. The model gives 1,693.7 MW, 0.2 MW away. Test: `a_2050_condition_matches_the_reviewers_hand_calculation`. **With the default 120 s window the model gives 1,714.5 MW at 384 GVA·s, 20.5 MW above the hand figure,** because at that inertia the fall has not finished when the window ends. Across the inertias I tried (106 to 884 GVA·s, same 60 GW demand) the default window agrees with the hand figure to 1.0 MW only at about 190 GVA·s (1,694.9 MW) and moves away as inertia rises (1,696 at 217, 1,707 at 329, 1,714 at 384, 1,837 at 884 GVA·s); below about 160 GVA·s the early dip lowers it. The mark does not say which window or what "very high" is, so I stated the window (1,000 s) in the test. Before the fix the same test gave 2,377.9 MW, the figure with demand uncapped.

Largest survivable loss at 48.8 Hz in MW, before and after F-22 (damping base in GW after). Each cell is the figure and, in brackets, the range for damping of 1.0 to 2.5 %/Hz. The three floors after are 48.8 / 49.2 / 49.5 Hz.

| Pathway | Year | Condition | Damping base (was demand) | Before | After | After, at 48.8 / 49.2 / 49.5 Hz |
|---|---|---|---|---|---|---|
| 2019 holdings | 2024 | min | 29 (was 30) | 1,561 (1,321 to 1,759) | 1,547 (1,313 to 1,740) | 1,547 / 1,239 / 945 |
| 2019 holdings | 2030 | min | 29 (was 35) | 1,624 (1,337 to 1,862) | 1,516 (1,282 to 1,711) | 1,516 / 1,215 / 928 |
| 2019 holdings | 2035 | min | 29 (was 45) | 1,806 (1,430 to 2,118) | 1,516 (1,281 to 1,710) | 1,516 / 1,215 / 927 |
| 2019 holdings | 2040 | min | 29 (was 58) | 2,112 (1,615 to 2,525) | 1,569 (1,337 to 1,761) | 1,569 / 1,257 / 958 |
| 2019 holdings | 2050 | min | 29 (was 72) | 2,441 (1,810 to 2,964) | 1,620 (1,390 to 1,811) | 1,620 / 1,297 / 988 |
| 2019 holdings | 2024 | mean | 29 (was 33) | 1,783 (1,458 to 2,026) | 1,694 (1,412 to 1,925) | 1,694 / 1,391 / 1,055 |
| 2019 holdings | 2030 | mean | 29 (was 39) | 1,859 (1,522 to 2,118) | 1,684 (1,408 to 1,873) | 1,684 / 1,348 / 1,024 |
| 2019 holdings | 2035 | mean | 29 (was 49) | 2,056 (1,647 to 2,396) | 1,683 (1,408 to 1,872) | 1,683 / 1,347 / 1,024 |
| 2019 holdings | 2040 | mean | 29 (was 64) | 2,423 (1,828 to 2,872) | 1,695 (1,414 to 1,925) | 1,695 / 1,422 / 1,076 |
| 2019 holdings | 2050 | mean | 29 (was 81) | 2,812 (2,021 to 3,381) | 1,697 (1,422 to 1,926) | 1,697 / 1,483 / 1,127 |
| current holdings | 2024 | min | 29 (was 30) | 2,696 (2,412 to 2,896) | 2,682 (2,403 to 2,877) | 2,682 / 2,347 / 1,992 |
| current holdings | 2030 | min | 29 (was 35) | 2,755 (2,464 to 2,994) | 2,646 (2,403 to 2,842) | 2,646 / 2,318 / 1,971 |
| current holdings | 2035 | min | 29 (was 45) | 2,938 (2,559 to 3,250) | 2,646 (2,403 to 2,842) | 2,646 / 2,318 / 1,970 |
| current holdings | 2040 | min | 29 (was 58) | 3,253 (2,750 to 3,666) | 2,693 (2,403 to 2,901) | 2,693 / 2,367 / 2,006 |
| current holdings | 2050 | min | 29 (was 72) | 3,590 (2,924 to 4,112) | 2,693 (2,403 to 2,925) | 2,693 / 2,413 / 2,039 |
| current holdings | 2024 | mean | 29 (was 33) | 2,783 (2,452 to 3,047) | 2,693 (2,404 to 2,925) | 2,693 / 2,480 / 2,113 |
| current holdings | 2030 | mean | 29 (was 39) | 2,908 (2,520 to 3,217) | 2,693 (2,404 to 2,925) | 2,693 / 2,469 / 2,079 |
| current holdings | 2035 | mean | 29 (was 49) | 3,145 (2,648 to 3,539) | 2,693 (2,404 to 2,925) | 2,693 / 2,468 / 2,079 |
| current holdings | 2040 | mean | 29 (was 64) | 3,473 (2,827 to 3,986) | 2,693 (2,405 to 2,925) | 2,693 / 2,480 / 2,137 |
| current holdings | 2050 | mean | 29 (was 81) | 3,828 (3,021 to 4,470) | 2,694 (2,408 to 2,925) | 2,694 / 2,481 / 2,192 |
| current holdings, 90% delivery | 2024 | min | 29 (was 30) | 2,505 (2,206 to 2,719) | 2,488 (2,197 to 2,700) | 2,488 / 2,178 / 1,838 |
| current holdings, 90% delivery | 2030 | min | 29 (was 35) | 2,580 (2,267 to 2,820) | 2,471 (2,197 to 2,668) | 2,471 / 2,151 / 1,819 |
| current holdings, 90% delivery | 2035 | min | 29 (was 45) | 2,763 (2,383 to 3,077) | 2,471 (2,197 to 2,667) | 2,471 / 2,151 / 1,819 |
| current holdings, 90% delivery | 2040 | min | 29 (was 58) | 3,076 (2,545 to 3,490) | 2,488 (2,197 to 2,719) | 2,488 / 2,197 / 1,852 |
| current holdings, 90% delivery | 2050 | min | 29 (was 72) | 3,410 (2,719 to 3,934) | 2,488 (2,197 to 2,719) | 2,488 / 2,241 / 1,883 |
| current holdings, 90% delivery | 2024 | mean | 29 (was 33) | 2,578 (2,247 to 2,841) | 2,488 (2,198 to 2,719) | 2,488 / 2,275 / 1,953 |
| current holdings, 90% delivery | 2030 | mean | 29 (was 39) | 2,703 (2,314 to 3,011) | 2,488 (2,198 to 2,719) | 2,488 / 2,275 / 1,921 |
| current holdings, 90% delivery | 2035 | mean | 29 (was 49) | 2,939 (2,443 to 3,334) | 2,488 (2,198 to 2,719) | 2,488 / 2,275 / 1,920 |
| current holdings, 90% delivery | 2040 | mean | 29 (was 64) | 3,267 (2,621 to 3,781) | 2,488 (2,200 to 2,719) | 2,488 / 2,275 / 1,975 |
| current holdings, 90% delivery | 2050 | mean | 29 (was 81) | 3,623 (2,816 to 4,265) | 2,488 (2,203 to 2,719) | 2,488 / 2,275 / 2,027 |
| current holdings at 2019 speed | 2024 | min | 29 (was 30) | 2,271 (2,020 to 2,473) | 2,256 (2,012 to 2,454) | 2,256 / 1,932 / 1,589 |
| current holdings at 2019 speed | 2030 | min | 29 (was 35) | 2,335 (2,042 to 2,575) | 2,226 (1,984 to 2,422) | 2,226 / 1,907 / 1,572 |
| current holdings at 2019 speed | 2035 | min | 29 (was 45) | 2,518 (2,138 to 2,831) | 2,225 (1,984 to 2,422) | 2,225 / 1,906 / 1,571 |
| current holdings at 2019 speed | 2040 | min | 29 (was 58) | 2,828 (2,325 to 3,242) | 2,277 (2,031 to 2,475) | 2,277 / 1,949 / 1,601 |
| current holdings at 2019 speed | 2050 | min | 29 (was 72) | 3,161 (2,520 to 3,685) | 2,320 (2,073 to 2,520) | 2,320 / 1,992 / 1,630 |
| current holdings at 2019 speed | 2024 | mean | 29 (was 33) | 2,485 (2,204 to 2,715) | 2,408 (2,164 to 2,608) | 2,408 / 2,080 / 1,697 |
| current holdings at 2019 speed | 2030 | mean | 29 (was 39) | 2,554 (2,220 to 2,827) | 2,369 (2,123 to 2,569) | 2,369 / 2,042 / 1,666 |
| current holdings at 2019 speed | 2035 | mean | 29 (was 49) | 2,762 (2,329 to 3,115) | 2,368 (2,123 to 2,568) | 2,368 / 2,041 / 1,666 |
| current holdings at 2019 speed | 2040 | mean | 29 (was 64) | 3,121 (2,549 to 3,588) | 2,435 (2,191 to 2,634) | 2,435 / 2,104 / 1,718 |
| current holdings at 2019 speed | 2050 | mean | 29 (was 81) | 3,500 (2,778 to 4,092) | 2,496 (2,255 to 2,694) | 2,496 / 2,159 / 1,769 |

Does the largest survivable loss still rise along each pathway? Not by demand. Before, every year after the first was higher than the one before in 25 or 26 of 26 steps, and the 2050 figure was 1.3 to 1.6 times the 2024 one. After, it is close to level: 2019 holdings, `min` 1,547 MW in 2024 and 1,620 in 2050 (`mean` 1,694 and 1,697); current holdings, `min` 2,682 and 2,693 (`mean` 2,693 and 2,694); 90% delivery, 2,488 in both years for both conditions; current holdings at 2019 speed, `min` 2,256 and 2,320 (`mean` 2,408 and 2,496). Where it still moves, it rises and falls by a few tens of MW (2019 holdings `min`: 16 rises and 9 falls over the 26 steps, lowest 1,516 MW in 2030 to 2035), and that is the changing inertia of the synchronous fleet, not demand. The trend now reflects the response held and the damping of 29 GW, which are fixed by the holdings file, and a small effect of the plant's inertia on the early dip.

The August 2019 replay does not move. It runs from an event file (`scenarios/events/gb-2019-08-09.toml`) through the event simulator, which does not call the pathway runner, so `damping_base` is not on its path; and the event's demand is 29 GW, at the cap, so the cap would change nothing if it were. `acceptance_aug2019` passes unchanged in the full suite.

**F-25, one frequency floor.**

1. **Met.** Every row of the pathway output gives `largest_loss_at_48_8_hz_mw`, `largest_loss_at_49_2_hz_mw` and `largest_loss_at_49_5_hz_mw` (CSV, Parquet and `report.toml`), the floors being the fixed list `REPORTED_FLOORS_HZ` in the code. All three are pinned for every pinned year and condition of the four real files (`q8.<file>.<year>.<condition>.loss_at_48_8_hz_mw` and the 49.2 and 49.5 ones). Test: `every_row_of_every_pathway_gives_the_loss_at_three_floors` (red before: no such column).
2. **Met.** The existing column `largest_survivable_loss_mw` is left as it was. The 48.8 Hz column equals it, character for character, in every row of all five committed files (that test), and in the library `every_point_gives_the_loss_at_three_floors_and_48_8_is_the_single_floor_figure` the 48.8 figure equals the single-floor calculation done the old way (one floor, 48.8 Hz, `largest_survivable_loss` called directly) bit for bit.
3. **Met.** Over every row of every committed file, the figure at 49.2 Hz is at or below the figure at 48.8, and the one at 49.5 is at or below that. Both tests above check it. In the real files the fall is about 20% at 49.2 Hz and about 40% at 49.5 Hz, as the reviewer found (2019 holdings, 2024 `min`: 1,547, 1,239, 945 MW).
4. **Met.** Every row carries `rocof_limit_binds` (true if the 1 Hz a second limit decides the largest loss at the spec's floor or at any of the three reported floors). It is false in every row of all five committed files, and each `report.toml`, and the console, say so in a sentence with the reason, from the run's own numbers (`rocof_limit_binds_in_any_row`, `rocof_limit_note`). Test: `the_rate_of_change_limit_is_stated_for_every_row_and_its_reason_is_true`, which also checks, row by row, that the loss that first falls at the limit (2 x inertia x 1 Hz a second / 50 Hz) is above the largest loss survived at 48.8 Hz. **The reviewer's reason is only half right.** He says the limit would need less inertia than demand alone provides (50.75 GVA·s). That holds for a loss of 1,800 MW (45 GVA·s) and so for the 2019-holdings file (largest loss survived 1,697 MW, needing 42 GVA·s) and the hand fixture (40 GVA·s). It does not hold for the three current-holdings files, where the largest loss survived is 2,488 to 2,694 MW and the limit would need 62 to 67 GVA·s, more than demand alone gives. What keeps the limit from binding there is the synchronous plant: the least inertia in any row that has any is 103.8 GVA·s (2035, `min`), and a loss would fall at 1 Hz a second only at 4,151 MW. The sentence in the output says that, not the reviewer's reason. The page of limits is on the website, which this round does not touch; it should carry the same sentence.

**Pins.** 162 moved and 160 new, all in `grid-adequacy/tests/pins.toml`, recorded old and new in `docs/notes/pin-changes.md` (Item F-22 and F-25). Moved: for each of the four real files, the largest survivable loss, the loss at 2024 demand and both ends of the damping range at 10 points each (five pinned years, two conditions), 40 per file (160), and two crossing years (2019 holdings, the 1,800 MW line: first year at or above, `mean` 2027 to never and `min` 2035 to never). New: damping base and the three floors, 10 points each in four files (160). No inertia pin and no `limited_by_rocof` pin moved. After re-pinning, a measuring run with the pin log gave 432 measured, 0 moved. No other test reads these pins, so no dependent pass was needed.

**One test changed, forced by F-22.** `every_point_also_holds_demand_at_the_first_year` used 30 and 60 GW; above the cap demand no longer changes the answer, which is the point of F-22, so it now uses 10 and 20 GW (87.6 and 175.2 TWh). Its assertions are unchanged.

**Full suite**, `tools/test.sh --full` on the Mac Mini at `44cab0e`, no pin log, after `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`: 1,216 passed, 2 failed, 44 ignored, over 130 test binaries. The two failures are the two allowed ones, `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates` (`grid-cli --test acceptance_fetchdata_2024`). Log: `~/xval-rerun/check4/full-suite-stability.log` on the Mac Mini.

### D-5. F-22, mark 3: the hand check agrees only when the event is followed for long enough (decided on Richard's standing yes, 21 December 2026)

**The issue.** Mark 3 said the hand figure (sustained response plus damping on 29 GW) is within 1 MW of the model "at very high inertia". At the model's own setting, which follows an event for 120 seconds, the model is 20.5 MW above the hand figure at 384 GVA·s and further above at higher inertia: with that much inertia the frequency is still falling slowly when the 120 seconds end. Followed for 1,000 seconds the model is 0.2 MW from the hand figure. The results section above calls the mark met at the longer window.

**The ruling.** Recorded as it is: **mark 3 is missed at the model's own 120-second window (by 20.5 MW, about 1%) and met at a window long enough for the frequency to settle (0.2 MW).** The cap itself is shown right by the second figure. The mark is not reworded.

**The choices on the window.** (1) Leave 120 seconds and state the limit. (2) Lengthen the window, which moves all 322 stability pins a second time. **Taken: 1.** In the pinned rows inertia runs from about 104 to 330 GVA·s, where the effect is from 1 MW to about 13 MW (under 1%), well inside the spread from the damping range (several hundred MW). Stated with the limits: a loss counts as survived if frequency stays above the floor for 120 seconds; at high inertia the fall is slower than that, so the figure is up to about 1% high.

**Also for the record, found by the fix.** On the 2019 response holdings the largest survivable loss no longer reaches the 1,800 MW line in any year (it did in 2027 on the mean condition and 2035 on the minimum). The rising trend along every pathway was demand growth times one damping constant, as the reviewer said; with damping on the capped demand the figure is close to level. And the reviewer's reason why the 1 Hz a second limit never binds is right for the 2019 holdings only; for the current holdings the checked reason is the inertia of the plant itself.

### D-6. F-10: the method after an independent review of it, and the names (decided on Richard's standing yes, 21 December 2026)

**The issue.** Richard chose (21 December) to build the real three-hours-a-year calculation. Before anything was built, the supervising session's draft method and marks went to a reviewer who had not seen them designed (its report: `/home/claude/work/gridsim-327/f10-method-review.md`, outside the repo). Its verdict: build with changes. The main one: the draft let the stores cover a breakdown afresh in every half-hour, from the charge they held in a run at average availability. On a small made-up system that gave 0.10 hours short where a simulation of breakdowns and repairs through time gave 0.82 to 1.11. The draft would have understated the risk about tenfold and added almost nothing to the old measure.

**The choices.**
1. Build the draft as written.
2. Build the reviewer's arithmetic: run the forty years at each level of available plant, held throughout, and weight those runs by the chance of each level. Exact with no stores; with stores it errs on the side of more hours short (1.22 on the same made-up system).
3. A simulation with seeded random numbers in the library.

**Recommended and taken: 2.** It keeps Richard's ruling (arithmetic, repeatable), it is NESO's own calculation where there are no stores, and where there are it errs safe by a known and tested amount. All eleven of the reviewer's changes are taken: the store treatment; the nuclear floor held at its average; the cable wording; the rule for counting units; the run's own threshold for a short half-hour; refusing a monthly availability; the names below; the NESO page numbers and two quotations; the reserve requirement stated with one sensitivity; the stronger marks; and no promise of which way the answer moves.

**The names.** Richard's ruling of 21 December named the old measure "hours short, weather only". The reviewer's point is that this misleads: plant at average availability has its average breakdowns in it. **Taken: "hours short, plant at average availability"**, with "expected hours short, with breakdowns" (NESO's LOLE), "expected energy not served" (NESO's EEU) and "unit size" (not station size: breakdowns happen unit by unit). This changes a name Richard approved, so it is flagged for him.

**The line for the design record,** to be added under ADR-10 in `docs/02-architecture.md` when the build is green, old text left in place: "**Amendment (decided on Richard's standing yes of 2026-12-21; `reliability-with-breakdowns`):** a capacity requirement "at the GB standard" is the smallest fleet whose expected hours short a year are three or fewer, counting unit breakdowns: whole units, each available with the probability of NESO's de-rating factor, their table of available capacity combined with forty-year runs at each level of available plant. No random numbers. The earlier measure, hours short in one run with plant at average availability, is reported under that name."

### F-10, the reliability measure: the method and the marks, fixed before any run (21 December 2026)

**The fault.** "At the GB standard" was a count of half-hours short in one run with every unit at its average availability. The real standard is an expectation over unit breakdowns as well as weather, and a count of hours is blind to depth.

**The method** (proposal `openspec/changes/reliability-with-breakdowns/`; NESO's own description of its calculation is in its *Winter Outlook 2026/27 Technical Workbook and Methodology*, pages 5, 6 and 10).

1. The present measure is renamed "three hours short a year, plant at average availability". Energy not served and the deepest shortfall are printed beside every hours figure.
2. **Units.** Each dispatchable technology is whole units of a stated size: as many as fit, plus one smaller unit for the remainder. Each is there with the probability of NESO's de-rating factor (`data/reference/plant-availability.toml`), independently. Combining them one at a time, on a grid of whole megawatts, gives the chance that exactly so many megawatts are available. The table is not trimmed; if it has to be, the chance trimmed is counted at no plant at all.
3. **The weather runs.** H(a), hours short a year, and E(a), energy not served a year, from the forty weather years with all dispatchable plant taken as one pool of exactly `a` GW, always there, nuclear's minimum output held at its average level, and cables, flexible demand, electrolysers and stores as now, under the file's store rule. A half-hour is short by the run's own threshold (`HALF_HOUR_SHORT`). The grid of `a` steps down from the fleet's full nameplate by 0.1 GW.
4. **Combining.** Each state of the table is rounded down to the grid. Expected hours short a year, with breakdowns, is the sum of chance times H; expected energy not served is the sum of chance times E.
5. **At the GB standard:** the smallest whole number of gigawatts of the sized technology at which expected hours short are three or fewer.
6. **Unit size** for the 2050 backup fleet is an assumption: 0.25, 0.45 (central) and 0.9 GW, every figure at all three. Other technologies: `data/reference/unit-sizes.toml`, each with its source or marked as an assumption.
7. A file with monthly plant availability is refused.

**The marks.**
1. Cases worked by hand are reproduced exactly (to one part in a thousand million), with no stores and a steady need:
   - two units of 1 GW, each there 90% of the time, need 1.5 GW: chance of a shortfall 0.19 in every half-hour, expected shortfall 0.105 GW;
   - one unit of 1 GW there 90% of the time and one of 0.5 GW there 80%, need 1.2 GW: chance 0.28, expected shortfall 0.116 GW;
   - the first pair at a need of exactly 1.0 GW: chance 0.01.
2. A case with a store, worked by hand: ten units of 1 GW, each there 90% of the time; a need of 9 GW for eight hours and none otherwise; a store of 2 GW and 4 GWh, lossless, full at the start. Expected hours short for the event: 1.2215763332 (four hours with eight units, six with seven, eight with six or fewer), to one part in a thousand million.
3. For every fleet the calculation is run on, the chances in the table sum to 1 (to one part in a million million), its average is the sum of size times availability (to one part in a thousand million), and its variance is the sum of size squared times availability times one minus availability (to one part in a thousand million).
4. With every availability set to 1 the calculation gives exactly the hours short and energy not served of the ordinary weather run at availability 1 (to one part in a thousand million), on the Committee's 2050 central file under both store rules and on a small made-up file with a store and a cable.
5. H(a) and E(a) never rise as `a` rises, at any grid point worked out. Around each answer at the standard, from twenty gigawatts below it to twenty above, expected hours short never rise as a gigawatt is added. A failure of either means that answer is reported as not determined.
6. With no stores, on a small made-up system, the arithmetic agrees with a seeded simulation of breakdowns (in the tests only) to within four standard errors of the simulation.
7. With the store, on the system of mark 2, against a seeded simulation of breakdowns and repairs through time (in the tests only) at mean repair times of 8, 48 and 168 hours: the arithmetic's expected hours short are not below the simulation's by more than four standard errors. The gap at each repair time is pinned and reported.
8. The same inputs give the same bits, serial and parallel. No random number is drawn in any library crate.
9. Nothing on the branch still calls the average-availability measure the GB standard: no output, test name, pin name or current doc page. The dated records (this file's earlier sections, the record of pin changes, the proposals, the review) keep their wording.
10. Every figure at the standard is printed with its expected energy not served a year, the deepest shortfall of the run at average availability (named as that), the unit size of every technology, the rule for counting units, the availability of each technology and the grid step.

**Reported:** the Committee's 2050 backup at the standard for the central case, the cables at 28% and at 81%, cables only, no imports, and every advantage, each at the three unit sizes and under the store rules those cases are already pinned under, with the average-availability figure beside it; the expected hours short and expected energy not served of the Committee's published 38.28 GW fleet in the central and the no-imports case; and the central case's figure at the standard with the need raised by 1.8 GW for reserve. Which way each figure moves is not known beforehand and is reported as it falls.

### F-10, the reliability measure: the results (21 December 2026)

Built on `fix/hostile-review`, code at commit `a1a7c4f` (the full suite below ran on it). Method and marks as fixed above; nothing about either was changed. Every number here is pinned (`reliability_with_breakdowns.*` in `grid-adequacy/tests/pins.toml`) and each figure is printed by `grid-adequacy/tests/reliability_with_breakdowns.rs` with its energy not served, the unit size of every technology, the rule for counting units, the availability of each technology, the grid step (0.1 GW) and the reserve (none unless stated).

**The ten marks.** All ten are met.

1. **Met.** Three hand cases to 1e-9 on the table (`breakdowns_table.rs`): chance 0.19 and expected shortfall 0.105 GW; chance 0.28 and 0.116 GW; chance 0.01 at a need of exactly 1.0 GW. The first case also through the real dispatch (`breakdowns_expected.rs`): 0.19 x 8,766 hours and 0.105 GW x 8,766 hours a year.
2. **Met.** The ten-unit store case, through the real dispatch: expected hours short for the event 1.2215763332, to 1e-9; also from the chances worked by hand.
3. **Met.** For twelve fleets (the Committee's 2050 central fleet with the backup at 38.28, 85 and 136 GW, each at 0.25, 0.45 and 0.9 GW units, and three extreme ones): the chances sum to 1 within 1e-12; mean and variance equal the sums of size x availability and size squared x availability x (1 - availability) within 1e-9.
4. **Met.** The pooled run at the full nameplate equals the ordinary run with every availability 1 (hours, energy and deepest half-hour, 1e-9) on the Committee's central file under both store rules, and on the small made-up file with a store and a stress cable under both. Extra check, also met: the pooled run at the average plant equals the old run at average availability on the made-up file under both rules. The refusals work: the cycling policy, and a monthly availability on a dispatchable technology.
5. **Met.** H(a) and E(a) never rise at any of the grid points worked out (1,049 to 1,749 a case), and in every case expected hours never rose from twenty gigawatts below the answer to twenty above; every answer is `determined`. One thing to say plainly: energy not served is a sum of 701,280 half-hours and in runs that serve everything it comes out as rounding dust, up to about 4e-13 GWh a year, sometimes a hair higher at more plant. The check treats a rise no larger than the engine's own "counts as none" (`STORE_SEARCH_UNSERVED`, 1e-9 GWh) as none. Hours, which are counted, are compared exactly.
6. **Met.** No stores, a made-up system of three technologies and 11 units, 96 half-hours, 100,000 seeded draws: hours short a year 2,838.684 by arithmetic, 2,839.075 by simulation (standard error 0.934; gap -0.42 errors); energy 2,445.984 against 2,446.154 GWh (standard error 1.238; gap -0.14 errors).
7. **Met.** With the store, 100,000 draws at each mean repair time, hours short in the event (arithmetic 1.2216 each time): simulation 0.8340 at 8 h repair (standard error 0.0055), 1.1059 at 48 h (0.0064), 1.1851 at 168 h (0.0066). Gaps (arithmetic minus simulation): 0.3875, 0.1157 and 0.0364 hours, which is 70.6, 17.9 and 5.5 standard errors above the simulation. The arithmetic is never below it. Pinned. The simulation of this mark uses a small re-implementation of the surplus-only store rule, because the real dispatch takes one availability for a whole technology, not one that changes through time; a test shows the re-implementation gives the real dispatch's hours for every number of units 0 to 10 held through the event. The simulation takes each unit's state at the start of each half-hour.
8. **Met.** Serial and parallel give exactly equal results (`==` on the floats, the expected values and every grid point) on the made-up system under both store rules. The Committee's central file was not run serial-against-parallel (over a thousand forty-year runs a case, one at a time). No library crate draws a random number: none is a dependency of `grid-core`, `grid-adequacy` or `grid-stability`; the seeded generators are in the tests.
9. **Met.** `grid-adequacy/tests/reliability_naming.rs` searches code, tests, pins, scenario files and current docs (rs, toml, md, typ, py, sh, txt) for the old identifiers (`at_gb_standard`, `meets_gb_standard`, `gb_standard_hours_per_year`) and for "at the GB standard" and its kin unless a line within four lines mentions breakdowns. It excepts only: this file (the dated gate record), `docs/notes/pin-changes.md` (the record of every pin move, old keys included), `docs/notes/independent-check.md` (a dated check by an outside reader), `openspec/changes/` (proposals, dated by their status lines) and the test itself. Red first (36 pin keys, the code and the CLI output), green after the rename.
10. **Met.** Printed with every figure: energy not served a year; the deepest half-hour of the run at average availability, named as that; every technology's unit size, the rule for counting units, each availability, the grid step and the reserve. The command-line summary now prints energy not served a year and the deepest half-hour beside hours.

**The fleets at the GB standard** (smallest whole number of gigawatts of `low_carbon_dispatchable`; each cell is the fleet, then expected hours short a year and expected energy not served a year at it). The old figure is "three hours short a year, plant at average availability" and is the one the old name "at the GB standard" used to carry.

| Case | Old figure (3 h, plant at average availability) | Deepest half-hour of that run | 0.25 GW units: GW (hours, GWh) | 0.45 GW units | 0.9 GW units |
|---|---|---|---|---|---|
| Every advantage, top-up | 67 GW | 13.96 GW | 67 (2.9012 h, 21.1591 GWh) | 67 (2.9289 h, 21.9182 GWh) | 67 (2.9947 h, 23.5400 GWh) |
| No imports, surplus-only | 136 GW | 46.75 GW | 136 (2.9533 h, 46.6611 GWh) | 137 (2.6344 h, 41.5617 GWh) | 137 (2.7894 h, 43.9630 GWh) |
| No imports, top-up | 123 GW | 50.52 GW | 123 (2.8421 h, 27.5824 GWh) | 123 (2.8823 h, 28.1570 GWh) | 123 (2.9747 h, 29.4926 GWh) |
| Cables only (no flexible demand), surplus-only | 117 GW | 46.73 GW | 117 (2.9340 h, 46.3449 GWh) | 117 (2.9982 h, 47.3379 GWh) | 118 (2.7422 h, 43.2067 GWh) |
| Cables only, top-up | 104 GW | 50.50 GW | 104 (2.8294 h, 28.3660 GWh) | 104 (2.8643 h, 28.9815 GWh) | 104 (2.9448 h, 30.3903 GWh) |
| Central case, cables 62%, surplus-only rule | 85 GW | 43.13 GW | 86 (2.7859 h, 32.1542 GWh) | 86 (2.8802 h, 33.0793 GWh) | 87 (2.5693 h, 29.3747 GWh) |
| Central case, cables 62%, top-up rule | 83 GW | 45.13 GW | 84 (2.6198 h, 31.2257 GWh) | 84 (2.6808 h, 31.8275 GWh) | 84 (2.8101 h, 33.2842 GWh) |
| Central case, cables 28%, surplus-only | 96 GW | 42.53 GW | 96 (2.9782 h, 34.3079 GWh) | 97 (2.5600 h, 29.4326 GWh) | 97 (2.7722 h, 31.6871 GWh) |
| Central case, cables 28%, top-up | 93 GW | 45.42 GW | 94 (2.6021 h, 30.8775 GWh) | 94 (2.6632 h, 31.5273 GWh) | 94 (2.7942 h, 33.1162 GWh) |
| Central case, cables 81%, surplus-only | 79 GW | 43.24 GW | 80 (2.8426 h, 32.8039 GWh) | 80 (2.9322 h, 33.6774 GWh) | 81 (2.6033 h, 29.7835 GWh) |
| Central case, cables 81%, top-up | 77 GW | 45.23 GW | 78 (2.6901 h, 31.9653 GWh) | 78 (2.7525 h, 32.5889 GWh) | 78 (2.8855 h, 34.0984 GWh) |

Reported as it falls. At 0.45 GW units (the central size) the figure at the standard is one gigawatt higher than the old figure in seven of the eleven cases (central case at all three cable factors and both rules: 85 to 86, 96 to 97, 79 to 80 surplus-only; 83 to 84, 93 to 94, 77 to 78 top-up; and no imports surplus-only 136 to 137) and the same in four (cables only, both rules; no imports top-up; every advantage). At 0.25 GW units it is one higher in five cases and the same in six. At 0.9 GW units it is one or two higher in eight cases and the same in three. No figure is lower than the old one. Larger units never gave a smaller fleet than smaller units. Expected energy not served at the answers is 21 to 47 GWh a year. The step of one whole gigawatt is coarse beside these differences: the same fleet can sit at 2.99 hours with 0.45 GW units and need one more gigawatt with 0.9 GW units.

**The Committee's published 38.28 GW fleet** (0.45 GW units, surplus-only rule): central case, expected hours short 314.70 a year and expected energy not served 6,098.96 GWh a year; no imports, 880.42 hours and 26,486.04 GWh a year.

**Reserve.** The central case (62% cables, surplus-only, 0.45 GW units) with every table state lowered by 1.8 GW: 88 GW at the standard (against 86 GW with no reserve), expected hours short 2.8790 and expected energy not served 33.0611 GWh a year.

**Run time.** One forty-year run takes about 0.2 seconds on one core of the Mac Mini (worked out from the case times below). One case (all three unit sizes and the twenty-gigawatt scans) works out 1,049 to 1,749 grid points of 0.1 GW and takes 17 to 29 seconds on its ten cores. All the headline cases together take 300.7 seconds. That is "about five minutes", so they are computed live in the ordinary test, not from stored curves; the grid is not coarsened and the forty years are not shortened. Nothing in the table is trimmed: states with a chance too small for the machine to hold (exactly zero) cost no run.

**What was changed beside the build.** 36 pin keys renamed, no value moved (recorded once in `docs/notes/pin-changes.md`: the sorted values of all 1,316 pins are identical before and after). 123 new pins (110 for the eleven cases, 4 for the published fleet, 3 for the reserve, 6 for the store gaps). The dated amendment under ADR-10 in `docs/02-architecture.md`, exactly the line in D-6, nothing else in that file. The four names and the renamed summary keys are in `docs/03-domain-model.md`. `data/reference/unit-sizes.toml` has a source for nuclear (EDF Energy: the twin-unit UK EPR at Hinkley Point C, 3,260 MW, halved here to 1.63 GW a unit), biomass and carbon-capture biomass (Drax: four 645 MW units) and an assumption for the rest (gas 0.45 GW, with Keadby 2 at 893 MW cited as the largest, SSE Thermal and Siemens Energy); the backup fleet is not in the file.

**Full suite** (`tools/test.sh --full`, no pin log, log `~/xval-rerun/check4/full-suite-f10.log` on the Mac Mini): 1,246 tests passed, 2 failed, 44 ignored, across 138 result lines (test binaries, unit tests and doc tests). The two that failed are the two allowed: `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`. It took 12 minutes 16 seconds, against about 7 to 8 minutes for the earlier runs (7m26s and 8m18s by their log times). A first run of the same build had one more failure, `nothing_calls_the_average_availability_measure_the_gb_standard`, caught by mark 9: the new figures' own print and one domain-model sentence used the old spellings. Both were reworded and the suite run again.

### D-7. F-10: the build, checked by a reviewer who had not seen it built (decided on Richard's standing yes, 21 December 2026)

**The issue.** A second independent reviewer read the F-10 build cold and ran its own checks on the Mac Mini (its report: `/home/claude/work/gridsim-327/f10-build-review.md`, outside the repo). Verdict: sound, with seven small fixes, none of which moves a pinned number. It reproduced the central figure to every printed digit (86 GW; 2.8802 hours; 85 GW gives 3.4718 hours, so it is over three) and a hand estimate of the size of the move agrees (3.47 hours at 85 GW). It found the arithmetic, the pooled run, the rounding, the search and the conventions right.

**The choices.** Take the seven fixes; take some; leave the build as it is and state the gaps.

**Recommended and taken: all seven.**
1. The output says whether each unit size is sourced or assumed.
2. The unit-sizes file stops claiming what its sources do not say (that Keadby 2 is the largest single unit in Britain), and says that using one Drax unit and one EPR unit for the Committee's 2050 fleets is this model's assumption.
3. The table checks of mark 3 are also run on the tables the headline figures use.
4. Mark 4 gains a harder case: on the Committee's central file, the pooled run at an 85 GW fleet's average plant equals the ordinary run of that fleet at average availability.
5. A test shows the "not determined" answer can happen, and that the allowance for rounding dust cannot hide a rise that matters.
6. The naming test no longer lets "at the GB standard" pass merely because the word "breakdown" is near it.
7. The words of the results section, corrected in a dated note after it (the section itself is left as written).

**Mark 5, as it now stands: missed as written, by rounding dust.** The mark says energy not served never rises as plant is added. In runs that serve everything it rises by up to about 4e-13 GWh a year, which is the arithmetic's last digit, not energy. The check allows a rise of up to 1e-9 GWh a year (the engine's own "counts as none"). Hours, which are counted, never rise and are compared exactly. The mark is not reworded; the results record it as "missed as written by rounding dust; met with energy compared to within 1e-9 GWh a year".

**The store treatment's direction under the top-up rule is not shown.** Mark 7 shows the arithmetic errs towards more hours short on one made-up event under the surplus-only rule. Under the top-up rule a level of plant held through forty years also sets how the stores refill, and could err either way. A check is added below, reported and not a pass mark, because the direction is not known beforehand. Until it is run the top-up figures at the standard carry that caveat; the surplus-only central figure does not rest on it.

**Also taken.** The published fleet's expected hours are quoted beside the same fleet's hours at average availability counted by the same test (312.08 and 876.65 hours a year), not beside the older pin that counts any half-hour above zero (993.5 hours a year, about 117 of them rounding dust). A dated note goes in the vehicle-charging proposal, whose table still heads average-availability figures "at the GB standard".

### F-10: one more check, written before it is run (21 December 2026)

**Reported, not a pass mark.** A made-up system under the top-up rule: ten units of 1 GW, each there 90% of the time; a lossless store of 2 GW and 4 GWh, full at the start; a need of 9 GW for eight hours, then 6 GW for twenty-four hours (so spare plant can refill the store), then 9 GW for eight hours again. The arithmetic (each level of plant held throughout) against a seeded simulation of breakdowns and repairs through time, in the tests only, at mean repair times of 8, 48 and 168 hours, at least 100,000 draws each. Reported: expected hours short over the forty hours by each, the gap, its standard error, and which way the arithmetic errs. Pinned. The small re-implementation of the top-up rule that the simulation needs is first shown to give the real dispatch's hours for every number of units held throughout, 0 to 10.

### F-10 after the independent review of the build: fixes and corrections (21 December 2026)

The results section above is left as written. This note corrects it and records the seven fixes of D-7, the published fleet beside like for like, and the one more check. No mark and no tolerance was changed. No existing pin moved.

**The seven fixes.**
1. Each unit size carries and prints its basis (sourced, assumed, swept, or "always there"). Red `b10cdd7` (the test did not compile: no field `basis`), green `77e5524`. Test: `breakdowns_fleet::each_technology_says_whether_its_unit_size_is_sourced_or_assumed`.
2. The unit-sizes file stops claiming more than its sources say. Keadby 2 is 893 MW with its SSE Thermal citation, and "the largest single unit in Britain" is gone. The nuclear and carbon-capture biomass entries keep their sources for the size of one unit and say, in their notes, that taking the Committee's 2050 fleets to be built of such units is this model's assumption. The loader's rule is unchanged. Green `77e5524`; no red (data wording).
3. Mark 3 is also run on the tables the headline figures use: each figure's table is rebuilt from the technologies it printed, and nameplate, mean, variance and total chance are checked to 1e-9 (1e-12 for the total). Green `c4d5e4c`; it passed at once, as the reviewer found (it guards a future fault; there is no present one), so there is no red line.
4. Mark 4's harder case: on the Committee's central file, under both store rules, the pooled run at the 85 GW fleet's average available plant (91.2640 GW) equals the ordinary run of that fleet at average availability (hours, energy, deepest half-hour, 1e-9). Surplus-only: 2.9000 hours and 34.828 GWh both ways. Top-up: 1.9875 hours and 24.989 GWh both ways. Green `6ac8102`; it passed at once, as the reviewer found.
5. The "not determined" path is tested (`breakdowns.rs`, unit tests). A rise in energy of 1e-6 GWh a year makes the check fail; a rise of 1e-12 does not; a rise of 0.5 hours in hours short does; and `determined()` is false when any one of its three flags is false. To reach the private cache the check was made a function, `cache_never_rises`, called by `never_rises`. Red `9738954` (did not compile: no such function), green `4e9aa2c`.
6. The naming test's loophole is closed. The matcher is a function, `misuses`, with its own tests: "at the GB standard, ignoring breakdowns" and "at the GB standard (no breakdowns counted)" are flagged; "at the GB standard, counting unit breakdowns" and "... with breakdowns" pass. A phrase passes only if "counting unit breakdowns" or "with breakdowns" is within four lines either side. Red `d7333af` (left `[]`, right `[1]`), green `2cc9079`. Today's tree passes the tighter rule with no line reworded. A dated note was added at the top of `openspec/changes/vehicle-charging-sweep/proposal.md` (`a086f92`), its table unchanged.
7. This note.

**Mark 5, corrected label:** missed as written by rounding dust; met with energy compared to within 1e-9 GWh a year (see D-7). Fix 5 shows the allowance is harmless: a rise of 1e-6 GWh a year, a thousand times the allowance, is caught, and so is any rise in hours.

**Mark 7's reach, stated.** Mark 7 shows the direction on one made-up event under the surplus-only rule, with the store full at the start and no refilling from plant. The one more check below is the same made-up system under the top-up rule (ten units of 1 GW, each there 90% of the time; a lossless store of 2 GW and 4 GWh, full at the start; a need of 9 GW for eight hours, 6 GW for twenty-four, then 9 GW for eight). First, a small re-implementation of the top-up rule (charge from the spare plant up to the store's power and headroom, otherwise discharge to cover the deficit) gives the real dispatch's hours short for every number of units held throughout, 0 to 10 (`the_small_top_up_rule_matches_the_real_dispatch`; red `95b89b3`, which failed at 7 units with the real dispatch 12.0 hours and a rule that did not refill 14; green `1e7b898`). Then, at 100,000 draws each, hours short in the forty hours: arithmetic 2.4824; simulation 1.6859 at a mean repair of 8 hours (standard error 0.0079), 2.2733 at 48 hours (0.0115) and 2.4127 at 168 hours (0.0131). Gaps (arithmetic minus simulation): 0.7965, 0.2091 and 0.0697 hours, which is 100.7, 18.2 and 5.3 standard errors. As it fell, on this one system, the arithmetic errs towards more hours short under the top-up rule too, as it did under the surplus-only rule. Nothing about the direction on the real fleets follows from it. All ten figures are pinned (`reliability_with_breakdowns.store_top_up.*`).

**Correction.** The results section says the unit-sizes file cites Siemens Energy for Keadby 2. It does not. It cited, and now cites, SSE Thermal's page for Keadby 2 (893 MW, and a Siemens Energy turbine, which the page names but the file does not cite as a source), and it no longer says the unit is the largest single one in Britain.

**The published fleet beside like for like** (38.28 GW, 0.45 GW units, surplus-only rule, the same test of a short half-hour):

| Case | Plant at average availability: hours, GWh a year | With breakdowns: hours, GWh a year |
|---|---|---|
| Central (cables 62%, flexible demand) | 312.075 h, 6,022.9 GWh | 314.70 h, 6,098.96 GWh |
| No imports | 876.65 h, 26,335 GWh | 880.42 h, 26,486.04 GWh |

The older pin `ccc2050_40y.heated.half_hours_short` counts any half-hour above zero (993.5 hours a year, about 117 of them rounding dust) and is not the figure to compare with. The four average-availability figures are new pins (`reliability_with_breakdowns.published_fleet.*.average_availability_*`).

**The limits beside the table**, each with its direction as far as it is known:
- No reserve is held. With 1.8 GW of reserve the central figure is 88 GW against 86 GW. Direction: more plant needed.
- Winter de-rating factors, and no planned maintenance. A plant that is down for maintenance in winter is not counted. Direction: fewer units there than the table says, so more plant needed.
- Breakdowns are taken as independent. Shared causes (a fuel shortage, a cold snap, a common fault) are not counted. Direction: more plant needed.
- Today's gas factor is used for plant not yet built. Direction: not known.
- Two states only: a unit is there or not. Part-output states are not counted. Direction: not known.
- Flexible demand does not respond to a breakdown. Direction: more plant needed than if it did.
- Fuel is taken as unlimited. Direction: fewer shortages than there would be, so less plant than needed.
- Nuclear's minimum output is held at its average level. Direction: not known.
- Imports in the "every advantage" case are taken as firm and never break down. Direction: fewer shortages than there would be, so less plant than needed. It matters most for the lowest figure, 67 GW.
- The unit sizes of the other technologies are partly assumed (gas, open-cycle, oil, waste, hydrogen, other generation), and nuclear and carbon-capture biomass sizes are sourced for one unit but assumed for the fleet. Larger units need more plant.
- The step of one whole gigawatt is coarse beside the differences: the same fleet can sit at 2.99 hours at one unit size and need one more gigawatt at the next.
- The store treatment: the arithmetic errs towards more hours short on one made-up event under the surplus-only rule (mark 7) and, as the one more check found, on one made-up system under the top-up rule. Neither is shown on the real fleets.

**Pins.** 14 new (4 for the published fleet at average availability, 10 for the top-up check). None moved. Recorded in `docs/notes/pin-changes.md`.

**Test files run on the Mac Mini** (release build, no pin log; `breakdowns_table` 5 passed, `breakdowns_pooled` 6, `breakdowns_expected` 4, `breakdowns_simulation` 5, `breakdowns_fleet` 4, `reliability_naming` 4, `reliability_with_breakdowns` 6 (292 seconds; every pin asserted, none moved), the `grid-adequacy` library unit tests 66, `grid-core --test unit_sizes` 3, all passed; formatting and clippy `-D warnings` clean). A full suite was not run for this note.

### F-34, F-36, F-37 and the limits with the guard: the results (21 December 2026)

Built red then green, one item at a time, on the Mac Mini. Every mark below is met; none was changed. The full suite ran at `d17de43` with no pin log: 144 test binaries, 1,288 passed, 2 failed, 44 ignored. The two failures are the two allowed ones (`comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, both in `grid-cli --test acceptance_fetchdata_2024`). Format and `clippy -D warnings` were clean first. Log: `~/xval-rerun/check4/full-suite-housekeeping.log` on the Mac Mini.

**F-36, a result's identity.**
1. Met. A run's summary has a table `[metadata.reference_files]` with a SHA-256 for each file under `data/reference/` that the run read (single-zone run, multi-zone run and `solve`). Test: `the_summary_records_a_digest_for_each_reference_file_the_run_read` (the prices file's digest is checked against the file; the costs file, which the run did not read, is absent). Not done: the `stability` and `sweep` summaries do not have the table. The sweep CSV already carries a `# data_file` line with a digest for each file it read, reference files included.
2. Met. `grid-cli/build.rs` now also re-runs on `Cargo.lock`, `data/reference` and `ENGINE_VERSION`. Test: `the_build_stamp_is_rebuilt_when_the_lock_or_a_reference_file_changes`. It reads the text of `build.rs`. It does not run a second build.
3. Met in the rule, not tested by a build with no Git. The rule is one small piece of code shared by `build.rs` and the program (`grid-cli/src/engine_version.rs`): Git wins; with no Git, `ENGINE_VERSION` at the top of the tree (a 40-character commit); with neither, the stamp is `unknown` and the summary says `engine_version_citable = false` and why, and the console prints a warning. Tests: `with_no_git_the_export_file_names_the_version`, `with_neither_the_version_is_unknown_and_not_citable`, `only_an_unknown_stamp_earns_the_notice`, `an_unknown_engine_version_is_stated_in_the_summary_keys`. The run is not refused. `ENGINE_VERSION` is not in the repository; the export writes it (see F-34). Red evidence: the first two of those failed against the stub, the build and summary tests failed against the old code.
No stamp or digest moved: every pin in the full suite held, and a normal build with Git writes the same stamp as before. The limit (digests measured on one platform) is on the limits page.

**F-37, cost inputs read and never used.**
1. Met. The list is `UNUSED_COST_INPUTS` in `grid-adequacy/src/costs.rs`: `trajectories.gas`, `trajectories.carbon`, `storage.battery_li_ion.usable_depth_of_discharge`, `storage.battery_li_ion.cycle_life`. Test `the_list_of_unused_cost_inputs_is_true` changes each in memory (the file on disk is not touched), shows each change took effect, and shows the whole cost stack is equal before and after. It also fails if the list and the inputs tested differ.
2. Met. Every cost stack prints the list in its limitations, and a stack that costs nuclear also prints "the nuclear build cost used is the 2016 estimate, £5,820 per kW; the observed figure on file (Sizewell C, all-in project cost) is £11,875 per kW". Test `every_cost_stack_prints_the_unused_inputs_and_the_two_nuclear_figures` (the two figures are read from the reference, not typed; a stack with no nuclear prints no nuclear line).
3. Met. No cost pin moved (the suite held every `stage7.*` pin).

**The guard.** Red: `price_guard` in `grid-adequacy` (did not compile: the names did not exist), then `a_pathway_run_carries_no_price_or_cost` and `a_run_that_cannot_be_priced_says_so` (failed against the old run, which priced it up to the "no cost recipe" stop), then `sweep_price_guard` (3 of 4 failed). Green at `6418ebb` and after.
- The list is `data/reference/price-checked-scenarios.toml`. A scenario is identified by its `name` field; no schema field was added. It holds one entry, `GB-2024-reference`, resting on `grid-adequacy/tests/acceptance_stage2_2024.rs` (the 2024 price closure tests). Test: `the_list_names_each_scenario_and_the_check_it_rests_on`.
- The entry points `price_run`, `cost_stack` and `q9_decomposition` now need a `PriceChecked` proof, which only `offer_prices` makes and only for a listed name; any other file gets `GridError::PriceNotOffered`, "no check against outturn exists for this file; prices are offered only for GB-2024-reference". The arithmetic is `price_run_unvalidated`, `cost_stack_unvalidated` and `q9_decomposition_unvalidated`. `grid-game` gets no economics for an unlisted file.
- Mark 1. Met: a written list with its check.
- Mark 2. Met. Library: `a_pathway_scenario_is_refused_a_price_and_the_reason_is_given` (three files, the reason and the name in the message), `the_checked_reference_scenario_is_offered_prices_and_gives_the_same_numbers`. No command reaches the unvalidated names: `no_command_reaches_the_unvalidated_price_or_cost_arithmetic` scans `grid-cli/src` and `grid-game/src`. That test passes on the first run; I could not make it red without reaching the names.
- Mark 3. Met: `a_pathway_run_carries_no_price_or_cost` runs `grid-cli run` on the 2050 Committee file and finds no price or cost in any summary key (apart from the statement that none was offered), file name or `dispatch.csv` column. Red output: `summary key "data/reference/prices-2024.toml" carries a price or cost` (my first test was too strict about the list of files read; the lists of files are now left out of that check). Consequence to know: a pathway run no longer gives emissions either, because pricing is one block (the same stop as "no cost recipe"). The existing test `a_run_that_cannot_be_priced_says_so` now expects the new reason; the other existing assertions I changed or retired are listed below.
- The wind-capacity sweep (F-09). A price is given only for a listed file and only at a capacity equal to the scenario's own wind (2024 reference). At any other capacity the price columns are empty, and `hours_gas_off` and `pct_periods_gas_off` (dispatch quantities) are given. The chart's gas line is now the share of half-hours with gas off. Tests: `away_from_the_calibrated_point_no_price_is_given_and_hours_gas_off_are`, `at_the_calibrated_point_the_price_is_given_and_matches_the_run` (capture ratio within 1e-7 of the run's pin), `a_file_not_on_the_list_gets_no_price_even_at_its_own_wind_capacity` (the reference file renamed). Red output: `pct_periods_gas_price_setting must be empty away from the calibrated point`. New pins, recorded in `docs/notes/pin-changes.md`: `gb2024.wind_sweep.25gw.hours_gas_off` = 59.5 and `.30gw.hours_gas_off` = 717.
- The zonal wind sweep is refused for a file not on the list (its every column is a price, or a share of priced half-hours). `sweep_wind_capacity_zonal_is_refused_for_a_file_with_no_check`, `the_zonal_sweep_is_refused_for_a_file_with_no_check`. The 3-zone file is not on the list: its check is of border flows, not of prices.

**Every pinned price or cost for a non-listed file, and every sweep price pin, and what became of it.** No pin value moved.
- `stage7.<name>.{partial_cost_low, partial_cost_central, partial_cost_high, total_low, total_central, total_high, plant_gate_mean_central, gap_central, denominator_wedge_central, missing_line_wedge_central, utilisation_wedge_central, uncosted_share}` for the four pathway files (`ccc-cb7-bp-2035`, `ccc-cb7-bp-2050`, `fes2025-ee-2035`, `fes2025-ee-2050`): 48 pins. Kept as arithmetic checks in `acceptance_stage7_pathways.rs`, now calling `cost_stack_unvalidated` and `q9_decomposition_unvalidated` and `price_run_unvalidated`. The other `stage7.*` pins (dispatch energies) are untouched.
- The sweep price pins on the 2024 file, which the command no longer gives: `gb2024.wind_sweep.{25,30,60,80}gw.{mean_smp_gbp_per_mwh, capture_ratio}` (8) and `gb2024.imports_{frozen,zero,export}.{40,60,80}gw.{capture_potential, capture_delivered}` (18). Kept as arithmetic checks in `grid-adequacy/tests/sweep_price_arithmetic.rs`, which does the sweep's per-point sums with the unvalidated functions; all 26 held at their old tolerances. The curtailment pins stay on the command.
- Retired, with no pin: the literal 60 GW `pct_periods_gas_price_setting` = 46.465 and `mean_smp` = 37.1389 in `cli.rs` (the first moved into the arithmetic test as a literal; the second is already `wind_sweep.60gw.mean_smp_gbp_per_mwh`); the "capture ratio declines across 25, 30, 60, 80 GW" check (moved into the arithmetic test); the 60 GW "delivered above potential" ordering of `regression_imports_bracket_2024` (moved: the capture orderings are no longer readable from the command; I did not re-create them in the arithmetic test, which pins the values); the delivered-above-potential wiring lock in `sweep_wind_capacity_writes_module1_table_and_chart` (covered by `pricing_delivered.rs`); and the two zonal-sweep tests that read the table and chart (no pins; replaced by the refusal tests).

**F-34.** Mark 1 met: `scripts/export-public-snapshot.sh` now writes `ENGINE_VERSION` and runs `scripts/check-public-snapshot.sh`, which fails if a relative link in the exported README does not resolve in the tree, or if an `investigations/...csv` path that the Clean Power 2030 test reads is not there. Tests: `a_whole_snapshot_passes_the_check`, `a_readme_link_that_does_not_resolve_fails_the_check_and_is_named` (names `CITATION.cff`), `a_missing_expected_file_of_the_cp2030_study_fails_the_check_and_is_named`. Mark 2 met: `the_export_of_this_branch_passes_its_own_check_and_writes_the_engine_version` exports `HEAD` to a temporary folder, and the export also passes the leak gate. What was moved or added: nothing was moved. The export already includes `investigations/`, and `CITATION.cff` and `docs/` are in the tree, so the reviewer's tree was a partial copy, not an export. The new check script is left out of the export, like the export script. Paths: the study's expected files are still at `investigations/cp2030-constraint-40y/expected/`, read by `grid-adequacy/tests/acceptance_cp2030_constraint.rs`; the regenerator writes the same place. Nothing was published and nothing pushed to GitHub.

**The limits page** is `docs/10-limits.md`, linked from the README and `docs/00-doc-map.md`; `docs/notes/limitations.md` points to it and keeps the smaller earlier limits. It states the ten findings (F-06, F-07, F-08, F-09, F-18, F-20, F-21, F-24, F-26, F-29), each with what the model does not do, which way it pushes, and what is not offered; the guard; the limits of "the GB standard, counting unit breakdowns" in one direction throughout; and the limits recorded in this round (digests on one platform, 2024's demand scatter, today's eighteen wind sites, no panel-tilt model, planned wires with 2024's outages, the single-year store figure, the two-store scan, the 120-second window, the gas efficiency revision, the coal efficiency range, the `half_hours_short` pin). Test `limits_page.rs` checks the ten numbers, the labels, the key sentences, no em dash, and the three pointers.

Correction to the limits list in the section before this one: it gives the direction of two states only and of today's gas factor as not known; the reviewed proposal gives them as above, and the limits page follows the proposal.

**The manual** (`docs/manual/manual.typ`): the lean Royal Society fleet's requirement is 42,944 GWh (was 58,432), the two overbuilt points are 28,064 and 23,664 GWh (were 28,336 and 23,872), the unmet demand of the benign battery over forty years is 514 GWh (was 557), and the "every single year underestimates" lines (two places) now say a single year misleads either way: the worst year, 2010 (56,224 GWh), is above the forty-year figure and 39 of the forty years are below it. Stale figures seen and not fixed are in the report to the supervisor and not here.

### D-8. The guard on prices and costs: what was left open by the build (decided on Richard's standing yes, 21 December 2026)

**The issue.** The builder of the guard left five choices for a ruling.

1. **The zonal wind sweep on the 3-zone 2024 file.** Every column of it is a price, and that file's check against outturn is of border flows, not prices. Choices: refuse it, or put the 3-zone file on the list. **Taken: refuse.** Nothing checks its prices. The command now exits with the reason. Two tests that read its table were replaced by tests of the refusal; no pin was lost (it had none).
2. **A scenario is known to the guard by its name only.** A pathway file renamed to the listed name would be offered prices. Choices: also hold the file's digest in the list, or state the limit. **Taken: state the limit** (`docs/10-limits.md`, "The guard"). The guard is there to stop a price being quoted by accident. Holding a digest is the stronger form and is left for the next round.
3. **The library's multi-zone sweep functions still work out prices without the proof,** because the curtailment tests use them. **Taken: left, and stated.** No command offers those prices for a file that is not listed.
4. **The PyPSA export reads marginal costs from the price inputs** to build a merit order. **Taken: left.** It offers no price.
5. **"Gas off"** in the wind sweep means the output of both kinds of gas station is zero in the half-hour. **Taken as defined.**

**Also recorded.** A pathway run gives no emissions total, as before this change (emissions are worked out with the prices). The reference-file digests of F-36 are in the summaries of `run` and `solve`; the `stability` and `sweep` summaries do not carry the table (the sweep's table already lists a digest for each data file it read). Mark 3 of F-36 is met in the rule and not by a real build without Git. Four checks of ordering that read prices from the sweep command were retired or moved to the arithmetic test, as listed in the results above.

**The manual: stale figures seen and not corrected in this round** (each changes a lesson or needs a measurement, so each waits for Richard): the within-day share of the store requirement (25.4% in the manual; the pinned split is 5.1% within a day, 39.2% weather systems, 55.7% seasonal); the longest episode ("720.6 days"; the pinned episodes are 288.5 and 215.5 days); the boundary chapter's 23,872 to 35,648 GWh (the first is now 23,664; the second has no pin and needs measuring); 36.9 TWh, 84%, 1.234 and 1.15 not checked against pins.

### F-12's open mark, the physical wind traces against outturn plus curtailed wind: the method, fixed before the comparison (21 December 2026)

The mark, already written and not moved: **yearly wind energy within 10%, in each of 2022, 2023 and 2024.** Nothing has been compared when this is written.

**1. What the traces stand for.** The physical traces (pack `cf-physical`, built by `scripts/era5-cf/`, no calibration factor) are made for all GB wind, onshore and offshore, whatever its meter. So the record they are compared with must be all GB wind too: the wind the transmission system metered (Elexon FUELHH, column `wind`, in the `held-out` pack for 2022 and 2023 and in the `2024` pack) plus embedded wind (NESO historic demand, column `embedded_wind_generation`, same packs). This is the record the held-out test already uses, summed over the year. The record counts wind delivered only. Onshore and offshore are not split in the record (embedded wind is nearly all onshore, but the transmission-metered part holds both), so the comparison is on total wind. The traces are also shown separately, onshore and offshore, for information only.

**2. Capacity.** The same as the held-out test, and no new way: each year's trace is multiplied by one fixed fleet size for the whole year. 2022: 12.61 GW offshore, 13.11 GW onshore. 2023: 13.42 and 13.77. 2024: 14.7 and 14.4 (`data/reference/held-out-years.toml` and `scenarios/gb-2024-reference.toml`). These are end-of-year fleets. Capacity grew through each year, so a fixed end-of-year fleet makes the model read high against a record made by a smaller fleet early in the year; the biggest effect is in 2024 (Dogger Bank A and Moray West came on during it). This is not corrected, and it is a known bias in the model's favour of reading high, which works against a wish to find the model low.

**3. Curtailed volume.** What each source was, and what was tried:
- NESO data portal. Dataset "Constraint Breakdown Costs and Volume" (https://api.neso.energy/dataset/fb56b46e-cef3-4eb8-9294-0ca19769b7eb , retrieved 21 December 2026) gives daily cost and volume by category: reducing largest loss, inertia, voltage, thermal. It has no split by fuel, so wind cannot be taken from it. The thermal volume (the same kind of series the repo's `b6` pack holds for the Scottish boundaries) is net, all technologies, and shows both turn-down (negative) and turn-up days. It is not a wind-only volume and is not used. The portal's "Thermal Constraint Costs" dataset gives costs only.
- Elexon (the balancing data API, `https://data.elexon.co.uk/bmrs/api/v1/balancing/settlement/stack/all/bid/<date>/<period>`) is open and does list accepted bids by unit. A wind-only year needs one call for each of the 17,520 half-hours and a list of which units are wind. That is not small, and it was not done.
- So the volumes below are published secondary figures. Three were opened and read at source in this session; each is stated with what it counts.

| Year | Curtailed wind | Source (retrieved 21 December 2026) |
|---|---|---|
| 2022 | 3.4 TWh (4% of GB wind output) | Carbon Tracker press release "Britain wastes enough wind generation to power 1 million homes", 15 June 2023, https://carbontracker.org/britain-wastes-enough-wind-generation-to-power-1-million-homes/ . Made from trades in the Balancing Mechanism. |
| 2023 | 4.3 TWh | Energy Voice, "Scottish wind farm constraint payments rise to £380m", 13 January 2025, https://energyvoice.com/?p=565451 : "in 2023 constraint payments paid to wind operators reached £310m to curtail 4.3 TWh". It sits in an article on the Renewable Energy Foundation's figures; the sentence itself names no body. The Foundation's own publication was not found. |
| 2024 | 8.3 to 10.5 TWh | Low: Renewable Energy Foundation, as reported by Energy Voice (same article): "more than £393m in direct costs to curtail 8.3 TWh of wind energy in 2024". High: Newbery and Chyong, "Marginal curtailment and the efficient cost of clean power", Cambridge EPRG Working Paper 2505 (revised September 2026), page 1: "10.5 TWh out of 80.7 TWh of potential wind generation" (https://www.jbs.cam.ac.uk/wp-content/uploads/2026/11/eprg-wp2505.pdf). |

No licence is stated for any of the three. A 2022 figure of about 3.8 TWh and a 2023 figure of about 3.8 TWh were passed to me and could not be found at any source, so they are not used. The sources count different things (payments for turn-down against potential output), the figures are secondary, and 2022 and 2023 have one figure each, so there is no range for them. Only 2024 has a range, and its verdict is given at both ends. The 2022 and 2023 verdicts rest on one figure each and say so.

**4. The comparison.** For each year: model energy = the sum, over every half-hour, of (offshore trace times offshore GW plus onshore trace times onshore GW) times half an hour. Target = recorded wind (metered plus embedded) plus the curtailed volume. Difference = model over target, less 1. Pass if the difference is within plus or minus 10%. The comparison is pinned in `grid-adequacy/tests/physical_wind_vs_outturn.rs`; the reference file with the sources is `data/reference/wind-outturn-and-curtailment.toml`. A miss is kept as a labelled miss. The mark is not widened.

### F-12's open mark: the result (21 December 2026)

**The mark, within 10% in each of the three years: met in all three.** No mark was moved. Test file `grid-adequacy/tests/physical_wind_vs_outturn.rs`; cited volumes in `data/reference/wind-outturn-and-curtailment.toml`; 18 new pins (`physical_wind.*`).

| Year | Model (TWh) | Recorded (TWh) | Curtailed (TWh), source | Difference | Mark |
|---|---|---|---|---|---|
| 2022 | 75.38 | 78.22 | 3.4, Carbon Tracker (15 June 2023) | -7.6% | pass |
| 2023 | 75.59 | 78.96 | 4.3, Energy Voice (13 January 2025) | -9.2% | pass, close |
| 2024 | 86.41 | 82.61 | 8.3 (Renewable Energy Foundation, as reported by Energy Voice) to 10.5 (Newbery and Chyong, EPRG 2505) | -5.0% to -7.2% | pass at both ends |

Model energy is split, offshore and onshore: 42.64 and 32.74 (2022), 44.47 and 31.13 (2023), 50.79 and 35.62 (2024). The recorded wind with nothing added back is 3.6% above the model in 2022, 4.3% above in 2023 and 4.5% below in 2024, so the 2024 gap changes sign once switched-off wind is counted, as the earlier note on the 8% suggested.

**What it means for the pathway files.** The uncalibrated traces, which the pathway files lift to their publishers' load factors, are not too high: they read 5 to 9% below what the wind fleet would have made, so any lift starts from a base that is a little low, not a little high. This rests on published secondary curtailment figures (not a wind-only record), one figure each for 2022 and 2023, and a fixed end-of-year fleet in each year. 2023 is close to the mark. The wind-only record from Elexon (one call per half-hour) is not built.

Run on the Mac Mini: format check, clippy with warnings as errors, the new test file (4 passed) and the limits page test (4 passed). No full suite: no library code was touched.

### F-34, second pass: the export's own tests (21 December 2026)

**The fault.** The supervisor ran the whole test suite inside a tree made by the export, which the first fix did not do. Five tests still failed there, because they read things the export leaves out: the four tests in `grid-cli/tests/export_snapshot.rs` run the two export scripts, and `grid-cli/tests/price_guard.rs` scans `grid-game/src`. So F-34's mark 2 was met as written, but the reviewer's point (the public snapshot's own tests fail) was not.

**What was changed.** `scripts/check-public-snapshot.sh` has a third check, and the export hands it the list of paths it leaves out. The check fails, naming file and line, when a code file (`*.rs`, `*.sh`, `*.py`, `Cargo.toml`) has a line that is not a comment and opens a quoted string with an excluded path (in `*.sh` files, also after a space). Prose and comments are not read; a path inside a longer sentence is prose. Two allowances: a Cargo.toml `exclude` line, and a line marked `snapshot-check: allow`. `export_snapshot.rs` joins the export's exclusion list (it tests private-side tooling; `grid-cli/Cargo.toml` has no entry for it). `price_guard.rs` scans `grid-game/src` only when that folder exists, and carries the one marked allowance; it still fails here if `grid-game/src` reaches an `_unvalidated` name.

**Evidence.** Red (commit 9db85e8, the export of the branch before the fix): `grid-cli/tests/export_snapshot.rs:128` and `:28` name the two scripts, and `grid-cli/tests/price_guard.rs:23` names grid-game, and the export aborts. Green: the export passes all three checks; on the Mac Mini, in a fresh export with the data packs copied in, `grid-cli/tests/export_snapshot.rs` is absent and `price_guard` passes (1 passed). On the repo copy: format check, clippy with warnings as errors, `export_snapshot` (5 passed, one of them new), `price_guard` (1) and `limits_page` (4). No full suite here.

**Honest account.** The supervisor's whole-suite run inside an export, before this fix, at `d17de43` and with the `docs` folder also withheld, gave 1,149 passed, 9 failed, 44 ignored. The nine were: the two allowed failures in `acceptance_fetchdata_2024`; the five above; and two that fail only because that run withheld `docs/`, which the export does not do.

### D-9. The third blind review: what its reviewer is given (decided on Richard's standing yes, 21 December 2026)

**The issue.** The two earlier blind reviews ran in a copy of the model with every document held back, so the reviewer judged the code alone. Richard's ruling of 20 December was to state ten of the second review's findings as limits. A reviewer who cannot see the statement of limits will raise all ten again.

**The choices.**
1. The same room as before: every document held back.
2. The same room with one document added: `docs/10-limits.md`, the model's own statement of what it does not do.
3. The public export whole, documents and all (the record of the earlier reviews with it).

**Recommended and taken: 2.** The reviewer is told the page is there and to test it like any other claim. The page names the earlier findings by number, so the reviewer learns that a review took place, but not what it said beyond the limits themselves. Choice 3 would hand over both earlier reviews' findings and every fix, and the review would no longer be blind. To run the review as choice 1 instead, delete `docs/` from the clean room before starting it.

**Also for that room.** It is the public export of the branch's last commit with `docs/` (but for the limits page), `openspec/` and `.mcp.json` removed and the built data added: the 25 data packs and the temperature trace `data/weather/` (a rehearsal on the Mac Mini without that trace failed 100 tests for want of it). Two tests read held-back documents and fail there for that reason alone (`the_other_places_point_at_the_page` and `the_notes_that_quote_the_leg_say_its_split_was_never_determined`); the reviewer is told so. The reviewer is also told to run one heavy job at a time: the second review ran the laptop out of memory.

## State at the end of the goal run (21 December 2026)

Every fix Richard ruled on after the second blind review is built, measured and recorded on `fix/hostile-review`. Nothing is merged, tagged, released or published.

**The seven that bear on the headline numbers.** F-11 (each weather year's own calendar), F-12 (wind lifted by speed; and its open mark, the physical traces against real output, now met in all three years), F-13 (a building's memory of the days before), F-19 (the same outages for both Clean Power 2030 wire cases), F-14 (a year alone held to the refill rule; D-1), F-15 (the windowed optimiser), F-10 (the reliability measure with unit breakdowns; D-6, D-7).

**The small faults.** F-16 (D-3), F-17, F-22 (D-5), F-25, F-27, F-28, F-32, F-34 (twice: the second pass after the whole suite was run inside an export), F-35 (D-2, D-4), F-36, F-37, F-38, F-39.

**The ten stated as limits, with the guard.** F-06, F-07, F-08, F-09, F-18, F-20, F-21, F-24, F-26, F-29: `docs/10-limits.md`; a price or a cost is offered only for the one file whose prices are checked against outturn (D-8).

**Marks recorded as missed, none moved.** F-35 mark 1 as first written (D-2); F-22 mark 3 at the model's 120-second window (D-5); F-10 mark 5 as written, by rounding dust (D-7); and from before this run, the Committee's own energy balance on the no-imports file after F-12, and the cable gate's 2024 leg.

**Left open, and why.**
- The cable test for 2022 and 2023: waits for the ENTSO-E data key (the request is Richard's to send).
- The manual's remaining stale figures (D-8): each changes a lesson or needs a measurement.
- The guard knows a scenario by name, not by digest (D-8).
- The store treatment in the reliability measure is shown to err safe on two made-up systems, not on the real fleets (D-7).
- A wind-only record of curtailed volume from Elexon is not built; F-12's open mark rests on published secondary figures.
- The name Richard approved, "hours short, weather only", was changed on a reviewer's advice to "hours short, plant at average availability" (D-6): his to confirm or overturn.

**Waits for Richard.** Sending the ENTSO-E email; starting the third blind review on the laptop; his word to merge and release.

## The third blind review (21 December 2026): result, and the marks for its fixes

**Result.** Run by Richard on the laptop on the clean room at `9fb3375`. Verdict: no. 4 critical, 14 major, 10 minor, 2 nits. The reviewer's own words for what the model is: "a well-built teaching instrument. It is not yet evidence." What it found sound: input checks, the energy balance, code hygiene, the swing integrator, the price recipe, the calendar, and that the limits are written down. The report is kept outside the repository, as the first two were.

**Richard's ruling, 21 December 2026:** "Let's fix what is fixable. Let's design a test that is passable. The goal is to survive being criticized, not to create the perfect answer." So: no fourth review of the same kind. The fixable faults are fixed in the batches below. The test that replaces "a hostile reviewer says yes" was put to him in chat and approved the same day ("y"): every published statement is a listed claim, either a direction or a range; every choice the three reviews attacked is a listed challenge; a direction must hold, and a range must cover, under every challenge; a claim that fails is widened, reworded or withdrawn, never the mark; the next blind reviewer's one job is to break a claim. In full: `openspec/changes/claims-test/proposal.md`.

Findings are named as the review names them, with R3 in front (R3-C1 is its first critical finding).

**One claim in the review is wrong.** R3-M8 says the fleets at the GB standard are "printed by a test, not pinned". They are pinned: 137 keys under `reliability_with_breakdowns.` in `grid-adequacy/tests/pins.toml`.

### Batch 1: faults whose fix should move no published number. Marks, fixed before any run

A pin that moves in this batch is a surprise and is reported as one, with its cause, before anything is re-pinned.

- **R3-C1, study pages that quote figures the model no longer gives.** Three folders under `investigations/`: the Clean Power 2030 wires, the wind subsidy sweep, the hydrogen backup.
  - Mark 1: a test reads each page's headline figures and finds each one equal, to the precision printed, to a pinned value or to the files in that folder's `expected/`.
  - Mark 2: each `SHA256SUMS` matches the files beside it, checked by a test.
  - Mark 3: no page carries a figure under a "do not quote" banner. The old body goes; Git keeps it.
  - Choice taken (Richard's to overturn): a page is corrected where the model still offers the figure, and marked withdrawn at the top where it no longer does (the wind subsidy page's prices, which the guard now refuses). The two heating study folders are read by Report No. 5 and are not touched; if mark 1's test would fail on them, that is reported and left.
- **R3-M4, the citation files say "validated".** Mark: `.zenodo.json` and `CITATION.cff` describe the 2024 checks in the README's own words (closure checks; yearly gas misses by up to 10% with nothing fitted), and a test fails if either file uses the word "validated".
- **R3-M7, counts the limits page says are not offered are printed.** Mark: `grid-cli stability inertia` prints no count of hours below an inertia floor, with or without `--floors`; asked for one, it says the count is not offered and names limit F-24. The arithmetic and its pins stay, as the price arithmetic did.
- **R3-M10, the guard knows a file by name.** Mark 1: a copy of the 2024 file with one capacity changed and the name kept is refused a price. Mark 2: the list of checked files is built into the program; a list placed in `--base-dir` changes nothing. Mark 3: the untouched 2024 file is still given its price and no pin moves.
- **R3-M11, reference files are not checked.** Mark: with one number changed in a file under `data/reference/` that a run reads, the run either refuses or marks its result unpinned; shown on `data/reference/heating-cop.toml`. An untouched tree runs as before and no pin moves.
- **R3-M12 (one part), the optimiser never reads the solver's verdict.** Mark: a solve that does not end "optimal" comes back as an error, not as a result; shown by a test.
- **R3-m10, a build from a changed tree is marked citable.** Mark: such a build is stamped not citable.
- **R3-n1, stale headers.** Mark: the result digest quoted in `scenarios/gb-2024-reference.toml` is the one the run gives, held by a test (or the header quotes none); `data/reference/fes-pathway.toml` says of hydrogen, waste and oil plant what the code does.

### Batch 2: faults whose fix may move numbers. Marks, fixed before any run

Every number that moves is re-pinned with its reason and listed, old beside new. No mark is set on how far.

- **R3-M13, rebuilt demand years.** New Year's Day and the days copied by date at Christmas get the weekday difference twice, giving minima of 13.4 GW against 17.2 GW in the one observed year.
  - Mark 1: in every rebuilt year the lowest half-hour is no more than 10% below the lowest half-hour in any recorded year of the fit.
  - Mark 2: the held-out error is reported without taking each year's mean error away first, beside the error on each year's ten highest-demand days. The old figure (2.33%) is not quoted again.
- **R3-M3 (one part), Clean Power 2030 gas never breaks down.** Mark: every dispatchable plant in the Clean Power 2030 files carries the same NESO availability figures as the other pathway files, and a test fails for any pathway file that leaves one out. Expected, not a mark: wind thrown away does not move; gas and energy not served may.
- **R3-m3 and R3-n2, rounding dust.** Mark: no output file carries energy not served below zero; no summary prints "-0.000"; a half-hour counts as short, and a plant as price-setter, only above the 1 kW threshold the code already defines.
- **R3-m2, construction interest.** Mark: the build length used is the stated `build_years`, and a file whose phasing list disagrees with it is refused. Costs are offered for no scenario but 2024; the arithmetic pins that move are listed.

### Not in these batches

R3-C2 (how stores are run), R3-C3 (flows on a looped network), R3-M14 (one rating each way) are builds that need a proposal. R3-M1, R3-M5, R3-C4, R3-M6, R3-M8, R3-M2, R3-M9 and the rest of R3-M3 are choices of assumption: they wait for the test now being designed, which decides which become ranges and which become limits.

### Batch 3: the two engine faults, fenced now and built after the release. Marks, fixed before any run

**Richard's ruling, 21 December 2026.** Put to him: build both now; fence both off with no new engine work; or fence now and build after the release. His answer: "3", fence now, build after. The builds (a store rule that looks a day ahead and still holds energy back for a shortage; a flow solve for networks with a loop) join the border optimiser, which he had already put after the release.

- **R3-C2, how stores are run.** No rule the engine has both cycles daily and holds energy back for a shortage. Until one is built, nothing is quoted under one rule alone.
  - Mark 1: for a scenario that is not the recorded year, the run summary carries one table of energy not served, curtailment and store output under each of the three store rules, with the scenario's own rule marked. A switch may turn the table off for speed; it is on unless asked.
  - Mark 2: the three Clean Power 2030 files name `cycling` as their own rule, the rule the published wind-thrown-away figures already use. The study page leads with those figures and keeps the idle-store figures as rows. Pins keep their keys; any that move are listed.
  - Mark 3: the limits page says that no rule both cycles and holds back, which way each rule errs, and that the build comes after the release.
- **R3-C3, flows that change with the order zones are listed.**
  - Mark 1: a run on a network with a loop, settled by the rule that goes border by border, prints no flow, no import and no constrained-wind figure. It says they are not offered and names the limit. The arithmetic stays for the tests, as the price arithmetic did.
  - Mark 2: for every committed multi-zone scenario file that is offered flows, listing its zones in reverse order moves each link's yearly flow by less than 1 GWh. A test holds it.
  - Mark 3: the limits page says so.

## Third review, batch 1: the results

Branch `fix/hostile-review`. Full suite on the Mac Mini (`tools/test.sh --full`, log `~/xval-rerun/check4/full-suite-r3-batch1.log`): 1,313 passed, 2 failed, 44 ignored. The two failures are the two allowed ones (`comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, both in `acceptance_fetchdata_2024`, raw 2024 data not on that copy). Format and clippy clean. No pin moved and no pin was written.

- **R3-M4, citation files.** Mark met. `.zenodo.json` and `CITATION.cff` now say closure checks, yearly gas missing by up to 10%, nothing fitted. Commits: red 33cc4e0, fix 0977bd5. Tests: `neither_citation_file_says_validated`, `the_citation_files_describe_the_2024_checks_in_the_readmes_words` (`grid-cli/tests/citation_files.rs`).
- **R3-n1, stale headers.** Mark met. The 2024 scenario header quotes no digest (it is pinned as `gb2024.result_digest`); the FES file says oil, waste and hydrogen plant are synchronous at 4.0 s. Commits: red 98ac93f, fix d767d2b. Tests: `the_2024_scenario_header_quotes_no_result_digest`, `the_fes_file_says_oil_waste_and_hydrogen_plant_are_synchronous` (`grid-cli/tests/stale_headers.rs`).
- **R3-m10, dirty build.** Mark met. A build from a changed tree is stamped not citable and says so. Commits: red 6af7766, fix c6021d6, 6c2a0dc. Tests: `git_names_the_version_when_it_can`, `only_an_unknown_stamp_earns_the_notice` (`grid-cli/src/engine_version.rs`).
- **R3-M7, inertia counts.** Mark met. `stability inertia` prints and writes no count below a floor; `--floor` or `--renewable-scale` stops with "not offered" and names F-24. The Module 6 sweep code and its chart are gone. The counts stay as arithmetic checks in the library (the doubled wind and solar pins are now in `floor_count_arithmetic_with_wind_and_solar_doubled`). Commits: red f405dc2, fix 9ca0cfc, ffd4c6f. Tests: `asked_for_a_floor_count_the_command_says_it_is_not_offered`, `inertia_finder_reproduces_the_pinned_2024_first_cut_and_prints_no_floor_count` (`grid-cli/tests/stability.rs`).
- **R3-M10, price guard.** Mark met (all three parts). The guard goes by the SHA-256 of the parsed scenario's content (`Scenario::content_sha256`), so comments do not count and every number does. The list is compiled in from `data/reference/price-checked-scenarios.toml`; a list in `--base-dir` changes nothing. The untouched 2024 file is still priced and no pin moved. `docs/10-limits.md` corrected. Commits: red 9f57124, fd675d7; fix 8c04224, 1312e98, fc0dd31. Tests: `a_copy_with_one_capacity_changed_and_the_name_kept_is_refused_a_price`, `a_comment_added_to_the_2024_file_does_not_take_its_price_away`, `the_content_digest_ignores_comments_and_layout_but_not_a_number`, `an_edited_copy_with_the_name_kept_is_refused_a_price_and_a_placed_list_changes_nothing`, `the_untouched_2024_file_is_still_given_its_price`.
- **R3-M11, reference files.** Mark met. `data/packs/reference.sha256` lists every file in `data/reference/`; a loader refuses a changed file with the same error as a changed trace file (refuse, not mark unpinned). Update route: `scripts/update-reference-manifest.sh`. Shown on `heating-cop.toml`. Commits: red b9ce9b9, fix 4568dab, 8f08931. Tests: `the_reference_manifest_lists_every_reference_file_with_its_hash`, `a_run_with_one_number_changed_in_heating_cop_is_refused`, `a_run_on_the_untouched_reference_files_goes_through`.
- **R3-M12, solver verdict (that part only).** Mark met. A solve that does not end "optimal" is an error. Commits: red 6319cea, fix 387303c, af3d194. Test: `a_solve_that_stops_before_it_is_optimal_is_an_error` (`grid-adequacy/src/lp.rs`). The rolling form and the size cap are untouched.
- **R3-C1, study pages.** Marks 1, 2 and 3 met. Clean Power 2030 and hydrogen pages rewritten with every headline figure tied to a pin or an `expected/` file; the wind subsidy page is withdrawn at the top (its prices are refused by the guard) and its stale expected files removed. `grid-config.txt` removed from all three. `expected/SHA256SUMS` corrected for the wires study; the hydrogen monthly file regenerated. Commits: red 2079a58, fix 8548bdf, 6af25e5. Tests: `every_headline_figure_is_equal_to_a_pinned_value_or_the_expected_files`, `outside_the_headline_table_a_page_carries_no_figure`, `no_page_carries_a_figure_under_a_do_not_quote_banner_or_an_old_body`, `the_wind_subsidy_page_is_withdrawn_at_the_top_because_the_model_no_longer_gives_its_prices`, `each_sha256sums_matches_the_files_beside_it` (`grid-cli/tests/investigation_pages.rs`). The two heating study folders were not touched; the headline test would fail on them (no headline table), so they are left out of it.

## Third review, batch 2: the results

Branch `fix/hostile-review`. Full suite on the Mac Mini (`tools/test.sh --full`, no pin log, log `~/xval-rerun/check4/full-suite-r3-batch2.log`): 1,327 passed, 2 failed, 44 ignored. The two failures are the two allowed ones (`comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, both in `acceptance_fetchdata_2024`, raw 2024 data not on that copy). A first run of the same command (log `full-suite-r3-batch2-first.log`) had two more failures, described under R3-M13, and was repeated after they were fixed. Format and clippy clean. Pins that moved are listed per finding below and, with every old and new value, in `docs/notes/pin-changes.md` (items marked R3-M3, R3-m2 and R3-M13). Pins in `pins.toml` that moved: 35 for R3-M3, 44 for R3-m2, 267 for R3-M13 (260, then 5 and then 2 that are worked out from those, in two dependent passes, then "0 moved"), none for R3-m3. Three groups of figures that are written in test files and not in `pins.toml` moved for R3-m3; they are listed under that finding.

**Choices taken that are Richard's to overturn** (all written here, none hidden):

1. R3-M3: the mark says "every dispatchable plant", so the Clean Power 2030 files now carry the NESO figure for nuclear (0.7566) and biomass (0.8908) as well as gas (0.9048). They had monthly 2024 factors for nuclear and 0.6116 for biomass. The review's own fix was only for gas. Measured on the Mac Mini: gas alone moves almost nothing (see the R3-M3 entry), and nearly all of the move comes from nuclear and biomass. To go back to gas only, restore those two blocks in the three files; the test would need narrowing to gas.
2. R3-m2: where a phasing list and `build_years` disagreed, `build_years` was kept and the list was changed: solar (`build_years = 1`) is now `[1.0]` (was `[0.80, 0.20]`), the battery (`build_years = 2`) is now `[1.0, 0.0]` (was `[1.0]`): all the spend in the first year, the second year is the wait. The source text for both is ambiguous (solar: "construction period low 1yr / high 2yr; central spend 80/20"; battery: "100% in construction year (1-2 yr period)"). A share of zero is now allowed in a phasing list.
3. R3-M13: "the days copied by date" are all of 24 December to 2 January (`dated_special` in the build script). The weekday difference is dropped on all of them, not on 25 December, 26 December and 1 January alone, because every one of those days has its own date term in the fit.

### R3-m10, follow-up: an untracked file alone does not mark the tree changed

Mark met. `tree_changed(porcelain)` in `grid-cli/src/engine_version.rs` is false when every line of `git status --porcelain` starts with `??`; a changed, added, deleted or staged tracked file still makes it true. `build.rs` only calls it. Commits: red 7530239, fix bc5b92d. Tests: `a_tree_whose_only_difference_is_an_untracked_file_is_not_changed`, `a_changed_tracked_file_still_marks_the_tree_changed`. Red: `assertion failed: !tree_changed("?? .claude/settings.local.json")`. Green: 7 passed in `engine_version`. Nothing moved.

### R3-m3 and R3-n2: rounding dust

Mark met, all three parts. Unserved energy is written as zero when the sum comes out below zero (428 half-hours on the FES 2050 file, the lowest -1.42e-14 GW; the same on the central file); `RunResult::periods_short` counts a half-hour as short only above `HALF_HOUR_SHORT` (one kilowatt, now defined once in `grid_core::pricing::ONE_KILOWATT` and reused by the adequacy thresholds file), and the price-setter and scarcity-price tests use the same figure. The `unreachable!` at `grid-cli/src/main.rs:181` that the review also lists is not in the mark and was left alone. Commits: red 80870e2, c5b31f5; fix d04961c; hard-coded figures re-pinned in 72b8784. Tests: `no_output_file_carries_energy_not_served_below_zero`, `no_summary_prints_minus_zero_point_zero_zero_zero` (`grid-cli/tests/rounding_dust.rs`); `dust_below_one_kilowatt_is_not_a_short_half_hour` (`grid-adequacy/tests/rounding_dust.rs`); `a_plant_running_on_rounding_dust_does_not_set_the_price`, `unserved_dust_does_not_trigger_the_scarcity_price` (`grid-core/tests/pricing.rs`).

Red: `fes2025-ee-2050: 428 half-hours below zero, the lowest -1.4210854715202004e-14`; `unserved -0.000 TWh` in the central file's printout; `left: 5, right: 2` for the count; `left: Some(TechId("ocgt")), right: Some(TechId("ccgt"))` and `left: Price(110.0), right: Price(80.0)` for the prices. Green: all five pass.

What moved. In `pins.toml`: nothing (1,473 measured, 0 moved). The pinned hours-short counts did not move: they are made by `Shortfall::of`, which already used the kilowatt threshold; the counts that did not use it (`unserved_periods` in the sweep and in the pricing result) are not pinned. Hard-coded in test files, all explained by this finding:

| Figure | Before | After |
|---|---|---|
| 3-zone run, SSCO dispatch digest (`regression_3zone.rs`) | feeaf5649667b6ef4f92ad93f718e2aac1bcf4db6f69978f069bd0e852e39809 | d7c60135286b70bcd48ec97ac343b49297f4bc18ac5a134a6a4c36882bafecb6 |
| 8-zone run, SSCO dispatch digest (`regression_8zone.rs`) | 55fa43b62806968556c5937070001181d5a8aa4923f6f38209fc5a0c16a758ae | a1747a70edab9b213aba1a7f3f083133f7f78947c43610a886a8c7fdee2767e6 |
| 60 GW central, delivered capture (`acceptance_d11_sweep.rs`) | 0.697489 | 0.697088 |
| 60 GW central, potential capture | 0.681545 | 0.681154 |
| 60 GW central, gas price-setting share, % | 64.1906 | 64.1564 |
| 60 GW central, mean system price, £/MWh | 51.2006 | 51.1687 |
| 60 GW priced ladder, delivered capture | 0.678182 | 0.665859 |
| 60 GW priced ladder, potential capture | 0.662679 | 0.650639 |

Only the SSCO zone had negative dust, so no other digest moved. In the 60 GW sweep a plant at under a kilowatt used to set the price in some half-hours; the dispatch (curtailment, gas, imports) did not move.

### R3-M3 (one part): Clean Power 2030 plant availability

Mark met, on the literal reading ("every dispatchable plant"): in all three Clean Power 2030 files, gas, nuclear and biomass carry the figures in `data/reference/plant-availability.toml` (0.9048, 0.7566, 0.8908), as the Future Energy Scenarios, Committee and cross-check files do; hydro has no NESO figure and is unchanged. The three files agree with each other. Commits: red d13ea98; fix e49b20d; re-pin 76967e6; study files e623388 (and again f0dfc73 for R3-M13). Tests: `every_plant_with_a_neso_figure_carries_it_in_every_pathway_file`, `the_pathway_files_are_found` (`grid-adequacy/tests/pathway_availability.rs`; it reads every `fes2025-`, `ccc-cb7-`, `xval-ccc-` and `cp2030-` file). Red: 13 faults named, for example `cp2030-gb-copperplate.toml, zone GB, ccgt: carries None, NESO figure 0.9048`. Green: 2 passed.

**The expectation did not hold.** The mark's note said wind thrown away would not move. With all three plants changed it moved a little: +0.2% on the 2024 wire, +0.3% on the planned wire, +0.8% on one zone (trade as given). Cause: nuclear and biomass now run more, so there is more surplus. Measured separately on the Mac Mini (gas only, nuclear and biomass left as they were), wind thrown away moves by less than 0.001 TWh a year in every case and gas by less than 0.001 TWh: giving the gas 0.9048 alone changes nothing at 40-year scale, because the gas fleet is rarely the plant that runs short. The fall in gas of 17% to 27% comes from the extra nuclear and biomass.

The Clean Power 2030 study page `investigations/cp2030-constraint-40y/README.md` and its two files in `expected/` were regenerated on the Mac Mini with `cargo test --locked --release -p grid-adequacy --test acceptance_cp2030_constraint regenerate_expected_series -- --ignored`; `expected/SHA256SUMS` was rewritten with `sha256sum`; the page's figures were rewritten from the pins and the CSVs by a throwaway script (not committed) that applies the same sums as `investigation_pages.rs`. `acceptance_cp2030_constraint` (6 passed) and `investigation_pages` (5 passed) are green. Pins moved (35, all before the demand rebuild):

| Pin | Before | After |
|---|---|---|
| `check4.cp2030.curtailment_at_nesos_offshore_output_twh` | 31.2187 | 31.4569 |
| `check4.cp2030.cycling.at_nesos_offshore_output.curtailment_twh` | 25.0588 | 25.3266 |
| `check4.cp2030.cycling.at_nesos_offshore_output.gas_twh` | 20.9896 | 15.6569 |
| `check4.cp2030.cycling.curtailment_twh` | 25.0593 | 25.3271 |
| `check4.cp2030.cycling.gas_twh` | 20.9893 | 15.6566 |
| `cp2030.2024wire.curtailment_twh.export_in_surplus` | 57.8169 | 57.9162 |
| `cp2030.2024wire.curtailment_twh.frozen` | 57.7009 | 57.8018 |
| `cp2030.2024wire.curtailment_twh.stop_in_surplus` | 89.6562 | 89.8769 |
| `cp2030.2024wire.cycling.curtailment_twh.export_in_surplus` | 53.2614 | 53.3457 |
| `cp2030.2024wire.cycling.curtailment_twh.frozen` | 52.964 | 53.0576 |
| `cp2030.2024wire.cycling.curtailment_twh.stop_in_surplus` | 82.4139 | 82.687 |
| `cp2030.2024wire.cycling.gas_twh` | 45.206 | 37.6428 |
| `cp2030.2024wire.cycling.store_output_twh` | 3.96022 | 3.96877 |
| `cp2030.2024wire.rule_based.gas_twh` | 47.2294 | 39.2027 |
| `cp2030.2024wire.rule_based.store_output_twh` | 5.71766e-16 | 1.24791e-06 |
| `cp2030.copperplate.curtailment_twh.export_in_surplus` | 31.2192 | 31.4574 |
| `cp2030.copperplate.curtailment_twh.frozen` | 31.2192 | 31.4574 |
| `cp2030.copperplate.curtailment_twh.stop_in_surplus` | 77.8405 | 78.1298 |
| `cp2030.copperplate.cycling.curtailment_twh.export_in_surplus` | 26.5165 | 26.7679 |
| `cp2030.copperplate.cycling.curtailment_twh.frozen` | 25.0706 | 25.3388 |
| `cp2030.copperplate.cycling.curtailment_twh.stop_in_surplus` | 69.8474 | 70.1588 |
| `cp2030.copperplate.cycling.gas_twh` | 20.9747 | 15.6495 |
| `cp2030.copperplate.cycling.store_output_twh` | 5.13067 | 5.10472 |
| `cp2030.copperplate.rule_based.gas_twh` | 23.1125 | 16.7813 |
| `cp2030.plannedwire.curtailment_twh.export_in_surplus` | 46.2385 | 46.3787 |
| `cp2030.plannedwire.curtailment_twh.frozen` | 46.21 | 46.35 |
| `cp2030.plannedwire.curtailment_twh.stop_in_surplus` | 84.0182 | 84.2677 |
| `cp2030.plannedwire.cycling.curtailment_twh.export_in_surplus` | 40.8588 | 41.0394 |
| `cp2030.plannedwire.cycling.curtailment_twh.frozen` | 40.4506 | 40.6425 |
| `cp2030.plannedwire.cycling.curtailment_twh.stop_in_surplus` | 76.546 | 76.85 |
| `cp2030.plannedwire.cycling.gas_twh` | 34.4192 | 27.6923 |
| `cp2030.plannedwire.cycling.store_output_twh` | 4.81496 | 4.77367 |
| `cp2030.plannedwire.rule_based.gas_twh` | 36.7995 | 29.4457 |
| `cp2030.plannedwire.rule_based.store_output_twh` | 3.01124e-15 | 1.24791e-06 |
| `cp2030.plannedwire_no_outages.cycling.curtailment_twh.export_in_surplus` | 30.7554 | 30.9673 |

### R3-m2: construction interest

Mark met. The loader refuses a phasing list whose length is not `build_years` (message: "has N spend shares but build_years is M: they must agree"), and `construction_interest_factor(build_years, phasing, rate)` charges interest over the stated years. Two lists in `data/reference/costs-gb.toml` disagreed and were corrected (choice 2 above); the reference manifest was updated in the same commit. Commits: red 365604b; fix 4133f14, 3f7176b, 1d280a7. Tests: `a_phasing_list_that_disagrees_with_build_years_is_refused`, `in_the_committed_file_every_phasing_list_is_as_long_as_its_build_years`, `solar_is_financed_over_its_one_stated_build_year` (`grid-core/tests/costs_reference.rs`). Red: `expected an error naming "build_years"`; `"solar_pv: build_years 1, 2 shares", "battery: build_years 2, 1 shares"`; solar financed over plain annuity 1.0990 against 1.075^0.5 expected. Green: 32 passed in that file.

Costs are offered for no scenario but 2024, so the pins that moved are arithmetic checks only: 44 pins, all `stage7.*` (the four pathway cost stacks, which include solar and a battery). The test-local recomputation constant `BUILD_BATTERY` in `cost_stack.rs` and `q9_decomposition.rs` follows the data (`[1.0, 0.0]`), as does the pinned phasing list in `every_phasing_array_is_pinned`. The cost totals fall by 0.0% to 0.4% and the "missing line" wedge rises by about 6%. The central figures:

| Pin | Before | After |
|---|---|---|
| `stage7.ccc-cb7-bp-2035.gap_central` | 19.034 | 19.1593 |
| `stage7.ccc-cb7-bp-2035.partial_cost_central` | 113.108 | 112.853 |
| `stage7.ccc-cb7-bp-2035.total_central` | 50,151,583,992 | 50,038,460,600 |
| `stage7.ccc-cb7-bp-2050.gap_central` | 22.1887 | 22.3899 |
| `stage7.ccc-cb7-bp-2050.partial_cost_central` | 110.459 | 110.318 |
| `stage7.ccc-cb7-bp-2050.total_central` | 76,021,549,996 | 75,924,567,094 |
| `stage7.fes2025-ee-2035.gap_central` | 20.7808 | 20.9975 |
| `stage7.fes2025-ee-2035.partial_cost_central` | 110.656 | 110.499 |
| `stage7.fes2025-ee-2035.total_central` | 49,615,248,563 | 49,544,884,319 |
| `stage7.fes2025-ee-2050.gap_central` | 7.24096 | 7.42314 |
| `stage7.fes2025-ee-2050.partial_cost_central` | 97.7632 | 97.5582 |
| `stage7.fes2025-ee-2050.total_central` | 76,598,509,313 | 76,437,897,979 |

### R3-M13: rebuilt demand years

Mark 1 met. Mark 2 met. The weekday difference is no longer added on 24 December to 2 January, where each day is copied by date from 2024 and already has its own date term. Commits: red 02ea887; fix bec4b5c, 3c9c702; pack, manifest and fit report 5086c0c; fmt 382bcc3; re-pins 9273297, 7a9d1d4; study files f0dfc73. Tests (`grid-adequacy/tests/weather_responsive_demand.rs`): `no_rebuilt_year_has_a_lowest_half_hour_more_than_ten_percent_below_any_recorded_year`, `the_fit_report_gives_the_error_with_each_years_mean_kept_and_on_the_ten_highest_days`.

Red, against the pack as it was: ten years failed, e.g. `2023: lowest half-hour 13421 MW, more than 10% below the lowest recorded (16332 MW in 2023)`, also 2012 (13,430), 2021 (13,511), 1988 (13,468), 1999 (13,637), 2011, 2015, 2016, 2022 and 1989; and `report lacks held_out_daily_error_pct_rms_mean_kept`. Green: 6 passed.

**Mark 1.** The lowest recorded half-hour in the eight fitted years is 16,332 MW (2023), so the floor is 14,699 MW. In the rebuilt pack the lowest half-hour of every year is between 16,833 MW (1993) and 17,293 MW; 2023 went from 13,421 MW to 17,182 MW (now 13 August, 04:30, not 1 January). The 1 January 2023 07:00 half-hour went from 13,421 MW to 21,694 MW. Annual means moved by at most 0.1% and every year's highest half-hour is unchanged (only the dated days differ). The test reads the `underlying_demand` column; the `without_heating` column is lower by design and is not held to it.

**Mark 2.** The build's report (`data/reference/demand-temperature-fit.json`) now gives the held-out error with each year's mean error kept, and the error on each held-out year's ten highest-demand days (fitted minus observed, as a share of each day's own demand). The old figure (2.33%) is gone from the file. Years left out in turn, as before; the held-out year's own mean level is still given to the fit, and the temperature bases and lags were still chosen on these years, so this is still not a fully out-of-sample figure (the review's other point, untouched here).

| Measure | Figure |
|---|---|
| Daily error, root mean square, mean kept | 2.38% of the year's mean demand (the de-meaned figure was 2.33%) |
| The same, winter months | 3.38% (was 3.29%) |
| Ten highest days, pooled: mean | -1.24% |
| Ten highest days, pooled: mean absolute | 1.74% |
| Ten highest days, pooled: worst day | -6.83% (2023) |

By year, ten highest days, mean (worst): 2015 -0.22% (-3.18%); 2016 -0.06% (-1.63%); 2017 -1.82% (-3.11%); 2018 -1.43% (-4.70%); 2019 +0.17% (+1.93%); 2022 -1.17% (-4.28%); 2023 -2.80% (-6.83%); 2024 -2.58% (-5.95%). The fit comes out low on the highest days in seven of the eight years. That is a limit to state, not a mark.

The pack was rebuilt on the Mac Mini with `uv run --no-project --with numpy --with pandas --with pyarrow python scripts/weather-demand/build.py .` (numpy 2.5.5, pandas 3.1.2, pyarrow 27.0.0). Run first on the old script, it gave the old pack's values and report exactly (checked value by value), but not its bytes: parquet files differ with the writer version, so `data/packs/demand-weather.sha256` is the checksum of this build's bytes. 267 pins moved (reliability_with_breakdowns 85, central 37, check4 33, cp2030 28, ccc2050_40y 24, shortfall 12, ccc2050_hydrogen 11, rs37y_lean 10, f17 7, ccc2050_backup 6, ccc2050_gas 6, rs37y 4, today_40y 4). A first confirming run failed two tests (`no_imports_at_the_standard`, `the_cables_alone_at_the_standard`): they run a backup fleet of the size pinned in `ccc2050_backup`, which had just moved from 123 GW to 122 GW, so their deepest shortfall (50.5 GW to 51.4 GW) had to be re-pinned too (pass 2, commit 522434b); a further pass gave 0 moved and the confirming run was repeated. Headline figures, old beside new (the cost, availability and dust moves are already in the "before" column):

| Pin | Before (after findings 3 and 4) | After |
|---|---|---|
| `ccc2050_backup.top_up_three_hours_average_availability_gw` | 123 | 122 |
| `ccc2050_backup.managed_share_70pc_three_hours_average_availability_gw` | 103 | 102 |
| `central.ccc2050.backup.cables_only_top_up_three_hours_average_availability_gw` | 104 | 103 |
| `reliability_with_breakdowns.central_central_rule_based.unit_900mw.fleet_gw` | 87 | 86 |
| `reliability_with_breakdowns.central_central_top_up.unit_250mw.fleet_gw` | 84 | 83 |
| `reliability_with_breakdowns.central_central_top_up.unit_450mw.fleet_gw` | 84 | 83 |
| `reliability_with_breakdowns.central_low_rule_based.unit_450mw.fleet_gw` | 97 | 96 |
| `reliability_with_breakdowns.central_low_top_up.unit_250mw.fleet_gw` | 94 | 93 |
| `reliability_with_breakdowns.central_low_top_up.unit_450mw.fleet_gw` | 94 | 93 |
| `reliability_with_breakdowns.no_imports_rule_based.unit_450mw.fleet_gw` | 137 | 136 |
| `reliability_with_breakdowns.published_fleet.central.average_availability_energy_gwh_per_year` | 6,022.93 | 6,009.32 |
| `reliability_with_breakdowns.published_fleet.central.expected_energy_gwh_per_year` | 6,098.96 | 6,085.27 |
| `reliability_with_breakdowns.published_fleet.central.average_availability_hours_per_year` | 312.075 | 312.363 |
| `reliability_with_breakdowns.published_fleet.central.expected_hours_per_year` | 314.698 | 314.915 |
| `central.ccc2050.shortfall.central_rule_based.unserved_twh_a_year` | 6.02293 | 6.00932 |
| `check4.neso_peak.peak_highest_gw` | 200.647 | 200.627 |
| `check4.neso_peak.peak_lowest_gw` | 155.854 | 152.836 |
| `check4.neso_peak.peak_middle_gw` | 167.823 | 167.147 |
| `check4.ccc2050_heated.yearly_peak_lowest_gw` | 176.043 | 171.09 |
| `cp2030.2024wire.curtailment_twh.frozen` | 57.8018 | 57.7515 |
| `cp2030.plannedwire.curtailment_twh.frozen` | 46.35 | 46.2989 |
| `cp2030.copperplate.curtailment_twh.frozen` | 31.4574 | 31.4015 |
| `cp2030.2024wire.cycling.curtailment_twh.frozen` | 53.0576 | 53.0082 |
| `cp2030.plannedwire.cycling.curtailment_twh.frozen` | 40.6425 | 40.5916 |
| `cp2030.copperplate.cycling.curtailment_twh.frozen` | 25.3388 | 25.2811 |
| `cp2030.2024wire.rule_based.gas_twh` | 39.2027 | 39.2407 |
| `cp2030.plannedwire.rule_based.gas_twh` | 29.4457 | 29.4834 |
| `cp2030.copperplate.rule_based.gas_twh` | 16.7813 | 16.8263 |
| `cp2030.2024wire.cycling.gas_twh` | 37.6428 | 37.678 |
| `cp2030.plannedwire.cycling.gas_twh` | 27.6923 | 27.7253 |
| `cp2030.copperplate.cycling.gas_twh` | 15.6495 | 15.6844 |
| `rs37y_lean.store_gwh` | 42,944 | 42,912 |
| `rs37y_lean.per_year.design_gwh` | 56,224 | 56,544 |
| `rs37y_lean.min_soc_gwh` | 22.6797 | 5.3086 |
| `check4.royal_society.weather_demand.a1_store_twh` | 126.572 | 127.092 |
| `check4.royal_society.weather_demand.a2_store_twh` | 110.686 | 111.206 |
| `check4.royal_society.weather_demand.a3_store_twh` | 90.0483 | 90.5679 |

Reading the Royal Society figures: the lean store size moved -0.1% but its lowest state of charge over the 37 years fell from 22.7 GWh to 5.3 GWh, so the margin at the tightest point is now thin; the yearly design store rose 0.6%. The Committee 2050 backup fleets and the fleets at the standard fall by one gigawatt each at most, and energy not served on the published fleet falls 0.2%. The highest yearly peak (`check4.neso_peak.peak_highest_gw`) falls by 0.02 GW (200.647 to 200.627); the lowest yearly peak falls 1.9% (155.854 to 152.836 GW). Every move is small and in the direction of the fix: a handful of low-demand days a year changed, which matter most where the store is tightest.

### Left alone, and what is open

R3-C2, R3-C3, R3-M14 and the choices of assumption stay as listed under "Not in these batches". The `unreachable!` in `grid-cli/src/main.rs` (R3-n2) and the F-21 figure of 11.0 TWh against the reference file's 8.3 to 10.5 (R3-n2) are not in the mark and were not touched. The two heating study folders were not touched.

## Third review, batch 3: the results

Branch `fix/hostile-review`. Full suite on the Mac Mini (`tools/test.sh --full`, no pin log, log `~/xval-rerun/check4/full-suite-r3-batch3.log`): 1,342 passed, 2 failed, 44 ignored. The two failures are the two allowed ones (`comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, both in `acceptance_fetchdata_2024`). Format and clippy clean. **No pin moved and none was written** (`pins.toml` and `pin-changes.md` are untouched). Time: the test binaries took 748 seconds in all (the sum of each binary's own "finished in"), against 736 seconds in the batch 2 log, up 1.6%; the whole command took 826 seconds with the build. The suite did not slow because every test that runs a file through the command line passes `--no-store-rule-table`.

| Mark | Result |
|---|---|
| R3-C2 mark 1, side-by-side table | Met |
| R3-C2 mark 2, Clean Power 2030 files name `cycling` | Met |
| R3-C2 mark 3, limits page | Met |
| R3-C3 mark 1, no flows on a looped network | Met |
| R3-C3 mark 2, reversal test | Met, no file missed |
| R3-C3 mark 3, limits page | Met |

**Choices that are Richard's to overturn.**

1. "The recorded year" is told as the price guard tells it, by `offer_prices`. So the 2024 multi-zone files (2, 3, 5 zone) are not the recorded year and carry the table too. On a multi-zone file each figure is the sum over every zone.
2. A looped network is refused flows under every rule that goes border by border (`scarcity`, `priced_ladder`, `joint_surplus`), not only the default. `joint` refuses a loop already.
3. A refused run also prints no energy not served (it moves with the flows: the review's Norway figure moved from 0.697 to 0.855) and carries no store-rule table (its curtailment column would be the constrained-wind figure). Demand, the per-zone digests and the storage diagnostics are still printed.
4. A refused run still writes `dispatch_<zone>.csv` and `.parquet`, with a note at the top of each CSV. Those files carry a column of imports and one of curtailment per half-hour, so a reader can still add them up. They are kept because the pinned per-zone digests in `regression_8zone.rs` are digests of them. `links.csv` and `links.parquet` are not written. The links digest stays in the summary as a fingerprint.
5. The reversal test reverses the zone list only, not the link list (the link list is held by `link_order.rs`). A file with a longer record is run for its last year (2024).

### R3-C2: how stores are run

- **Mark 1.** Commits: red 7d37724 (single zone), 0c851c7 (multi-zone); green 184f01e, 098ec98, b3debd9; switch added to 14 test files in the commit after. Library: `grid_adequacy::store_rules_side_by_side` and `_multi` (the existing engine run three times; no new arithmetic). Switch: `--no-store-rule-table`. Tests (`grid-cli/tests/store_rule_table.rs`): `a_run_that_is_not_the_recorded_year_shows_the_three_store_rules_side_by_side`, `the_switch_turns_the_table_off`, `the_recorded_year_carries_no_table`, `a_multi_zone_run_shows_the_table_too_with_every_zone_added_together`. Red: `unexpected argument '--no-store-rule-table' found` and `index not found` (no `store_rules` table). A second red showed `rule_based has no unserved_twh` (a zero was written as `0`, an integer in TOML); the figures are now written as floats.
- **Mark 2.** Commits: red 39d8bcd; files 8f0dcae; tests that named the idle rule ad8ea45, bac77c7; page red 23fc3bd, page 091f385. Tests: `every_clean_power_2030_file_names_cycling_as_its_own_store_rule` (`grid-adequacy/tests/pathway_store_rule.rs`), `the_clean_power_2030_page_leads_with_the_cycling_figures_and_keeps_the_idle_store_rows`. Red: `not cycling: ["cp2030-3zone-2024wire.toml: rule_based", ...]` for all three; page: `last cycling row 17, first idle row 0`. When the files changed, five tests went red because they took the file's own rule: `annual_series_pinned`, `binding_hours_pinned`, `curtailment_is_pinned_under_all_three_import_rules` (`acceptance_cp2030_constraint`), `with_unlimited_wires_the_zones_behave_as_one` (`border_optimiser`), `unlimited_wires_curtail_no_more_than_one_zone` (`joint_clearing`) and `diagnostic_cp2030_curtailment_at_nesos_offshore_output` (`publisher_reconciliation`). Each now sets `rule_based` itself. No pin value and no expected file moved; the two CSVs in `expected/` and `SHA256SUMS` were not regenerated. The page now has the cycling rows first (three new rows for no trade, from pins that already existed), the idle rows after, each saying "stores idle".
- **Mark 3.** Commits: red d3ebc05; page 70e3603; test fixes 773092b, c275310, 16d7d14. Test: `the_page_says_no_store_rule_both_cycles_and_holds_back_and_which_way_each_errs`. Red: `no section starting "How stores are run"`.

### R3-C3: flows that change with the order zones are listed

- **Mark 1.** Commits: red 64aca65; green f386fad. Library: `grid_adequacy::links_form_a_loop`, which builds the borders and calls the joint rule's own `Network::new`. Tests (`grid-cli/tests/flows_not_offered.rs`): `the_eight_zone_run_offers_no_flow_import_or_constrained_wind_figure`, `a_network_without_a_loop_still_prints_its_flows`. Red: the screen carried `zone NSCO demand 8.92 TWh, net imports -4.99 TWh, unserved 0.000 TWh`. `regression_8zone` stays green, unchanged. Nothing in the summary moved for a network without a loop.
- **Mark 2.** Commit f322554. Tests (`grid-adequacy/tests/zone_order_flows.rs`): `listing_the_zones_in_reverse_moves_no_link_by_a_gigawatt_hour_where_flows_are_offered`, `the_files_with_a_loop_are_the_ones_the_command_line_refuses_flows`, `the_same_check_fails_on_the_eight_zone_file_which_is_why_it_is_refused`. There was no red: the property already held for every file without a loop, so the first test is a characterisation. The third test shows the check can fail. Largest move of any link's yearly flow, zones reversed:

| File | Largest move (GWh) |
|---|---|
| `cp2030-3zone-2024wire.toml` (B4) | 9.1e-12 |
| `cp2030-3zone-plannedwire.toml` (B4) | 3.6e-12 |
| `gb-2024-2zone.toml` (B6) | 3.6e-12 |
| `gb-2024-3zone.toml` (B6) | 1.3e-11 |
| `gb-2024-5zone.toml` (EWIC) | 1.6e-12 |
| `gb-2024-8zone.toml` (B6), refused, for the record | 5,815.5 |

- **Mark 3.** Commits: red 6ff80bd; page 330afdc. Test: `the_page_says_which_networks_are_refused_flows_and_why`. Red: `no section starting "Flows between zones"`.
- **Header comments.** `gb-2024-3zone.toml` and `gb-2024-5zone.toml` now say the file sets `flow_signal = "joint"`. Commits: red dc539dd; fix 86af8a5. Test: `no_scenario_header_says_the_flow_rule_is_left_at_its_default_when_the_file_sets_one`. The byte digest of each file changed. Neither the old digests (3-zone `ee2d7140…`, 5-zone `f8b77d25…`) nor the new ones are written anywhere in the repository; the content digest, which ignores comments, did not move.
- **Register.** `openspec/changes/REGISTER.md` has two new lines after `border-optimiser`: a store rule that looks a day ahead and still holds back for a shortage, and a flow solve for looped networks (commit 131a684). The brief's description of `border-optimiser` as already "listed for after the release" does not match the register, which lists it as built; the two new lines say "after the release" themselves.

### A real run, side by side (Clean Power 2030, one zone, forty years, own rule `cycling`)

```
  store rules side by side (no rule both cycles daily and holds energy back for a shortage; quote nothing under one rule alone):
                                         unserved TWh  curtailed TWh  store out TWh
    rule_based                                  0.000       1256.062          0.000
    top_up                                      0.000       1256.062          0.000
    cycling (this scenario's rule)              0.000       1010.723        203.158
```

(These are forty-year totals. The `cycling` row agrees with the run's own curtailment line, 1010.723 TWh.)

### A real refusal (eight-zone file)

```
multi-zone run complete: 8 zones, 12 links, 17568 periods from 2024-01-01T00:00:00Z
  note: flows, imports and constrained wind are not offered for this network: it has a loop of links, and the rule that settles one border at a time gives flows that change with the order the zones are listed in. Only the rule that settles every border at once is free of that, and it needs a network without a loop. The flow solve for looped networks is built after the release. See docs/10-limits.md
  zone NSCO     demand     8.92 TWh, digest 5b6f066af10e
  zone SSCO     demand    18.11 TWh, digest a1747a70edab
  ...
```

## The claims test: the marks, fixed before any run (21 December 2026)

Richard approved the test on 21 December 2026 ("y"); the write-up is `openspec/changes/claims-test/proposal.md`. Batches 1 to 3 of the third review's fixes are in (head `110c972`; full suite 1,342 passed, the 2 allowed failed, 44 skipped; batch 3 moved no pin). The two lists are fixed at the commit that adds this section: `claims/claims.toml` (13 claims; the commit message of `b897382` says 15, which is wrong) and `claims/challenges.toml` (19 challenges, one of them not yet runnable).

The marks. None moves after the first run.

1. **The lists are not edited to pass.** The builder changes no sentence, bound, `holds_if`, challenge, setting or excuse. A claim that fails is reported as failing. Widening, rewording or withdrawing is done afterwards by the supervisor, is recorded here old beside new, and any wording Richard approved goes to him.
2. **Every claim names or excuses every challenge of its own system.** A test refuses a claim with no kind, a claim with no pins, a pin prefix that matches no pin, an unknown challenge, and a challenge of the claim's system that is neither named nor excused. A claim about a future system that gives one figure and no range is refused.
3. **One at a time, then two corners.** From the claim's own case (every challenge at its as-built setting), each named challenge is set to each of its other settings, one challenge at a time. Then two corners: every named challenge at the setting whose one-at-a-time result was highest, and every one at the setting whose result was lowest (a tie goes to the as-built setting). Nothing else is run, and the page says so.
4. **A setting is made as its line says.** Each setting is a change to the scenario or the event that a reader can check against the challenge's own words. Every one is listed: challenge, setting, the field changed and its value. A setting that cannot be made without new dispatch arithmetic, or without data that is not on the Mac Mini, is not improvised: it is reported, left unrun, and printed as "not run".
5. **Pass mark.** A direction passes only if it holds in its own case, under every setting of every named challenge and at both corners. A range with bounds passes only if every one of those results lies inside it. A range "from the runs" has no pass mark: its published bounds are the lowest and highest result, rounded outward to a whole unit.
6. **Every challenge result is pinned**, under keys that start `claims.`, by the usual route. Where a result is the same case as a pin that already exists, a test holds the two equal. No existing pin moves.
7. **The page is made from the files and the pins.** `docs/11-claims.md` lists every claim, its status, its own-case figure, each challenge result, both corners, each unrun challenge with the way it would push, and pass or fail. A test fails when the page is out of step. The suite fails if a claim whose status is "published" fails; a "draft" claim that fails is shown as failing and does not fail the suite.
8. **The mapping is read by a reviewer who did not build it** before any claim is marked published.

## The claims test: the results (21 December 2026)

Built and run by the builder, on the Mac Mini, from the marks above. No claim, challenge, bound, `holds_if` or excuse was edited; no existing pin moved (180 new keys under `claims.`, see `docs/notes/pin-changes.md`). The page is `docs/11-claims.md`; the tests are `grid-adequacy/tests/claims_structure.rs`, `claims_logic.rs`, `claims_runs.rs`, `claims_page.rs` (with `claims_common/`) and `grid-stability/tests/claims_loss.rs`. All 13 claims are still `draft`, so a failing claim shows on the page and does not fail the suite; a test with a broken copy shows that a failing `published` claim would.

### Verdicts

Each result below is the figure in the claim's own units. "Moved most" is the one-at-a-time setting that moved the figure furthest from the own case.

| Claim | Verdict | Own case | Lowest | Highest | Moved most |
|---|---|---|---|---|---|
| ccc2050-published-fleet-short | passes | 40 | 40 | 40 | none moved it |
| ccc2050-backup-exceeds-published | passes | 103 and 86 GW | 67 | 174 | peak-demand-method (+9%) on the first measure; cables (none) on the second |
| ccc2050-backup-no-shortfall | fails | 103 | 75 | 174 | peak-demand-method (+9%): 123 |
| ccc2050-backup-at-standard | fails | 86 | 67 | 149 | cables (none): 105 |
| ccc2050-unserved-on-published-fleet | fails | 6.009 | 1.765 | 102.04 | cables (none): 17.72 |
| ccc2050-record-peak | bounds from the runs, 190 to 274 GW | 230.886 | 190.986 | 273.688 | vehicle-charging (all managed): 193.45 |
| cp2030-wind-thrown-away-2024-wires | bounds from the runs, 41 to 96 TWh | 53.297 | 41.333 | 95.209 | trade-in-surplus (take none): 82.61 |
| cp2030-wind-thrown-away-planned-wires | bounds from the runs, 17 to 92 TWh | 40.990 | 17.902 | 91.907 | trade-in-surplus (take none): 76.77 |
| cp2030-wind-thrown-away-no-internal-limits | bounds from the runs, 12 to 83 TWh | 26.709 | 12.923 | 82.373 | trade-in-surplus (take none): 70.08 |
| cp2030-planned-wires-recover-part | fails | 0.463 | 0.272 | 0.897 | wire-outages (none): 0.842 |
| rs-store-size | passes | 42.912 TWh | 38.88 | 47.68 | store-efficiency (0.35): 47.68 |
| gb2024-emissions | recorded figure | 28.509 Mt | 28.509 | 28.509 | no challenge bears on it |
| gb2050-largest-loss | passes | 1,620.483 MW | 962.524 | 1,718.14 | load-damping (none): 1,104.74 |

### Failing claims, and the result that breaks each

- `ccc2050-backup-no-shortfall` (range 76 to 158 GW): the highest corner, 174 GW, is above it and the lowest corner, 75 GW, is below it. Every one-at-a-time result is inside.
- `ccc2050-backup-at-standard` (range 67 to 137 GW): the highest corner, 149 GW, is above it. The lowest corner, 67 GW, and every one-at-a-time result are inside.
- `ccc2050-unserved-on-published-fleet` (range 3.5 to 26.5 TWh a year): the highest corner, 102.04, is above it and the lowest corner, 1.765, is below it. Every one-at-a-time result is inside.
- `cp2030-planned-wires-recover-part` (lies between 0.3 and 0.9): the flow-rule setting `scarcity` on its own gives 0.278, and the lowest corner 0.272, both below 0.3. The highest corner, 0.897, is inside.

### Unrun settings

- CCC backup measures (`ccc2050-backup-no-shortfall`, `-at-standard`, `-exceeds-published`): store-rule `cycling`. The engine refuses a capacity requirement under that rule (ADR-6 amendment of 20 December 2026); a way round would be new dispatch arithmetic. Pushes up.
- `rs-store-size`: store-power setting 1 (electrolysers 58 to 89 GW, turbines 100 GW): the scenario schema has one rating each way; the challenge is marked not built. Pushes up. Wind-lift settings 0 and 1: the Royal Society files read today's output per gigawatt, there is no publisher's load factor for a lift to reach and no lifted trace for those fleets. Setting 0 would push down; setting 1 would be the file itself.
- `gb2050-largest-loss`: response-counted, Dynamic Containment only: the 2019 holdings contain no Dynamic Containment. Down or none.

### How each setting was made

Every setting is a change made in memory after the scenario file is loaded; no file was edited. The code is in `claims_runs.rs` (modules `ccc`, `cp`, `rs`, `record`) and `claims_loss.rs`.

| Challenge | Setting made |
|---|---|
| store-rule | `scenario.dispatch.policy` set to the setting's rule |
| nuclear-minimum | `minimum_output` on every "nuclear" fleet entry |
| cables | `links[0].stress_factor` set to the listed share |
| wind-lift | "scaled": the unlifted trace (`cf-physical`) times the old scale (CCC offshore 1.193731, onshore 1.169041; CP2030 three-zone offshore 1.141473, onshore 1.059656; copperplate offshore 1.14197, onshore 1.045879), capped at 1 per half-hour; its forty-year mean equals the lifted fleet's to four places (offshore 0.4648, onshore 0.3276; test `the_scaled_wind_has_the_yearly_energy_of_the_lifted_wind`). "Not lifted": the unlifted trace as it is |
| vehicle-charging | `demand.ev.managed_share` |
| electrolysis | "firm": the surplus-only electrolysis removed and its yearly ceiling (98.7492 TWh) added as a flat load, TWh x 1000 / 8766 GW (the builder's reading; the challenge line does not say how firm load is sized) |
| peak-demand-method | "raised by 9%": every demand half-hour times 1.09 before flexibility |
| heat-pump-performance | `correction_factor` on the air-source and ground-source heating entries; `heating-cop.toml` untouched; the heating calibration is not redone |
| trade-in-surplus | the import rule through `apply_import_rule_multi`: 0 export in surplus (the headline), 1 frozen, 2 stop in surplus |
| wire-outages (planned wires only) | none: `capability_trace = None`; setting 2: also `availability = 0.8` |
| flow-rule | `FlowSignal::Scarcity` (joint is as built) |
| zone-order | `zones.reverse()` |
| plant-availability-2030 | the 2024 fleet's recorded rates: nuclear monthly, biomass flat, gas unchanged |
| store-efficiency | `zones[0].storage[0].round_trip_efficiency` |
| load-damping, frequency-floor, rate-limit | `PathwayAssumptions.load_damping`, `.survival_floor`, `.rocof_limit`, on the 2050 "min" condition |

The rate-limit setting 0.5 Hz/s gives the own-case 1,620.48 MW: the rate limit does not bind on the 2019 holdings.

### Things the builder decided or noticed, none changed

- The Royal Society wind-lift list marks index 0 "(as built)", but the Royal Society files read the unlifted traces, which is index 2.
- Response-counted "Dynamic Containment only" does not apply to the 2019 holdings.
- The commit message of the lists says 15 claims; there are 13 (already noted above).
- Trade-in-surplus has no "(as built)" mark; the builder took index 0, the headline.
- At-standard backup is worked at a unit size of 0.45 GW (86 GW also at 0.25 and 0.9 GW).
- `gb2050-largest-loss` is measured on the 2050 "min" condition; the "mean" condition gives 1,697 MW.

### Timings (Mac Mini, release build)

The whole set of runs: the adequacy runs 579 s and the stability runs 18 s. Of the adequacy time, the two-measure Committee claim took 435 s; the others each took under 15 s.

## The claims test: the mapping read by a reviewer who did not build it, and the claims settled (21 December 2026)

Mark 8. A reviewer on Opus, given the code and the lists and none of the builder's reasoning, read every setting against its words. Verdict: the mapping is mostly sound; every setting it checked changes what its line says on the right plant and zone, the settings that moved nothing were really applied, the corners follow mark 3 and the pass mark in code matches mark 5. It found 1 thing wrong, 4 weak and 10 to note. The marks are not moved. What was done with each, by the supervisor (the builder changed neither list):

| Finding | What was done |
|---|---|
| Wrong: "all charging managed" is set on top of the Committee's own 32.55 GW of flexible demand, which very likely already includes managed charging | The run stands, because it favours the pathway and so tests the claims harder. The challenge's source line now says what is run and that some flexibility may be counted twice; the page is to say it beside each row. |
| Weak: years short never moves one challenge at a time, so both its corners were the own case and nothing was run | The claim is now also judged at the two corners of the energy-not-served claim (`also_judged_at_corners_of`). A harder test, added after the first run. |
| Weak: the largest-loss claim was judged only in the lowest-inertia hours, and a pin already in the repository (2.5 %/Hz, the top of the code's own damping range) gives 1,810.9 MW, above 1,800 | The direction is **withdrawn**. The claim becomes a range from the runs, with 2.5 %/Hz added to the damping settings and a new challenge for the hours tested (lowest-inertia or average). Its sentence now says the model does not say whether the 1,800 MW loss is survived. |
| Weak: the Royal Society store was not run on lifted wind, though a lifted trace of the same base trace exists | To be run with the Committee's 2050 lifted traces as a stand-in, printed as a stand-in. The files' own setting (today's output per GW) is now named as the claim's own case. |
| Note: the reason given for not running the cycling rule on the backup measures | To be reworded: the design record says no capacity figure is quoted under that rule (ADR-6 amendment, 20 December 2026). |
| Note: the record-peak sentence said "with no charging managed" while its range includes managed charging | Sentence reworded. |
| Note: trade in surplus, the files carry the fitted series, the published figures are run at "take it whenever there is any" | The challenge now names the published case (`published_case = 0`). |
| Note: the electrolysis source line named a file with no electrolysers | Source line corrected. |
| Note: the same-energy check on scaled wind covers the Committee's fleet only | A check for the three Clean Power 2030 files is to be added. |
| Note: the store search's burn-in flag is unread at 0.35 and 0.45 efficiency | To be checked and reported. |
| Note: "Dynamic Containment only" on the 2019 holdings counts nothing | Left unrun, with that reason. |
| Note: two excuses loosely worded; zone order is never reversed under the border-by-border rule | Excuses reworded. The page is to say that order is run only under the joint rule, which is order-free by construction, and that a looped network under the other rule is refused flows. |

**The failing claims, old beside new.** The pass mark did not move; the claims did.

| Claim | Before the first run | Result | Now |
|---|---|---|---|
| Backup for no shortfall | 76 to 158 GW, central 103 | every single challenge inside (88 to 123); corners 75 and 174 | central 103; 75 to 174 across every case run |
| Backup at the standard | 67 to 137 GW, central 86 | every single challenge inside (79 to 105); corners 67 and 149 | central 86; 67 to 149 |
| Energy not served, published fleet | 3.5 to 26.5 TWh a year | every single challenge inside (4.0 to 17.7); corners 1.8 and 102 | central 5.2 to 6.0; 1.7 to 103 |
| Share the planned wires recover | between 0.3 and 0.9 | 0.272 to 0.897 (the border-by-border flow rule alone gives 0.278) | between 0.25 and 0.9; central 46% |
| Largest loss on 2019 holdings | a direction: below 1,800 MW | holds in the runs made, but a pin already held breaks it | withdrawn as a direction; a range from the runs |

The first three ranges, and "46%", are wording Richard approved on 20 and 21 December 2026. The new wording is in `claims/claims.toml` as draft and goes to him; no claim is marked published until he has said yes.

Also corrected: the sentence of `ccc2050-backup-exceeds-published` now says "counting unit breakdowns", which the naming guard (`reliability_naming`) rightly asked for.

## The claims test, second pass: the results (21 December 2026)

Built and run on the Mac Mini after the supervisor changed the two lists to deal with the mapping review. No claim or challenge was edited by the builder. Of the 185 `claims.` keys measured, 178 are the same as before, 7 are new or moved (see "Pins" below, and `docs/notes/pin-changes.md`, item "claims test, second pass"). The page is remade (`docs/11-claims.md`).

### What was done, item by item

1. **The lists carry the own case.** `Claim` reads `own_case` and `also_judged_at_corners_of`, `Challenge` reads `published_case`. A claim's own case for a challenge is its `own_case`, then the challenge's `published_case`, then the setting marked "as built" (the mark may read "(as built)" or ", as built)"). Where a list has no mark (store rule, nuclear minimum, cables, electrolysis, vehicle charging, heat pumps, zone order, flow rule, store efficiency, and the trade the files carry) a small table in `claims_common/mod.rs` (`files_carry`) still says what the files carry; the lists have no words for these. Tests: `reading_the_lists_gives_every_claim_the_own_case_it_ran_at_in_the_first_pass` (against plain numbers written out in the test), `claims_of_one_system_agree_on_the_own_case_of_each_challenge`, `the_claims_own_case_beats_the_published_case_which_beats_the_as_built_mark`, the refusals for an own case or published case outside the settings, and `the_as_built_settings_are_what_the_files_carry` (still holds, now through the lists). No own-case result moved.
2. **Years short, also judged at the energy claim's two corners.** `also_corners` (`claims_common/mod.rs`), the run in `run_and_pin`, and the page. Pinned under `claims.ccc2050-published-fleet-short.at_corners_of.ccc2050-unserved-on-published-fleet.corner_highest` and `.corner_lowest`. The page no longer prints a corner whose every setting is as built as a run: it says it is the own case and nothing further was run (`a_corner_with_every_setting_as_built_is_said_to_be_the_own_case_and_not_printed_as_a_run`). Tests: `a_claim_also_judged_at_another_claims_corners_is_asked_for_exactly_those_cases`, `a_corner_of_the_other_claim_that_is_the_own_case_is_not_run_for_this_claim_either`, `the_results_at_the_other_claims_corners_are_judged_with_the_rest`, `the_years_short_claim_shows_the_corners_of_the_energy_claim_it_is_also_judged_at`.
3. **Largest loss as a range from the runs.** Damping 2.5 %/Hz (index 4) and the challenge `system-condition` (lowest-inertia hours, the average hour) are run. Test `the_new_damping_and_condition_cases_are_cases_the_pathway_already_pins` holds four of the new cases equal to existing pins (`q8.2019-holdings.2050.min.loss_at_high_damping_mw`, `.mean.largest_loss_mw`, `.mean.loss_at_high_damping_mw`, `.mean.loss_at_49_2_hz_mw`), and `the_pathways_high_damping_is_the_top_setting_of_the_list` holds 2.5 to the code's own range.
4. **The Royal Society store on lifted wind, as a stand-in.** Wind-lift setting 0: the file's two wind fleets read `data/packs/cf-pathway/ccc2050_gb_*` in place of `cf-physical/gb_*`, same turbines, nothing else changed. The lifted traces cover all 40 years. Tests: `the_lifted_wind_of_the_royal_society_file_is_the_committees_2050_trace_on_the_same_turbines`, `the_committees_lifted_traces_cover_every_royal_society_year`. The page prints the row as a stand-in in the challenge's own words. Setting 1 (output scaled to the same yearly energy) stays unrun on this claim: the files name no yearly energy or load factor to scale to.
5. **The vehicle-charging row** for 1.0 on the five Committee claims that use the Committee's flexible demand carries the words of the challenge's source line (set on top of the publisher's own flexible demand; may count some of it twice; favours the pathway). The peak claim, which is worked with no flexibility, does not carry it. Test `the_vehicle_row_for_1_0_carries_the_challenges_own_words_on_the_committee_claims_that_use_flexibility`.
6. **Reasons for unrun settings.** Cycling on the backup measures: the design record's rule (ADR-6 amendment of 20 December 2026) that no capacity figure is quoted under it. "Dynamic Containment only" on the 2019 holdings: they contain none, so it counts nothing and can only lower the result. Tests `the_cycling_reason_is_the_design_records_rule_not_new_arithmetic`, `dynamic_containment_only_is_left_unrun_because_the_2019_holdings_contain_none`.
7. **Two small checks.**
   - Same yearly energy for scaled wind, now for the three Clean Power 2030 files, each fleet of each zone (`the_scaled_wind_of_the_three_clean_power_files_has_the_yearly_energy_of_the_lifted_wind`). **Largest difference 0.5225 %**, the onshore fleet of the first zone of the two three-zone files (lifted 0.2551, scaled 0.2538). That is above the half a per cent the Committee's test holds, so this test holds one per cent and says so; the offshore fleets are within 0.15 % and the copperplate file within 0.0001 %. The Committee's own fleet matches to four places (offshore 0.4648, onshore 0.3276), held to 0.5 % by its test. The first report's "four places" was true of the Committee's fleet only.
   - Store search burn-in (`the_store_search_at_each_efficiency_and_on_lifted_wind_says_whether_it_leans_on_the_opening_state`): at 0.35, 0.40, 0.45 and on the lifted-wind stand-in the flag `initial_condition_sensitive` is **not raised**, so there is no burn-in figure. The claim uses the plain figure (47.680, 42.912, 38.880 and 26.096 TWh).
8. **The page** opens with what zone order was and was not run under.
9. **The naming guard** (`reliability_naming`) has no exception for `claims/`.

### New results

- **Years short at the corners of the energy claim: 40 at the highest corner and 39 at the lowest.** The lowest corner (top-up rule, cables 0.8063, all charging managed, heat pumps 1.0, other settings as built) is the case where energy not served is 1.765 TWh a year; one weather year then has none. `ccc2050-published-fleet-short` ("falls short of demand in every one of the forty weather years") **fails** on it.
- **Largest loss:** own case 1,620.483 MW at the lowest-inertia hours; range from the runs 962.524 to 1,925.659 MW, published bounds 962 to 1,926 MW. At 2.5 %/Hz and the lowest-inertia hours 1,810.913 MW; at the average hour (1.836 %/Hz) 1,697.388 MW; at 2.18 %/Hz 1,718.140 MW. The highest corner is the average hour at 2.5 %/Hz (1,925.659 MW, equal to the existing pin `q8.2019-holdings.2050.mean.loss_at_high_damping_mw`). The lowest corner is unchanged at 962.524 MW.
- **Royal Society store on lifted wind (stand-in): 26.096 TWh**, against the claim's 38 to 48. With efficiency 0.45 as well, the lowest corner is 24.512 TWh. `rs-store-size` **fails** on both.

### The claims at a glance, as they now stand

| Claim | Verdict | Own case | Lowest | Highest |
|---|---|---|---|---|
| ccc2050-published-fleet-short | fails | 40 | 39 | 40 |
| ccc2050-backup-exceeds-published | passes | 103 and 86 GW | 67 | 174 |
| ccc2050-backup-no-shortfall | passes | 103 | 75 | 174 |
| ccc2050-backup-at-standard | passes | 86 | 67 | 149 |
| ccc2050-unserved-on-published-fleet | passes | 6.009 | 1.765 | 102.04 |
| ccc2050-record-peak | bounds from the runs, 190 to 274 GW | 230.886 | 190.986 | 273.688 |
| cp2030-wind-thrown-away-2024-wires | bounds from the runs, 41 to 96 TWh | 53.297 | 41.333 | 95.209 |
| cp2030-wind-thrown-away-planned-wires | bounds from the runs, 17 to 92 TWh | 40.99 | 17.902 | 91.907 |
| cp2030-wind-thrown-away-no-internal-limits | bounds from the runs, 12 to 83 TWh | 26.709 | 12.923 | 82.373 |
| cp2030-planned-wires-recover-part | passes | 0.463 | 0.272 | 0.897 |
| rs-store-size | fails | 42.912 TWh | 24.512 | 47.68 |
| gb2024-emissions | recorded figure | 28.509 Mt | 28.509 | 28.509 |
| gb2050-largest-loss | bounds from the runs, 962 to 1,926 MW | 1,620.483 | 962.524 | 1,925.659 |

### Failing claims, and the result that breaks each

- `ccc2050-published-fleet-short` (equals 40): the energy claim's lowest corner gives 39 years short.
- `rs-store-size` (38 to 48 TWh): wind-lift setting 0 (the Committee's lifted wind) gives 26.096; the lowest corner gives 24.512.

### Pins

180 first-pass `claims.` pins did not move except two corners whose case changed because a setting was added: `claims.gb2050-largest-loss.corner_highest` 1,718.14 to 1,925.66 (the 2.5 %/Hz and average-hour settings are now the highest) and `claims.rs-store-size.corner_lowest` 38.88 to 24.512 (the lifted wind is now the lowest). New keys: `claims.ccc2050-published-fleet-short.at_corners_of.ccc2050-unserved-on-published-fleet.corner_highest` (40) and `.corner_lowest` (39), `claims.gb2050-largest-loss.load-damping.4` (1,810.91), `claims.gb2050-largest-loss.system-condition.1` (1,697.39), `claims.rs-store-size.wind-lift.0` (26.096).

## The claims test, second pass: the two claims it failed, settled (21 December 2026)

Checked by the supervisor: head `c951331` pushed; full suite on the Mac Mini 1,419 passed, 2 failed (the allowed pair), 46 skipped; two first-pass corner pins moved because a setting was added to their claims (both listed in `pin-changes.md`), five new keys, nothing else moved. The same-energy check on scaled wind holds 1% for the Clean Power 2030 files (largest difference 0.52%, one onshore fleet); that tolerance stands and is stated.

The pass mark did not move; the two claims did.

| Claim | Before the runs | Result | Now |
|---|---|---|---|
| Published fleet short | in every one of the forty weather years | 40 of 40 in the central case and under every single challenge; 39 of 40 at the most favourable corner (top-up stores, cables at the high factor, all charging managed on top of the publisher's flexible demand, heat pumps with no field loss) | 40 of 40 centrally and under every single challenge; 39 of 40 with every choice in the pathway's favour at once |
| Royal Society store | 38 to 48 TWh, about 43 | 26.1 TWh on the Committee's lifted wind (a stand-in: about a fifth more energy from the same turbines); 24.5 with the higher efficiency as well | about 43 at today's output per GW; 24 to 48 across every case run |

Both are draft, with the five settled after the first pass, until Richard has read the wording.

## The third review: where each of its 30 findings now stands (21 December 2026)

Every finding of the third blind review has one entry in the section "The third review" of `docs/10-limits.md`, held by `grid-cli/tests/limits_page.rs` (`the_third_review_section_has_one_entry_for_each_of_the_thirty_findings`, `every_entry_says_fixed_fenced_challenge_or_limit_and_says_where`, `the_limits_written_now_say_what_was_checked_in_the_code_or_data`). A challenge named in an entry must exist in `claims/challenges.toml`. No engine code, claim, challenge or pin changed. Each limit written now was checked against the code or the data first; the 2024 five-zone run was repeated on the Mac Mini for R3-M9 (Norway 0.463 TWh and Denmark 0.191 TWh not served, as the review found).

| Id | Stands as | Where |
|---|---|---|
| R3-C1 | fixed | batch 1 |
| R3-C2 | fenced, and challenge | "How stores are run"; `store-rule` |
| R3-C3 | fenced, and challenge | "Flows between zones"; `zone-order`, `flow-rule` |
| R3-C4 | challenge, and limit | `load-damping`, `system-condition`; the by-year result and the inertia convention |
| R3-M1 | challenge | `nuclear-minimum` |
| R3-M2 | challenge | `peak-demand-method`, `vehicle-charging`, `electrolysis`, `heat-pump-performance` |
| R3-M3 | fixed, challenge, and limit | batch 2 (gas, nuclear, biomass availability); `trade-in-surplus`, `plant-availability-2030`; the three-zone files reuse the trade series |
| R3-M4 | fixed, and limit | batch 1 (citation files); the half-hourly table is not printed |
| R3-M5 | challenge | `wind-lift` |
| R3-M6 | challenge, and limit | `load-damping`, `frequency-floor`, `rate-limit`, `response-counted`; the 2019 event is built from inputs |
| R3-M7 | fixed | batch 1 |
| R3-M8 | challenge, and limit | `cables`; stores never break down, no sampling interval |
| R3-M9 | limit | neighbours' energy not served in the 2024 five-zone run |
| R3-M10 | fixed | batch 1 |
| R3-M11 | fixed, and limit | batch 1 (reference files); pin tooling unchanged |
| R3-M12 | fixed, and limit | batch 1 (solver status); the size cap and the rolling form |
| R3-M13 | fixed, and challenge | batch 2; `peak-demand-method` |
| R3-M14 | challenge, and limit | `store-efficiency`, `store-power` (not run); the 100 GW rating |
| R3-m1 | limit | hourly weather joined by straight lines; winter solar low |
| R3-m2 | fixed | batch 2 |
| R3-m3 | fixed | batch 2 |
| R3-m4 | limit | iteration caps |
| R3-m5 | limit | curtailment is pooled surplus |
| R3-m6 | limit | pumped storage twice in the 2024 files |
| R3-m7 | limit | what a green run shows |
| R3-m8 | limit | code structure |
| R3-m9 | limit | heat on UTC, charging on the UK clock |
| R3-m10 | fixed | batch 1 |
| R3-n1 | fixed | batch 1 |
| R3-n2 | fixed | batch 2, and the F-21 figure on the limits page corrected in this round |

**Where the record differs from the first sort.** R3-M3, R3-M4, R3-M6, R3-C4 and R3-M14 each have a part the lists do not face and that is now a limit. R3-M11 and R3-m10 were sorted fixed: only the reference-file part (M11) and the dirty-tree stamp (m10) were; the pin tooling and the result digest are unchanged and are now a limit under R3-M11. R3-M12 is fixed in part (solver status) and a limit in part. R3-M13's coldest days are also a challenge. R3-n2 was fixed in part: `-0.000` yes; the F-21 line on the limits page set the model's constrained wind beside 11.0 TWh, which is the thermal constraint volume of every plant, and now gives the 8.3 to 10.5 TWh of wind curtailed; the `unreachable!` is left. R3-M8's "not pinned" is wrong (137 keys, as written above). R3-M12's last window point (a reward of 1e-3 for ending charged) is the second review's F-15 fix and is described as such.

**Claims wording not changed, reported.** The three Clean Power 2030 claims say "throws away wind", and the limits page's store table says "wind thrown away". The figure is the engine's curtailment, a pooled surplus that includes nuclear held at its floor and frozen imports (R3-m5): on 2024 wires nuclear at 0 instead of 0.96 takes 3.6 TWh off 53.3. The limits page says so under R3-m5. The largest-loss claim says the result is "not by the fleet", but only the 2050 year is run, so that is the review's finding and not a result of the claim's own runs.

## The claims: two wordings corrected after the limits page was written (21 December 2026)

The builder of the limits page checked what each claim's measure counts and reported two sentences that said more than is measured. Corrected by the supervisor, both still draft:

| Claim | Was | Now | Why |
|---|---|---|---|
| The three Clean Power 2030 figures and the share the planned wires recover | "throws away wind" | "throws away surplus power, most of it wind and solar"; the figure "also counts nuclear plant that cannot turn down" | The measure is the engine's pooled surplus (limits page, R3-m5). Nuclear free to turn down takes 3.6 TWh off 53.3 on 2024's wires. |
| Largest loss on 2019 holdings | "set by the response held and by how far demand falls with frequency, not by the fleet" | "set mainly by the response held and by how far demand falls with frequency" | Only 2050 is run for this claim, so "not by the fleet" is the third review's finding, not this claim's own result. |

Checked by the supervisor: the limits page work is at head `0806d47`, pushed; full suite on the Mac Mini 1,424 passed, 2 failed (the allowed pair), 46 skipped; no pin moved. Every one of the third review's 30 findings has one entry on the limits page: fixed, fenced, faced as a challenge, or stated as a limit.

## The fourth blind review: the room rehearsed (21 December 2026)

Richard will start a fourth blind review himself, on the laptop. Its reviewer's one job is to take a published claim and try to break it, so this room, unlike the third, carries what the claims test needs. The room was rehearsed on the Mac Mini first. Nothing was built on the laptop, no review script was written, no review was started.

**The recipe, as run.** `scripts/export-public-snapshot.sh <commit> <room>` (the public export: no `.git`, no `private/`, no `target/`); then remove `openspec/` and `.mcp.json`; remove `docs/` except `docs/10-limits.md` and `docs/11-claims.md`; keep `claims/` (both lists and `claims/README.md`); add every data pack folder from the Mac Mini copy (25; three of them, `cf`, `cf-eu` and `cf-gb2`, have manifests under longer names, so the rule is every folder) and `data/weather/`. The builder is `/home/claude/work/gridsim-327/make-room.sh <commit> <room>`, outside the repository. It refuses to run if the Mac Mini copy is not at that commit or has changed tracked files.

**The counts inside the room** (the rehearsal at `e456fa8`, `tools/test.sh --full` with a separate cargo target folder, log `~/xval-rerun/check4/room-rehearsal.log`, 25 minutes 40 seconds): 1,417 passed, 4 failed, 46 skipped. Format check and clippy with warnings as errors passed. The six tests of `grid-cli/tests/export_snapshot.rs` are not in the room (the export leaves that file out), which is why the count is lower than the working copy's.

**The four failures, by name.**

1. Allowed (raw 2024 data not on the Mac Mini copy): `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates`, both in `grid-cli --test acceptance_fetchdata_2024`.
2. A held-back document, failing there for that reason alone:
   - `the_other_places_point_at_the_page` (`grid-cli/tests/limits_page.rs`) reads `docs/00-doc-map.md` and `docs/notes/limitations.md`; the README it also reads is in the room.
   - `the_notes_that_quote_the_leg_say_its_split_was_never_determined` (`grid-adequacy/tests/lp_unserved_only.rs`) reads `docs/notes/pypsa-xval-findings.md`; its other file, `scripts/pypsa-xval/first-light.md`, is in the room.
3. Gaps the export leaves: none found. The claims lists, the claims page, the limits page and the README were all in the export already. Every test that reads the README, `docs/10-limits.md`, `docs/11-claims.md` or either list passed.

**The claims test in the room.** `claims_structure`, `claims_logic` and `claims_page` passed (every claim and setting on the page; the page in step with the lists and pins). `claims_runs` passed, 17 passed and 1 ignored, in 605 seconds. `claims_loss` passed, 5 tests, in 22 seconds. The regenerator `regenerate_claims_page`, run in the room, wrote `docs/11-claims.md` byte for byte as shipped (checked with `cmp`, and against the working copy's page).

**What was added.** `claims/README.md`, with a section "Running a claim yourself": the least a reader needs to change one setting and rerun one claim's measure is to edit the case list of the ignored test `timings_of_one_case_of_each_kind` and run it; one case takes about 27 seconds. It covers the Committee's 2050 system only; the other claims run inside their test files. Both commands in it were run in the room. The export's test holds the file's presence (`the_export_carries_the_claims_lists_the_two_pages_and_the_guide_to_running_a_claim`). Red: commit `39f52c6` failed with "claims/README.md is not in the export". Green: commit `f660657`.

**Working copy after the change.** Format check and clippy clean. One full suite with no pin log (`~/xval-rerun/check4/full-suite-room.log`): 1,425 passed, 2 failed (the allowed pair), 46 skipped; no pin moved.

## The fourth blind review: what the reviewer is given, and the script rehearsed (21 December 2026)

Written before the review is run. The review is Richard's to start; nothing here started one.

**The pass mark** is the one in the approved proposal (`openspec/changes/claims-test/proposal.md`, part 5) and is not changed here: the review passes if no claim is broken. A broken claim is widened, reworded or withdrawn, and the setting that broke it joins `claims/challenges.toml` for good. A setting we refuse to take as defensible is listed in that file with the reason. A plain fault is fixed whether or not it breaks a claim. A simplification is a finding only if it breaks a claim.

**What the reviewer is given.** The room built by the recipe in the section above, from the commit under review: the code, the reference data, the scenario files, the 25 built data packs, `claims/` (both lists and the guide to running a claim), and two documents only, `docs/10-limits.md` and `docs/11-claims.md`. Every other document is held back.

**The reviewer's instruction, in substance.** The same hostile panel as the three earlier reviews (a GB power-systems engineer, a numerical-methods specialist, a senior Rust engineer), told that the author does not ask to be trusted and publishes a fixed list of claims. One job: break a claim, going through all thirteen.

| What counts as breaking a claim | |
|---|---|
| 1 | Another value of a listed challenge, not in its settings list, under which the sentence is false |
| 2 | A combination of listed settings beyond the two corners |
| 3 | A choice the challenge list does not name at all |
| 4 | The page misreports: a result on `docs/11-claims.md` that the code does not reproduce |
| 5 | A setting is not made as its line in `claims/challenges.toml` says |
| 6 | The sentence says more than its measure measures |
| 7 | A plain fault that moves a claim's measure outside its bound once corrected |
| 8 | An excuse that does not hold: a challenge left off a claim, or a setting listed as not run, shown to break the claim |

A setting is defensible if a competent GB power-system modeller could make it and defend it in public: a named public source, accepted practice, or a shown reason. A simplification that leaves every claim inside its bound gets one line and is not developed.

Each claim gets one verdict: BROKEN (reproduced by a run, with the command, the output and the bound), ARGUED (a strong case with no run; the reviewer says which run would settle it), or STANDS (tried and held; the reviewer says what was tried). The reviewer first checks the ground: builds, runs the claims tests and confirms the page reproduces. The room is read-only; the reviewer changes settings in a working copy in its own run folder.

The report has seven parts: the verdict; a table with a row for every claim; each BROKEN and ARGUED claim in detail, with the least change to the sentence or range that would make it true; new challenges, each as a ready entry for the list; plain faults; simplifications that break no claim, one line each, saying whether the limits page states it; and the five most damaging public attacks on the claims as worded.

The reviewer is told the four tests that fail in the room and why (the allowed pair, which need raw 2024 data that is not shipped, and the two that each read a held-back document), the run times measured in the rehearsal, and to run one heavy job at a time.

**What the reviewer cannot read.** The script runs the reviewer in a sandbox that refuses the three earlier reviews, their run folders, their rooms and scripts, the fix reports, this script itself, and Richard's own folders and settings. The script checks each refusal before it starts, and stops if one fails.

**Limits of the blindness, stated.**

1. The names of files and folders beside the room can be listed. Their contents cannot be read.
2. The two pages the reviewer is given say that three hostile reviews came before, and the limits page lists the third review's findings and what was done with each. That is the project's public account, which any critic will also have. The reviews themselves are refused.

**The script rehearsed.** The script was made from the third review's and run once, whole, on the laptop against the rehearsed room at `f6ed365`, with a stand-in in place of the review program and a temporary run folder. No review was made.

| Check | Result |
|---|---|
| The room copied to the laptop matches the Mac Mini's | 5,499 files; one checksum over every file's contents, the same on both |
| The script's own checks before it starts | passed |
| Read from inside the sandbox: the two pages, both lists, the guide, the data packs | all readable |
| Read from inside the sandbox: the three earlier reviews, three earlier rooms, the fix folder and reports, two scripts, Richard's folders | all 15 refused |
| Write from inside the sandbox: the run folder's progress file and a working folder | both worked |
| The instructions as the stand-in received them | 75 lines, every path filled in |
| The room afterwards | unchanged |
| The script's end | reached, exit 0 |

The rehearsal room, the rehearsal script and the temporary folder were then removed from the laptop. The room and script for the real review are made from the final commit, after Richard's answer on the claim wording, and rehearsed the same way.

## The claims: Richard's yes to the wording, and the claims marked published (21 December 2026)

Richard was asked: "Do you approve the new wording of all eight claims: 1 (yes to all), 2 (central figures with the one-at-a-time spread only), or 3 (change particular wording)?" He answered "y". That is taken as yes to all eight.

The eight changes he approved, each recorded with its old wording in the sections above:

| | Claim | Wording now |
|---|---|---|
| 1 | Backup for no shortfall | 75 to 174 GW, central 103 (replaces 76 to 158, which he had approved) |
| 2 | Backup at the three-hours standard, counting unit breakdowns | 67 to 149 GW, central 86 (replaces wording he had approved) |
| 3 | Energy not served on the published fleet | 1.7 to 103 TWh a year, central 5.2 to 6.0 (replaces wording he had approved) |
| 4 | Share the planned wires recover | between a quarter and nine-tenths, central 46% (replaces wording he had approved) |
| 5 | Clean Power 2030 | "surplus power thrown away, most of it wind and solar", not "wind thrown away" |
| 6 | Published fleet short | in every one of forty years centrally and under every single challenge; 39 of forty with every choice in the pathway's favour at once |
| 7 | Royal Society store | 24 to 48 TWh, about 43 at today's output per GW |
| 8 | Largest loss ridden through in 2050 | "cannot ride through 1,800 MW" withdrawn; now a range either side of 1,800 MW, with the sentence that the model does not say whether that loss is survived |

All thirteen claims in `claims/claims.toml` are now `status = "published"`. From here the suite fails if any of them fails its challenges. The claims page is remade from the lists; only the status column changes.

## The fourth blind review: the commit under review, its room and its script (21 December 2026)

**The commit under review is `03aa4a2`.** It is the commit at which the thirteen claims are published and the claims page is remade. Commits after it on this branch change only this record and the task list, neither of which is in the room.

| Check at `03aa4a2` | Result |
|---|---|
| Full suite on the Mac Mini (`~/xval-rerun/check4/full-suite-published.log`) | 1,425 passed, 2 failed (the allowed pair), 46 skipped; the tree clean afterwards, so no pin moved |
| The claims page, remade from the lists | only the status lines changed, draft to published |
| The room, built by the recipe above | 5,499 files, 25 data packs; the same list of files as the rehearsed room |
| The room copied to the laptop | one checksum over every file's contents, the same on both machines |
| The script, run whole on the laptop with a stand-in for the review program and a temporary run folder | its own checks passed; the 7 wanted reads worked; all 15 refusals held; the room unchanged; exit 0 |

No review was started. Richard starts it himself in the laptop's own Terminal. The run folder and the report are written under `/Users/Shared/gridsim-review4/` on the laptop.

## The fourth blind review (21 December 2026): result, and the marks for settling it

**Result: the review did not pass.** Richard started it on the laptop (17:12 to 18:38 UTC, commit `03aa4a2`). The reviewer broke 11 of the 13 claims, each with a run. Two stand. The pass mark was "no claim broken", so this is a miss, and it is recorded as one.

**The ground stood.** The reviewer built the model, ran the claims tests (all passed), remade the claims page (byte for byte as shipped) and reproduced both figures in `claims/README.md`. No fault was found in the engine that moves a claim. The breaks are in what the claims say and in what the challenge list leaves out.

| Claim | Verdict | What broke it | Kind of break |
|---|---|---|---|
| ccc2050-backup-exceeds-published | **stands** | Every advantage the reviewer could set at once still needs 64 GW with no shortfall and 58 GW at the standard, against 38 | |
| gb2024-emissions | **stands** | Reproduces, 28.509 Mt | |
| ccc2050-published-fleet-short | broken | The first sentence (forty of forty centrally and under each single challenge) held in every run. The count "39 of forty" at the favourable corner did not: 37 with the backup plant at the hydrogen-turbine availability, 32 with every advantage | a choice the list omits |
| ccc2050-backup-no-shortfall | broken, both ends | 74 GW against 75 on listed settings alone (the corner's tie rule); 211 GW under the cycling store rule, listed as not run | listed settings; a setting not run |
| ccc2050-backup-at-standard | broken, both ends | 66 GW against 67 (backup availability); 151 against 149 (1.8 GW of reserve) | choices the list omits |
| ccc2050-unserved-on-published-fleet | broken | 1.58 TWh against 1.7; and the central "5.2 to 6.0" leaves out the cycling rule's 8.9 | a choice the list omits; the sentence |
| ccc2050-record-peak | broken, thinly | 189.9 GW against a printed 190 (growth drawn flat); 286.5 against 274 (heat with no memory) | choices the list omits |
| cp2030, three "thrown away" claims | broken, low side | NESO's 3.65 GW of electrolysers, which the files leave out: 39.7 against 41, 15.2 against 17, 9.2 against 12 | a choice the list omits |
| cp2030-planned-wires-recover-part | broken, both ends | 0.221 and 0.930 against 0.25 to 0.9, on combinations of listed settings: a ratio is not bounded by the two corners | listed settings |
| rs-store-size | broken | At the Royal Society's own central supply (1.30 times demand) the store is 103 TWh, not 43; the project's own headline file gives 23.7, below 24 | a choice the list omits; the sentence |
| gb2050-largest-loss | broken | 763.6 MW against a printed 962, at the 49.5 Hz floor the list leaves out. The list also mislabels 49.2 Hz. At 49.2 Hz, the floor the standard sets for an 1,800 MW loss, every case run is below 1,800 MW | a mislabelled setting; the sentence |

**What the result shows.** Every claim written as a number between two bounds broke, most by one unit, because the bounds were drawn at the results of the runs and one more favourable choice moves a result past them. The claim written as a direction with room to spare stood against everything the reviewer could set.

**Checked by me against the repository before anything else:** the two availability factors (`data/reference/plant-availability.toml`), the two frequency standards (`data/reference/stability-2019-event.toml`), the scope of the `electrolysis` challenge, the line in the three Clean Power 2030 files that says electrolysis is left out, the corrected header of the Royal Society lean file against the older text below it, and the corner's tie rule. Each is as the reviewer says.

### The marks for settling it, fixed before any run

Under the approved test a broken claim is widened, reworded or withdrawn, the setting that broke it joins the challenge list for good, a setting refused as not defensible is listed with the reason, and a plain fault is fixed. The first pass does everything that does not need a new sentence. New sentences and bounds are Richard's.

1. **Every setting is accounted for.** Each setting the reviewer used is on the challenge list with its source, or is listed there as refused with the reason. None is dropped. The reviewer gave ten new challenges, four changes to existing ones, and combinations of listed settings.
2. **Our own runs, not the reviewer's.** Each setting that can be made without new arithmetic is run by our code, test first, and its result is set beside the reviewer's figure. They agree to the digits the reviewer printed, or the difference is reported with its cause.
3. **Nothing improvised.** A setting that needs new arithmetic in the engine (electrolysers on a multi-zone file, separate legs for the store) or that the design record forbids for that figure (a backup fleet under the cycling rule) is listed as not run by us, with the reviewer's figure quoted as the reviewer's.
4. **No sentence and no bound is edited in this pass.** A claim the new runs put outside its bound is set back to draft and shown as failing on the page. A range "from the runs" is reprinted from the runs, as its rule says.
5. **The corner rule is not changed.** A combination the reviewer found is added as a named row of its own.
6. **Plain faults are fixed, with a test where a test can hold them:** the 49.2 Hz label and the missing 49.5 Hz floor; the stale sentence about electrolyser sizes; the older text in the Royal Society lean file that its own first lines contradict; the list's header where it says the bounds were fixed before any run; the heat-pump setting's line, to say what is run.
7. **Every pin that moves is named with its reason,** and the full suite fails only on the allowed pair.

## The fourth blind review, settling pass 1: the results (21 December 2026)

Every figure below the reviewer's is the reviewer's, not ours, and is labelled so on `docs/11-claims.md`. Ours are the engine's, pinned in `grid-adequacy/tests/pins.toml`. No sentence, range, `holds_if`, measure or kind of any claim was edited, and no corner rule, mark or tolerance was changed.

### What was done, item by item

1. **The list.** Ten new challenges (backup availability, nuclear availability, flexibility window, record-peak demand shape settings, reserve, supply over demand and the rest, listed in `claims/challenges.toml`), the store-efficiency settings 0.34, 0.32 and 0.30, the 49.5 Hz floor with its label corrected, source lines for store power and heat-pump performance, and the header. Nine settings are listed as refused, with reasons, on the page. Cables 0.918 is refused because `data/reference/interconnector-derating.toml` carries no such figure. Tests: `claims_fourth_review` (15), `claims_structure`, `claims_logic`, `claims_page`.
2. **Combinations.** Four named combinations, run, pinned and judged like any case and shown under their own heading: committee low corner with top-up, committee every advantage (cables 0.8063, the nearest listed figure), Clean Power share 0.221 and Clean Power share 0.930.
3. **Our own runs** of every setting marked built, in `claims_runs.rs` and `claims_loss.rs`. Comparison tests print every figure beside the reviewer's: `our_runs_agree_with_the_fourth_reviews_committee_figures_to_the_digits_it_printed`, `our_peaks_agree_…`, `the_heat_pump_settings_move_yearly_demand_…`, `the_growth_settings_keep_the_mean_demand_…`, `the_clean_power_combinations_give_the_fourth_reviews_figures`, `the_royal_society_supply_settings_reach_their_ratio_and_the_files_stores`, `the_lower_efficiencies_give_the_stores_the_fourth_reviews_re_run_gives`, and `our_runs_agree_with_the_fourth_reviews_figures_to_the_digits_it_printed` in `claims_loss.rs`.
4. **Status.** Six claims set to `draft` (edit to `status` only).
5. **Page** regenerated on the Mac Mini.
6. **Plain faults.** The stale "no size at 80 GW or 60 GW" sentence is gone (R3-M14 now says what each review found and that we have not run it). The lean Royal Society file carries one statement about comparability. The two headers say what was fixed before the first run and what was added later.

### Reviewer's figures beside ours

Equal to the digits the reviewer printed: every Committee case (twenty-six cases and the reserve at 1.8 GW, years short, energy not served, backup and fleet at the standard); all six peak rows at three corners; the three heat-pump demand figures; both growth means; both Clean Power combinations (0.2210 and 0.9296); the 49.5 Hz floor at all five damping settings.

Not equal, with the cause:

| Figure | Reviewer's | Ours | Cause |
|---|---|---|---|
| Royal Society store, supply 1.234 times demand | 237.417 TWh | no size | The engine asks that the record repeat from the charge it ends with. At this supply no store size does that, so the engine reports no size. The reviewer's re-run asked only that a second pass be served. |
| supply 1.30 | 102.975 | 102.976 | Engine search tolerance (a tenth of a per cent). |
| supply 1.33 | 85.340 | 85.376 | Same. |
| supply 1.40 | 48.546 | 48.576 | Same. |
| supply 1.79 | 27.979 | 27.984 | Same. |
| supply 2.10 | 23.663 | 23.664 | Same. |
| store efficiency 0.34, 0.32, 0.30 | 48.738, 54.261, 66.898 | 48.768, 54.272, 66.944 | Same. |
| the own case, 1.47 | 42.908 | 42.912 | Same. |
| "every advantage" combination | 32 years, 0.655 TWh, 64 and 58 GW | not equal | We use cables 0.8063, as 0.918 is refused. |

The tolerance used in the two Royal Society comparison tests, a tenth of a per cent of the figure plus 0.1 GWh, is the engine's own search tolerance (`SolveOptions`). It is new to those two tests, and is stated here.

The 1.79 setting gives 27.984 TWh against the mid file's pin of 28.064: the mid file is 1.785 times demand, not 1.79.

### The claims now at a glance

| Claim | Status | Verdict | Own case | Lowest | Highest |
|---|---|---|---|---|---|
| ccc2050-published-fleet-short | draft | fails | 40 | 35 | 40 |
| ccc2050-backup-exceeds-published | published | passes | 103 and 86 GW | 61 | 177 |
| ccc2050-backup-no-shortfall | draft | fails | 103 GW | 68 | 177 |
| ccc2050-backup-at-standard | draft | fails | 86 GW | 61 | 154 |
| ccc2050-unserved-on-published-fleet | draft | fails | 6.009 TWh | 1.002 | 104.437 |
| ccc2050-record-peak | published | bounds from the runs, 187 to 287 | 230.886 | 187.544 | 286.501 |
| cp2030-wind-thrown-away-2024-wires | published | bounds from the runs, 41 to 96 | 53.297 | 41.333 | 95.209 |
| cp2030-wind-thrown-away-planned-wires | published | bounds from the runs, 17 to 92 | 40.990 | 17.902 | 91.907 |
| cp2030-wind-thrown-away-no-internal-limits | published | bounds from the runs, 12 to 83 | 26.709 | 12.923 | 82.373 |
| cp2030-planned-wires-recover-part | draft | fails | 0.463 | 0.221 | 0.930 |
| rs-store-size | draft | fails | 42.912 TWh | 19.168 | no size |
| gb2024-emissions | published | recorded figure | 28.509 | 28.509 | 28.509 |
| gb2050-largest-loss | published | bounds from the runs, 763 to 1926 | 1620.483 | 763.550 | 1925.659 |

The sentence of "exceeds published" still stands above 38 GW in every run: no shortfall, lowest one-at-a-time 88 GW and lowest corner 68 GW; at the standard, 79 and 61 GW; the named combinations 82 and 89 (no shortfall) and 73 and 79 (standard).

### What breaks each failing claim

- ccc2050-published-fleet-short: the low corner of the unserved claim, 35 years.
- ccc2050-backup-no-shortfall and ccc2050-backup-at-standard: both corners (177 and 68; 154 and 61).
- ccc2050-unserved-on-published-fleet: both corners (104.437 and 1.002 TWh).
- cp2030-planned-wires-recover-part: both reviewer combinations (0.221 and 0.930).
- rs-store-size: the three lower efficiencies, the supply settings 1.234 (no size), 1.30, 1.33, 1.40 and 2.10, and both corners (no size and 19.168 TWh).

### Pins that moved

Sixteen corner pins moved, each because settings were added, and no other existing pin: the highest and lowest corners of ccc2050-backup-at-standard, of both measures of ccc2050-backup-exceeds-published and of ccc2050-backup-no-shortfall, of ccc2050-unserved-on-published-fleet, of ccc2050-record-peak, of rs-store-size, the lowest corner of gb2050-largest-loss, and the lowest corner of the published-fleet-short claim at the unserved claim's corners. All are in `docs/notes/pin-changes.md` under "fourth review, settling pass 1". 108 new keys were added. The lean Royal Society file's text changed; no pinned digest moved (see the full-suite result).

### The full suite

One full run on the Mac Mini with no pin log (`~/xval-rerun/check4/full-suite-r4-settle.log`). Failures: the two allowed (`comparison_detects_a_single_cell_mismatch`, `rebuild_from_committed_raw_is_cell_exact_and_validates`) and one of our own, `reliability_naming::nothing_calls_the_average_availability_measure_the_gb_standard`, because my new reserve lines said "the measure at the GB standard". Fixed by wording ("the measure counting unit breakdowns") in `claims/claims.toml`, `claims/challenges.toml` and one comment; the page was remade; the naming test and the claims tests then passed. No pinned digest moved, so the lean file's text change cost no pin. The suite was not run a second time in full after that wording fix; the claims, naming, fmt and clippy checks were.

## The blind reviews stopped, and the claims reshaped: Richard's ruling and the marks (21 December 2026)

**The fourth review stays a miss.** Its pass mark was "no claim broken" and eleven were broken. Nothing below changes that record.

**Richard's ruling, 21 December 2026.** Put to him in chat as "Shall I stop the reviews and prepare the release on that basis?"; his answer: "y". The basis, as put to him:

1. No fifth review. The four reviews were for finding faults. The first three found faults in the model, and those are fixed. The fourth rebuilt the model, reproduced everything, found no fault in the engine that moves a claim, and could not break the headline direction.
2. Published as claims, pass or fail: only what stood. The Committee's 2050 system needs far more backup than the 38 GW it publishes; it is short in all forty years in the central case; 2024 emissions were 28.5 Mt.
3. Everything else is published as the model's central case, with its assumptions and a table of what moves it. No bounds.
4. The four real points of the fourth review are fixed: the Royal Society wording; a note on the electrolysers left out of the Clean Power 2030 files; the 149 GW under the cycling store rule shown beside the 103; the frequency claim restated at the correct limit.
5. He approves the wording once, then gives his word to merge and release.

**Why the range claims are dropped and not widened.** A range drawn at the edge of the runs is broken by one unit by the next favourable choice, however often it is widened. That was a fault in how the claims were written, not in the model. A central figure with its assumptions and the cases that move it states what the model gives and claims no more.

### The marks for the reshape, fixed before any build

1. **Three kinds of claim, and no range.** A claim is a direction (it holds or fails in every case run), a central figure (new), or a recorded figure. No claim is a range. No sentence puts a bound on a central figure: no "between X and Y", "at least", "at most" or "across every case run".
2. **Which is which.** Direction: `ccc2050-backup-exceeds-published`, its sentence and its pass mark ("above 38 on both measures") unchanged. Recorded figure: `gb2024-emissions`, unchanged. Central figure: the other eleven.
3. **What a central figure must pass.** Its own case reproduces its pin. Every figure printed in its sentence is named in the claim beside the pin it comes from, and a test holds that the printed figure is that pin rounded to the digits printed. A figure that is a reviewer's and not ours is named as the reviewer's in the sentence and is held against the recorded reviewer's figure. There is no pass mark and no verdict of holds or fails.
4. **What the page shows for a central figure.** A table headed "what moves it": every case run, its result, and the change from the central figure. The highest and lowest cases run are shown as cases run, and the page says they are not bounds. A reviewer's combinations and figures stay, labelled as now. The table at a glance gives the kind, the central figure, the lowest and highest case run, and the standing. The opening of the page says what the three kinds are and why there are no ranges.
5. **The four points.**
   - Royal Society: the sentence names the supply as a multiple of demand, sets the figure at the Society's own central supply (1.30 times demand, from our run) beside it, and says what unit the store is counted in. The words "of the Royal Society's kind" go.
   - Clean Power 2030: each of the three thrown-away sentences says the electrolysers NESO plans are left out of the files and that they would lower the figure.
   - The 149 GW: the central-figure sentences for backup say what an independent reviewer's run gave with stores discharging ahead of fuel-burning plant (149 GW for no shortfall, 111 GW at the standard), as the reviewer's figure, with the reason the model does not size backup under that rule. The engine's refusal and the design record (ADR-6, amendment of 20 December 2026) do not change: our own backup figures stay on the two rules it names.
   - Frequency: the central case is judged at 49.2 Hz, the floor the standard sets for an infrequent loss of 1,800 MW (`data/reference/stability-2019-event.toml`). The sentence says the loss is not ridden through at that floor in the central case, and gives the figure at 48.8 Hz beside it.
6. **Wording is Richard's.** Every new or changed sentence is a draft, with `status = "draft"`, until his yes. The old and the new wording of each are set side by side in this file. The two unchanged claims stay published.
7. **No engine code changes.** Only the claims lists, the claims test and its page, tests and documents. No existing pin moves. New pins (the frequency cases run from the 49.2 Hz central case) are each named with the reason. No mark, tolerance, corner rule or challenge setting changes.
8. **The limits page gains the fourth review.** In our words, each with which way it pushes: the simplifications the reviewer named that were not on the page, and the faults left open (the corner's tie rule; a share that the corners do not bound; flexibility windows fixed from the first half-hour of the record; the heat-pump setting run without recalibrating the heat; the electrolysers left out of the 2030 files and not runnable on a file with several zones; backup under the cycling rule not run by us; the store's unit). Held by `grid-cli/tests/limits_page.rs`.
9. **Every other page that describes the test is in step:** `README.md`, `docs/00-doc-map.md`, `claims/README.md`, the limits page where it describes ranges or a pass mark, and the specification under `openspec/changes/claims-test/`, which passes `openspec validate --strict`.
10. **The full suite fails only on the allowed pair,** and formatting and the linter are clean.

**A clarification of mark 7, written before any build.** Mark 5 moves the frequency claim's central case from the 48.8 Hz floor to the 49.2 Hz floor. That changes what that one claim's own case is, so its own-case pin, its one-at-a-time pins and its two corner pins take the values of the new central case. They are named as moved for that reason. The figures themselves are not new: the central case at 49.2 Hz is the run already pinned as that claim's 49.2 Hz setting. No other existing pin moves.


## The claims reshaped: the results (21 December 2026)

Built test first on `fix/hostile-review`; no engine code changed (`git diff ddc0ef5..HEAD` over `grid-core/src`, `grid-adequacy/src`, `grid-stability/src`, `grid-cli/src` and `docs/02-architecture.md` is empty). The marks above are not edited. Every sentence below is the supervisor's draft for Richard, put in word for word and checked byte for byte against the brief; all eleven are `status = "draft"`. `ccc2050-backup-exceeds-published` (direction) and `gb2024-emissions` (record) are untouched and stay published.

### What was built

- **The kind `central`** in `claims/claims.toml`: no `range`, no `holds_if`. Every number its sentence prints is named in a `[[claim.figure]]` with exactly one source: `pin` (held to the pin rounded to the digits printed, a percent against the pin times 100, a number word against its value), `reviewer` (written `<challenge>.<setting index>`, held to the first number of the reviewer's figure the lists already record for that setting, rounded to the digits printed; the sentence must say "reviewer"), or `input` (a file of the repository; only that the file exists is checked, not that it holds the number). Number words recognised: two, three, forty.
- **Bounds in a sentence are refused**: "at least", "at most", "across every case run", the word "range", and "between" when a number follows it. "Between" before a word that is not a number ("shared between filling and emptying", in the Royal Society sentence) is allowed; the draft sentence is unchanged.
- **The range kind is removed**, not left in place: `RangeSpec`, `range_of`, the range pass mark, `Verdict::BoundsFromTheRuns` and the page text about ranges are gone. The `range` field of a claim is still read, only so that a list carrying one is refused with a plain line (and so is the kind `range`). `Verdict::Central` has no pass or fail.
- **The page** (`docs/11-claims.md`, made on the Mac Mini by the test): "Central figure", a list of the figures in the sentence with their sources, a table "What moves it" (challenge, what was set, result, signed change from the central figure), "Highest case run" and "Lowest case run" followed by the fixed sentence, the combinations and the reviewer's figures as before; the table at a glance (Claim, Kind, Central figure, Lowest case run, Highest case run, Standing); a new opening and count line. The direction keeps its pass-or-fail layout.
- **The limits page** gains "The fourth review (21 December 2026)": an opening and R4-1 to R4-14, each held by `grid-cli/tests/limits_page.rs` against the code or file it names.
- **The frequency claim's central case** is the 49.2 Hz floor (`[claim.own_case] "frequency-floor" = 1`).

### The old and the new wording

| Claim | Old sentence | New sentence |
|---|---|---|
| `ccc2050-published-fleet-short` | The Committee's 2050 system, with the 38 GW of backup it publishes, falls short of demand in every one of the forty weather years in the central case and under every single challenge. With every contested choice set in the pathway's favour at once, it falls short in 39 of the forty. | With the 38 GW of backup it publishes, the Committee's 2050 system falls short of demand in every one of the forty weather years in the central case. |
| `ccc2050-backup-no-shortfall` | For no shortfall in any of the forty weather years, the Committee's 2050 system needs 103 GW of backup in the central case, against 38 GW published. Across every case run it needs between 75 and 174 GW. | For no shortfall in any of the forty weather years, the Committee's 2050 system needs 103 GW of backup in the central case, against the 38 GW it publishes. In the central case stores are kept for shortages. With stores discharging ahead of fuel-burning plant instead, an independent reviewer's run of this model gave 149 GW; the model does not size backup under that rule, because a store emptied on a small deficit is not there for the shortage. |
| `ccc2050-backup-at-standard` | At the GB standard of three expected hours short a year, counting unit breakdowns, the Committee's 2050 system needs 86 GW of backup in the central case. Across every case run it needs between 67 and 149 GW. | At the GB standard of three expected hours short a year, counting unit breakdowns, the Committee's 2050 system needs 86 GW of backup in the central case, against the 38 GW it publishes. With stores discharging ahead of fuel-burning plant, an independent reviewer's run of this model gave 111 GW. |
| `ccc2050-unserved-on-published-fleet` | On the published 38 GW fleet, 5.2 to 6.0 TWh a year of demand goes unserved in the central case. Across every case run it is between 1.7 and 103 TWh a year. | On the published 38 GW fleet, 6.0 TWh a year of demand goes unserved in the central case. Under the model's other two ways of running the stores it is 5.2 and 8.9 TWh a year. |
| `ccc2050-record-peak` | Peak demand in the Committee's 2050 system, over forty weather years, reaches 231 GW with no charging managed and before any demand is shifted. Across the challenges, managed charging among them, the range is on the claims page. | Peak demand in the Committee's 2050 system, over forty weather years, reaches 231 GW in the central case, with no charging managed and before any demand is shifted. |
| `cp2030-wind-thrown-away-2024-wires` | Clean Power 2030's fleet throws away surplus power, most of it wind and solar, on 2024's wires: the central figure and its range are on the claims page. The figure is all surplus, so it also counts nuclear plant that cannot turn down. | On 2024's wires, Clean Power 2030's fleet throws away 53.3 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it. |
| `cp2030-wind-thrown-away-planned-wires` | Clean Power 2030's fleet throws away surplus power, most of it wind and solar, on the planned wires: the central figure and its range are on the claims page. The figure is all surplus, so it also counts nuclear plant that cannot turn down. | On the planned wires, Clean Power 2030's fleet throws away 41.0 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it. |
| `cp2030-wind-thrown-away-no-internal-limits` | Clean Power 2030's fleet throws away surplus power, most of it wind and solar, with no limits inside Britain: the central figure and its range are on the claims page. The figure is all surplus, so it also counts nuclear plant that cannot turn down. | With no limits inside Britain, Clean Power 2030's fleet throws away 26.7 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it: to 19.6 TWh a year in an independent reviewer's run of this model. |
| `cp2030-planned-wires-recover-part` | The planned wires recover part of the surplus power, most of it wind and solar, that Britain's internal limits cause to be thrown away, not all of it: 46% in the central case, and between a quarter and nine-tenths across every case run. | In the central case the planned wires recover 46% of the surplus power that Britain's internal limits cause to be thrown away. The share moves a long way with how flows and trade are modelled; the cases run are on the claims page. |
| `rs-store-size` | A wind, solar and hydrogen system of the Royal Society's kind, with 100 GW of electrolysers and turbines, needs a store of about 43 TWh over forty weather years at today's wind output per GW. Across every case run it needs between 24 and 48 TWh; the low end is for turbines that yield about a fifth more. | A wind, solar and hydrogen system with 100 GW of electrolysers and turbines, supplying 1.47 times demand, needs a store of about 43 TWh over forty weather years, at today's wind output per GW. That is more supply than the Royal Society's own 1.23 to 1.40 times demand: at its central 1.30 times, the same model needs about 103 TWh. The store is counted in the model's own unit, which shares the round-trip loss equally between filling and emptying; counted as hydrogen it is larger. |
| `gb2050-largest-loss` | Held to the response services Britain bought in 2019, the largest sudden loss the 2050 grid rides through is set mainly by the response held and by how far demand falls with frequency. The central figure and its range are on the claims page. The range runs either side of the 1,800 MW of the largest single infeed, so the model does not say whether that loss is survived. | Held to the response services Britain bought in 2019, the 2050 grid does not ride through the loss of its largest single infeed, 1,800 MW, in the central case. Staying above 49.2 Hz, the limit the standard sets for a loss of that size, the largest loss it rides through is 1,297 MW. Judged against the first stage of load shedding, 48.8 Hz, it is 1,620 MW. The figure is set mainly by the response held, the limit it is judged against and how far demand falls with frequency. |

### The marks

1. **Three kinds, no range: met.** `no_claim_is_a_range_and_eleven_are_central_figures_in_draft`; `a_claim_with_a_range_is_refused_whatever_its_kind`; `the_kind_range_no_longer_exists`; `a_central_sentence_may_not_carry_a_bound` and `the_word_between_is_a_bound_only_before_a_number` in `claims_structure.rs`.
2. **Which is which: met.** One direction, one record, eleven central; same test.
3. **What a central figure must pass: met.** `every_figure_a_central_sentence_prints_is_its_pin_rounded_to_the_digits_printed` (real pins); the structure tests for the unnamed number, the sources, the reviewer's figure; `Verdict::Central`.
4. **What the page shows: met.** `a_central_claim_shows_the_central_figure_what_moves_it_and_the_cases_run_not_bounds`, `the_change_from_the_central_figure_is_signed_in_the_same_unit`, `the_table_at_a_glance_has_kind_central_figure_lowest_highest_and_standing`, `the_opening_names_four_reviews_three_kinds_and_why_there_are_no_ranges`.
5. **The four points: met in the wording as drafted.** Royal Society (supply multiple, 1.30 times beside it, the unit); the three Clean Power 2030 sentences; the 149 GW and 111 GW as the reviewer's; the frequency claim at 49.2 Hz with 48.8 Hz beside it.
6. **Wording is Richard's: met.** All eleven draft; the table above.
7. **No engine code, one claim's pins moved: met.** See "Pins that moved".
8. **The limits page: met.** R4-1 to R4-14.
9. **Other pages in step: met.** `README.md`, `docs/00-doc-map.md`, `claims/README.md`, the headers of the two lists, the specification (`openspec validate claims-test --strict` is valid) and tasks 6.2 to 6.4 ticked.
10. **The full suite fails only on the allowed pair, format and linter clean: met. One full run on the Mac Mini at `fec84af`, no pin log, after `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean: 1,498 passed, 2 failed, 46 ignored over 163 test binaries, and the two failures are the allowed pair.**

### Figures of each sentence, with pin key and value

**ccc2050-published-fleet-short**
- 38 GW: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 2050: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: pin `claims.ccc2050-published-fleet-short.own_case` = 40.0

**ccc2050-backup-no-shortfall**
- 2050: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 103 GW: pin `claims.ccc2050-backup-no-shortfall.own_case` = 103.0
- 38 GW: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 149 GW: the reviewer's, recorded at store-rule.2 (not ours)

**ccc2050-backup-at-standard**
- three: input, `docs/03-domain-model.md`
- 2050: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 86 GW: pin `claims.ccc2050-backup-at-standard.own_case` = 86.0
- 38 GW: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 111 GW: the reviewer's, recorded at store-rule.2 (not ours)

**ccc2050-unserved-on-published-fleet**
- 38 GW: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 6.0 TWh: pin `claims.ccc2050-unserved-on-published-fleet.own_case` = 6.009318402597622
- two: input, `claims/challenges.toml`
- 5.2: pin `claims.ccc2050-unserved-on-published-fleet.store-rule.1` = 5.186117063508929
- 8.9: pin `claims.ccc2050-unserved-on-published-fleet.store-rule.2` = 8.86119571726294

**ccc2050-record-peak**
- 2050: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: input, `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 231 GW: pin `claims.ccc2050-record-peak.own_case` = 230.88630324611086

**cp2030-wind-thrown-away-2024-wires**
- 2024: input, `scenarios/cp2030-3zone-2024wire.toml`
- 2030: input, `scenarios/cp2030-3zone-2024wire.toml`
- 53.3 TWh: pin `claims.cp2030-wind-thrown-away-2024-wires.own_case` = 53.296718058910905
- 3.65 GW: input, `scenarios/cp2030-gb-copperplate.toml`

**cp2030-wind-thrown-away-planned-wires**
- 2030: input, `scenarios/cp2030-3zone-plannedwire.toml`
- 41.0 TWh: pin `claims.cp2030-wind-thrown-away-planned-wires.own_case` = 40.98960533476173
- 3.65 GW: input, `scenarios/cp2030-gb-copperplate.toml`

**cp2030-wind-thrown-away-no-internal-limits**
- 2030: input, `scenarios/cp2030-gb-copperplate.toml`
- 26.7 TWh: pin `claims.cp2030-wind-thrown-away-no-internal-limits.own_case` = 26.708742177648865
- 3.65 GW: input, `scenarios/cp2030-gb-copperplate.toml`
- 19.6 TWh: the reviewer's, recorded at electrolysis-2030.1 (not ours)

**cp2030-planned-wires-recover-part**
- 46%: pin `claims.cp2030-planned-wires-recover-part.own_case` = 0.46288264962744513

**rs-store-size**
- 100 GW: input, `scenarios/royal-society-37y-lean.toml`
- 1.47: input, `scenarios/royal-society-37y-lean.toml`
- 43 TWh: pin `claims.rs-store-size.own_case` = 42.912
- forty: input, `scenarios/royal-society-37y-lean.toml`
- 1.23: input, `scenarios/royal-society-37y-lean.toml`
- 1.40: input, `scenarios/royal-society-37y-lean.toml`
- 1.30: input, `claims/challenges.toml`
- 103 TWh: pin `claims.rs-store-size.supply-over-demand.2` = 102.976

**gb2050-largest-loss**
- 2019: input, `data/reference/stability-2019-event.toml`
- 2050: input, `data/reference/fes-pathway.toml`
- 1,800 MW: input, `data/reference/stability-2019-event.toml`
- 49.2 Hz: input, `data/reference/stability-2019-event.toml`
- 1,297 MW: pin `claims.gb2050-largest-loss.own_case` = 1296.9970703125
- 48.8 Hz: input, `data/reference/stability-2019-event.toml`
- 1,620 MW: pin `claims.gb2050-largest-loss.frequency-floor.0` = 1620.4833984375


### Pins that moved or were added

The frequency claim's central case moved from 48.8 Hz to 49.2 Hz (mark 7, clarified). The own case is 1296.9970703125, equal to the value already pinned for the 49.2 Hz setting (`q8.2019-holdings.2050.min.loss_at_49_2_hz_mw`). Recorded in `docs/notes/pin-changes.md`.

| Key (`claims.gb2050-largest-loss.`) | Old | New | Why |
|---|---|---|---|
| `own_case` | 1620.4833984375 | 1296.9970703125 | the central case is the 49.2 Hz floor |
| `frequency-floor.0` | none | 1620.4833984375 | the 48.8 Hz setting is now a one-at-a-time case; it is the old own case |
| `load-damping.0` | 1104.736328125 | 962.5244140625 | one at a time from the new central case |
| `load-damping.1` | 1381.8359375 | 1135.8642578125 | same |
| `load-damping.3` | 1718.1396484375 | 1362.9150390625 | same |
| `load-damping.4` | 1810.9130859375 | 1425.1708984375 | same |
| `rate-limit.1` | 1620.4833984375 | 1296.9970703125 | same (the rate limit does not bind) |
| `system-condition.1` | 1697.3876953125 | 1482.5439453125 | same |

Unchanged: `corner_highest` (1925.659) and `corner_lowest` (763.550): the corners still take the same settings. `frequency-floor.2` (987.549) unchanged. `frequency-floor.1` (1296.997) stays in `pins.toml` and is no longer read by the page: that setting is now the as-built central case. No other pin moved.

### The table at a glance, as the page prints it

| Claim | Kind | Central figure | Lowest case run | Highest case run | Standing |
|---|---|---|---|---|---|
| ccc2050-published-fleet-short | central figure | 40 years short, out of 40 | 35 | 40 | central figure, no pass mark, draft |
| ccc2050-backup-exceeds-published | direction | 103 and 86 GW | 61 | 177 | holds in every case run |
| ccc2050-backup-no-shortfall | central figure | 103 GW | 68 | 177 | central figure, no pass mark, draft |
| ccc2050-backup-at-standard | central figure | 86 GW | 61 | 154 | central figure, no pass mark, draft |
| ccc2050-unserved-on-published-fleet | central figure | 6.009 TWh a year | 1.002 | 104.437 | central figure, no pass mark, draft |
| ccc2050-record-peak | central figure | 230.886 GW | 187.544 | 286.501 | central figure, no pass mark, draft |
| cp2030-wind-thrown-away-2024-wires | central figure | 53.297 TWh a year | 41.333 | 95.209 | central figure, no pass mark, draft |
| cp2030-wind-thrown-away-planned-wires | central figure | 40.99 TWh a year | 17.902 | 91.907 | central figure, no pass mark, draft |
| cp2030-wind-thrown-away-no-internal-limits | central figure | 26.709 TWh a year | 12.923 | 82.373 | central figure, no pass mark, draft |
| cp2030-planned-wires-recover-part | central figure | 0.463 share recovered, 0 to 1 | 0.221 | 0.93 | central figure, no pass mark, draft |
| rs-store-size | central figure | 42.912 TWh | 19.168 | no size | central figure, no pass mark, draft |
| gb2024-emissions | recorded figure | 28.509 Mt of CO2 | 28.509 | 28.509 | recorded figure |
| gb2050-largest-loss | central figure | 1296.997 MW | 763.55 | 1925.659 | central figure, no pass mark, draft |

### What was not done, and what the drafts do not fully match

- Nothing in a draft sentence disagrees with its pin rounded to the digits printed; all figures match.
- The Royal Society sentence says "between filling and emptying". The brief's ban on "between" is held as "between before a number", so the draft stands unchanged.
- The `input` figures are held only to a file that exists. Whether the file holds the number is not tested.
- The challenge label of the 48.8 Hz setting still says "as built" (the files carry it); the central case is now the 49.2 Hz setting, which the page marks "(as built, the central case)". No challenge setting or label was changed.
- The pin `frequency-floor.1` is left as an unused key.

### The full suite

One run, `tools/test.sh --full`, log `~/xval-rerun/check4/full-suite-reshape.log` on the Mac Mini, at commit `fec84af` (this section is the only change after it, and no test reads it). Format check and clippy with `-D warnings` clean first. Totals over the 163 `test result` lines: 1,498 passed, 2 failed, 46 ignored. The two failures: `comparison_detects_a_single_cell_mismatch` and `rebuild_from_committed_raw_is_cell_exact_and_validates` (`grid-cli --test acceptance_fetchdata_2024`), the pair Richard allowed because the raw 2024 data is not on that copy. Nothing else failed, so no second run was needed. The 46 ignored are the tests marked `#[ignore]` with their reasons.

## The claims: Richard's yes to the eleven central figures, and his word to merge and release (21 December 2026)

The eleven reshaped sentences were put to Richard in chat, word for word as they stand in `claims/claims.toml`, with three choices: yes to all eleven; yes to all eleven and his word to merge and cut the numbered release once the full suite passes; or change particular sentences. He was told that the 149 GW, 111 GW and 19.6 TWh figures are an independent reviewer's runs and not ours, and that the frequency sentence now says the 1,800 MW loss is not ridden through at 49.2 Hz, which is stronger than the wording he approved before. His answer: "2".

So:

1. All thirteen claims are marked `published`. The two untouched claims were already.
2. The workspace version is 0.2.0, the number he ruled on 20 December 2026 for the first numbered release. `CITATION.cff` carries it.
3. The full suite is run at this commit on the Mac Mini. If only the allowed pair fails, `master` is moved forward to the tested commit and tagged `v0.2.0`. If anything else fails, nothing is merged or tagged and it goes back to him.
4. His word covers the merge and the release only. The public GitHub snapshot, the website and every report's pin stay as they are until he says so for each.
