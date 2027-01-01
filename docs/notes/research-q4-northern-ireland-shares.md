# Q4 — Northern Ireland's share of UK generation and demand

Every figure below is marked **[T]** transcribed from a published table or
sentence, or **[C]** constructed by me from transcribed figures (arithmetic
shown). No repo file was edited; nothing was written to the vault.

---

## 1. The demand share

**Confirmed. 2.90% in 2024, and 2.83–3.00% across 2019–2024.** The file's
"~2.9–3%" is right, and is now citable rather than asserted.

| Year | UK total electricity consumed (GWh) | Northern Ireland (GWh) | NI share |
|---|---|---|---|
| 2019 | 297,140.6 | 8,418.7 | 2.83% |
| 2020 | 279,555.7 | 8,397.0 | 3.00% |
| 2021 | 285,228.6 | 8,373.6 | 2.94% |
| 2022 | 271,967.1 | 8,078.1 | 2.97% |
| 2023 | 270,336.4 | 7,769.9 | 2.87% |
| 2024 | 272,479.2 | 7,890.4 | **2.90%** |

All GWh figures **[T]**, row "Total electricity consumed", Table 1 sheet
"Generation and supply", DESNZ *Regional Electricity Generation and Supply
Timeseries 2025* (.xlsx), published 18 December 2025. Percentages **[C]**
(NI ÷ UK).

DESNZ states the same number in prose: "The majority of consumption came from
England (81.2 per cent), 9.8 per cent from Scotland, 6.1 per cent from Wales and
2.9 per cent from Northern Ireland" — **[T]**, p.2, *Electricity generation and
supply in Scotland, Wales, Northern Ireland, and England, 2020 to 2024*.

On the **generation** side NI is 3.08% (8,770.7 / 284,956.2 GWh, 2024) **[C]**
from the same table; DESNZ's prose rounds this to 3.1% **[T]**, p.2. DESNZ adds:
"Northern Ireland's shares are similar for supply and consumption" **[T]**, p.3.

**Why this matters to the convention:** 3.08% generation against 2.90%
consumption is a 0.18-percentage-point imbalance. In aggregate, carrying UK
demand and UK plant together really does preserve the ratio to better than a
fifth of one per cent. The existing reasoning is sound as far as it goes.

---

## 2. Capacity by technology, UK and Northern Ireland

Two separate sources, because no single published table covers both renewables
and thermal plant by nation.

### 2a. Renewables — end-2024 installed capacity (MW)

| Technology | UK | Northern Ireland | NI share |
|---|---|---|---|
| Onshore wind | 16,166.2 | 1,471.1 | **9.10%** |
| Offshore wind | 15,915.7 | **0** | 0.00% |
| Solar PV | 18,279.9 | 370.8 | 2.03% |
| Hydro | 1,898.8 | 11.2 | 0.59% |
| Bioenergy (landfill + sewage gas + AD + biomass & waste) | 8,327.5 | 165.3 | 1.98% |
| **Total renewables** | **60,595.8** | **2,018.3** | **3.33%** |

MW figures **[T]**, sheet "MW2024", DESNZ *Regional Statistics 2003–2024:
Installed Capacity (MW)* (.xlsx), rows "Northern Ireland" and "UK Total",
published 30 September 2025 alongside *Regional renewable electricity in 2024*.
Shares and the bioenergy aggregate **[C]**.

End-2023 on the same basis, since CB7's base year is 2023 **[T]** sheet
"MW2023": onshore wind NI 1,446.9 / UK 15,423.7 = **9.38%** **[C]**; solar
NI 364.4 / UK 16,198.4 = 2.25% **[C]**; total renewables NI 1,987.5 / UK
56,463.9 = 3.52% **[C]**.

Corroboration that NI has no offshore wind: the load-factor table in the same
article gives NI's offshore wind load factor as "n/a" while all three other
nations have one **[T]**, Table 2, *Regional renewable electricity in 2024*, p.4.

### 2b. Thermal and nuclear — major power producers, May 2025 (MW)

| Fuel | UK | Northern Ireland | NI share |
|---|---|---|---|
| Natural gas | 30,710 | 1,029 | 3.35% |
| Diesel / gas oil | 932 | 169 | 18.13% |
| Nuclear | 5,883 | **0** | 0.00% |
| Pumped hydro | 2,600 | **0** | 0.00% |
| Biomass | 3,329.6 | 0 | 0.00% |

UK totals **[T]**, Table 5.11.A, DUKES 5.11 *Power stations in the United
Kingdom, May 2025*. NI totals **[C]**, summed by me from the station-level
"5.11 Full list" sheet filtered on Country = "Northern Ireland" **[T]**:
natural gas = EP Ballylumford CCGT 616 + CoolkeeraghESB C30 413; diesel/gas oil
= EP Ballylumford 116 + CoolkeeraghESB GT8 53.

DESNZ states the nuclear point in prose: "Scotland and England are the only
nations with nuclear power plants" **[T]**, p.3 of the nations article.

**Caveat on 2b — the table is incomplete for NI.** Kilroot, which stopped
burning coal in 2023 and switched to gas in 2024, does not appear anywhere in
DUKES 5.11. NI's true gas capacity is therefore higher than 1,029 MW, so the
3.35% is a floor, not the answer. The transmission operator's own count is
better for NI: **2,156 MW of dispatchable generation in Northern Ireland at
31 December 2024** (against 6,346 MW in the Republic, 8,502 MW all-island),
plus 1,196 MW utility-scale wind, 114 MW solar and 212 MW batteries **[T]**,
Table 3, EirGrid/SONI *All-Island Transmission System Performance Report 2024*
(April 2025), p.14. There is no equivalent UK-wide table on that basis, so this
cannot be turned into a UK share without constructing one.

### 2c. The load-bearing check: **CB7's own capacity base includes Northern Ireland**

This is the finding that decides whether any of the above matters. CB7's
2023 starting capacities can be tested against DESNZ's end-2023 nation figures:

| | CB7 Fig 7.5.3, 2023 | DESNZ UK **incl.** NI | DESNZ **GB only** |
|---|---|---|---|
| Onshore wind | 15.39 GW | 15.42 GW (−0.03) | 13.98 GW (+1.41) |
| Offshore wind | 14.75 GW | 14.73 GW (+0.02) | 14.73 GW (+0.02) |
| Solar PV | 16.24 GW | 16.20 GW (+0.04) | 15.83 GW (+0.41) |

CB7 figures **[T]**, sheet 7.5.3 "Capacity mix", *The Seventh Carbon Budget —
Charts and data in the report v2* (.xlsx). DESNZ figures **[T]** as above.
Differences **[C]**.

Onshore wind matches the UK-including-NI total to 0.03 GW and misses the
GB-only total by 1.41 GW. **CB7 is a UK-including-Northern-Ireland fleet.** The
scenario is genuinely carrying NI's 1.4 GW of onshore wind and 0.4 GW of solar
inside a zone labelled GB. The convention's premise is correct; it is now
verified rather than assumed.

---

## 3. The Moyle interconnector

**Nameplate 500 MW; operational import 441 MW; the operator plans on 258 MW.**

| Quantity | Value | Source |
|---|---|---|
| Nameplate capacity | 500 MW (two 250 MW HVDC submarine cables, Islandmagee ↔ Auchencrosh) | **[T]** Table 5.11.B, DUKES 5.11; Mutual Energy |
| First operation | 2002 (commissioned 2001) | **[T]** Table 5.11.B, DUKES 5.11 |
| Operational **import** capacity | **441 MW** | **[T]** §5.2.5, p.49, All-Island Transmission System Performance Report 2024 |
| Operational **export** capacity | **410 MW** max | **[T]** same |
| Assumed winter contribution | **258 MW** (median scenario, "based on historical flows and following discussion with National Energy System Operator") | **[T]** SONI *Winter Outlook 2024/25*, p.15 |
| NI ↔ Republic, by contrast | 540 MW North–South 275 kV tie (1996), plus two 110 kV ties; a new 1.5 GW interconnector due fully operational 2026 | **[T]** DUKES 5.11.B; CCC NI CB4 p.63 |

Mutual Energy, the owner, states plainly why nameplate is not available: "due to
constraints on the transmission networks at either end of the interconnector,
the commercial capacity of the interconnector is lower than this" **[T]**,
mutual-energy.com/electricity.

### Is Northern Ireland genuinely on the Irish synchronous system?

**Yes, and the practical consequence is exactly the one the change wants to
name.** Northern Ireland and the Republic form a single alternating-current
system: "The Ireland and Northern Ireland transmission systems are electrically
connected by means of a 275 kV double-circuit… from Louth station in Co. Louth
(IE) to Tandragee station in Co. Armagh (NI)", plus two 110 kV connections
**[T]**, §3.1, p.12, All-Island Transmission System Performance Report 2024. The
two grids are planned, operated and reported as one machine — the operators
publish a single all-island peak demand (7,148 MW on 27 November 2024) and a
single all-island generation capacity table **[T]**, pp.13–14. Northern Ireland
is not a region of the British grid that happens to be far away; it is a region
of the Irish grid.

In plain terms: inside the island of Ireland, power sharing is an ordinary
alternating-current business with no fixed ceiling short of the wires
themselves. Sharing with Great Britain is a different kind of thing entirely —
it happens only through Moyle, a direct-current link with converter stations at
each end, and it is capped at 441 MW in and 410 MW out. Great Britain and
Northern Ireland do not share frequency, so there is no automatic mutual
support at all: a British shortfall cannot pull on Northern Irish inertia, and
vice versa. Everything that crosses is scheduled, limited, and stops at the
number above.

### Annual availability, from the operator's own reports

| Year | Availability | Note |
|---|---|---|
| 2017 | **69.69%** | subsea cable fault on Pole 1, ~7-month outage, capacity restricted to 250 MW during it **[T]** |
| 2018 | 99.63% | **[T]** |
| 2020 | 99.37% | **[T]** |
| 2021 | 97.98% | **[T]** |
| 2022 | **79.48%** | control-system upgrade **[T]** |
| 2023 | 99.26% (headline) / 99.05% (section 5.2.6) | the 2023 report gives two different numbers **[T]** |
| 2024 | 98.32% | **[T]** |

Each **[T]** from the corresponding year's EirGrid/SONI *All-Island Transmission
System Performance Report*. The 2023 internal inconsistency is worth knowing
before anyone quotes it.

**Longer history:** faults from 2010 onwards left the link at part capacity for
extended spells, and new metallic return conductors were laid in 2016 to restore
full rating. I could not verify that chronology against a primary source in the
time available — the secondary accounts (Wikipedia, trade press) agree, and the
1997–2016 SONI reports are not in the current publication series. **Treat the
pre-2014 chronology as unverified.** The 2017 and 2022 dips above are primary
and sufficient to make the point.

### How hard the wire is already worked

In 2024 NI received a net 2,497.2 GWh from Scotland over Moyle **[T]** (row
"Electricity transferred to Northern Ireland (net of receipts)", DESNZ Table 1)
— an average flow of **284 MW**, which is **64.5% of the 441 MW operational
import limit**, sustained year-round **[C]** (2,497.2 GWh ÷ 8,784 h). In the
same year NI sent a net 2,389.9 GWh south to the Republic **[T]**. Northern
Ireland is, in flow terms, largely a transit point between Scotland and the
Republic — and the Scottish leg is already running at roughly two-thirds of its
usable rating on average.

---

## 4. Does the CCC separate Northern Ireland anywhere?

**The repo's assertion is right about the Seventh Carbon Budget itself and wrong
about the CCC.** Both halves matter.

**Verified absent from CB7:**

- The full dataset (`The-Seventh-Carbon-Budget-full-dataset.xlsx`) carries a
  `country` column on all four data sheets — economy-wide, sector, subsector and
  measure level. Its only value, on every populated row of all four sheets
  (roughly 239,600 rows), is "United Kingdom". **[C]**, by enumerating the column.
- The charts-and-data workbook (136 sheets) contains no cell anywhere with the
  string "Northern Ireland". **[C]**, by scanning every string cell.
- The report's own section on the devolved nations (§3.4, pp.80–82) gives
  emissions shares only — "emissions in Northern Ireland made up 5% of 2022 UK
  emissions" **[T]**, p.80 — no electricity capacity, no demand, no generation.
  It explicitly defers: nation-specific "emissions pathways and detailed
  assessments of sectoral contributions) will be given in their respective
  Target Advice reports, which are due to be published in 2025" **[T]**, p.81.

**But CB7 does say how NI is treated, and this belongs in the declaration:**

> "Electricity supply: the modelling for electricity supply is plant-specific
> and considers existing power plants. In particular, **Northern Ireland is
> modelled as part of the all-island of Ireland system.**"
> — **[T]**, §3.4.3, p.82, *The Seventh Carbon Budget*.

**And the CCC does separate NI, one month later, in the same advice package.**
*Northern Ireland's Fourth Carbon Budget* (CCC, March 2025) is a companion to
CB7 — the CCC's own corrections log treats them as one publication, titled
"Seventh Carbon Budget **and devolved carbon budgets** advice — corrections
log" **[T]**. Its electricity supply section states **[T]**, pp.62–63:

- modelling approach "consistent with our electricity system modelling for our
  advice on the UK's Seventh Carbon Budget, and models the I-SEM at plant level
  on an hourly basis **out to 2050**";
- NI annual electricity demand: 7 TWh in 2022 → **16 TWh by 2040**;
- NI variable renewables capacity: **1.8 GW in 2023 → 5.5 GW by 2040**,
  "including a mix of **offshore wind**, onshore wind, and solar";
- NI low-carbon dispatchable capacity: **0.55 GW by 2040**;
- NI grid storage: **1.5 GW (114 GWh) in 2040**;
- 1.5 GW of *new* GB–island-of-Ireland interconnector capacity by 2040;
- no nuclear in Northern Ireland in any year.

Three caveats before anyone uses these to build a derate. (i) They are 2040
figures; the CCC publishes no NI capacity number for **2050**, which is the year
our scenario runs. (ii) They belong to the "Northern Ireland Net Zero Pathway",
which the CCC distinguishes from the "Balanced Pathway for Northern Ireland" —
though the stated difference between the two is the relocation of direct air
capture, not the power fleet **[T]**, p.39. (iii) NI is modelled inside the
all-island market, so these are not a clean subset of a UK total and cannot
simply be subtracted from CB7's UK figures.

**So the accurate sentence for the file is not "not separable from any CB7
table" but: "CB7 publishes no Northern Ireland split; the CCC's companion
Northern Ireland Fourth Carbon Budget advice (March 2025) does, but only to
2040, on an all-island modelling boundary, so no 2050 subtraction is available."**

---

## 5. Does "adequacy ratios approximately unaffected" survive?

Mostly yes — but for a better reason than the file gives, and the audit's
grounds for doubting it turn out to be a present-day fact that the CCC's own
pathway erases by 2040. Three things are now on the record. First, the aggregate
claim holds and is measurable: NI is 2.90% of UK consumption and 3.08% of UK
generation, an imbalance of 0.18 percentage points, stable across six years —
carrying UK demand and UK plant together really does preserve the ratio.
Second, the technology skew the audit suspected is real **today** — NI holds
9.1% of UK onshore wind, 0% of offshore, 0% of nuclear, 0% of pumped hydro,
2.0% of solar — but it does not survive into the modelled fleet. On the CCC's
own numbers, NI holds 5.5 GW of the UK's 202.4 GW of variable renewables at
2040 (**2.7%**) and 0.55 GW of its 14.61 GW of low-carbon dispatchable
(**3.8%**), against a 2.9% demand share **[C]** — because the CCC gives NI
offshore wind by 2040, the present-day onshore skew washes out. If instead you
project today's technology shares onto CB7's 2050 fleet you get NI holding 2.07%
of variable renewables against 2.9% of demand **[C]** — a skew in the
*conservative* direction, the opposite of what the audit assumed. Either way
the effect is a fraction of a per cent on the ratio, and the honest statement is
that the composition effect is small and its **sign is not established**.
Third — and this is what should actually replace the sentence — the real defect
was never the ratio. It is deliverability. The scenario lets 2.9% of demand and
its matching plant trade freely with the rest of the zone across a link whose
operational import capacity is 441 MW, already carrying 284 MW on annual
average, into a system the CCC itself models as part of Ireland rather than
Great Britain. That is unambiguous, it is documented, and it does not depend on
any composition argument.

**Suggested replacement for the declaration** (wording for the primary session
to accept, amend or reject — I have not touched the file):

> UK-AS-GB CONVENTION: every CCC number is UNITED KINGDOM scope; the engine
> models GB. CB7's capacity base is verified UK-including-NI — its 2023 onshore
> wind of 15.39 GW matches the DESNZ UK total of 15.42 GW and misses the GB-only
> total of 13.98 GW by 1.41 GW. Northern Ireland is 2.90% of UK electricity
> consumption and 3.08% of UK generation (DESNZ, 2024), so carrying demand and
> fleet together preserves the aggregate supply/demand ratio to within 0.2
> percentage points and no invented derate is applied. Two consequences travel
> with every CCC-derived output. (1) Absolute GB quantities (TWh, GW, £) are
> overstated by roughly 3%. (2) Folding NI into a single copperplate zone
> assumes unconstrained sharing with a system that is synchronously part of
> Ireland, not Great Britain — the CCC models it that way itself (CB7 p.82) —
> across a link with an operational import capacity of 441 MW (SONI, 2024) that
> already carries 284 MW on annual average. Direction: adequacy-FAVOURABLE for
> shortfall events localised in Northern Ireland, adequacy-unfavourable for
> events localised in Great Britain, and it omits the Republic's plant that
> actually backs Northern Ireland up. The composition effect is separate and
> small: NI holds 9.1% of UK onshore wind and none of the offshore, nuclear or
> pumped hydro today, but on the CCC's own Northern Ireland pathway holds 2.7%
> of variable renewables and 3.8% of low-carbon dispatchable capacity at 2040
> against a 2.9% demand share, so its sign at 2050 is not established.
> Modelling NI separately is not available: CB7 publishes no NI split, and the
> CCC's companion NI Fourth Carbon Budget advice (March 2025) publishes NI
> capacity only to 2040 on an all-island boundary. Disclosure is the remedy,
> not correction.

---

## 6. Sources

**Climate Change Committee**

- *The Seventh Carbon Budget* (February 2025) — §3.4 pp.80–82 (devolved
  emissions and the all-island electricity modelling statement); §7.5
  (electricity supply). https://www.theccc.org.uk/publication/the-seventh-carbon-budget/
- *The Seventh Carbon Budget — Charts and data in the report v2* (.xlsx), sheet
  7.5.3 "Capacity mix". Local copy: `/private/tmp/ccc/`
- *The Seventh Carbon Budget — full dataset* (.xlsx), sheets "Economy-wide
  data", "Sector-level data", "Subsector-level data", "Measure-level data".
  Local copy: `/private/tmp/ccc/`
- *Seventh Carbon Budget and devolved carbon budgets advice — corrections log*
  (September 2025). Local copy: `/private/tmp/ccc/`
- *Northern Ireland's Fourth Carbon Budget* (March 2025), pp.39, 62–63.
  https://www.theccc.org.uk/wp-content/uploads/2025/03/Northern-Irelands-Fourth-Carbon-Budget-1.pdf

**DESNZ**

- *Electricity generation and supply in Scotland, Wales, Northern Ireland, and
  England, 2020 to 2024* (Energy Trends special article, 18 December 2025),
  pp.1–3. https://assets.publishing.service.gov.uk/media/69403a6d33c7ace9c4a42208/Electricity_generation_and_supply_in_Scotland_Wales_Northern_Ireland___England_2020_to_2024.pdf
- …and its data tables, *Regional Electricity Generation and Supply Timeseries
  2025* (.xlsx), sheet "Generation and supply", Table 1.
  https://assets.publishing.service.gov.uk/media/69403a7d5cc812f50aa42223/Regional_Electricity_Generation_and_Supply_Timeseries_2025.xlsx
- *Regional renewable electricity in 2024* (Energy Trends special article,
  30 September 2025), Table 2 p.4.
  https://assets.publishing.service.gov.uk/media/68da76bbef1c2f72bc1e4b77/Regional_renewable_electricity_in_2024.pdf
- *Regional Statistics 2003–2024 — Installed Capacity (MW)* (.xlsx), sheets
  MW2023 and MW2024. https://assets.publishing.service.gov.uk/media/68da76f3c487360cc70c9e9e/Regional_spreadsheets__2003-2024__-_installed_capacity__MW_.xlsx
- DUKES 5.11, *Power stations in the United Kingdom, May 2025* (.xlsx), sheets
  "5.11 Summary" (Tables 5.11.A and 5.11.B) and "5.11 Full list".
  https://assets.publishing.service.gov.uk/media/688cb64ee8ba9507fc1b0953/DUKES_5.11.xlsx

**EirGrid / SONI**

- *All-Island Transmission System Performance Report 2024* (April 2025), §3.1
  p.12, Table 1 p.13, Table 3 p.14, §5.2.5–5.2.8 pp.49–51.
  https://cms.eirgrid.ie/sites/default/files/publications/All-Island-Transmission-System-Performance-Report-2024.pdf
- …2023, 2022, 2021, 2020, 2018 and 2017 editions, for the availability series.
  2017: https://cms.soni.ltd.uk/sites/default/files/media/All-Island-Transmission-System-Performance-Report-2017.pdf
  2022: https://www.soni.ltd.uk/media/documents/All-Island-Transmission-System-Performance-Report-2022.pdf
- SONI *Winter Outlook 2024/25*, pp.14–15 and Table 2.
  https://cms.soni.ltd.uk/sites/default/files/media/documents/SONI-Winter-Outlook-2024-25.pdf

**Mutual Energy**

- Moyle interconnector technical description. https://www.mutual-energy.com/electricity/

Working files, scratch only: `/private/tmp/gridsim-research/q4/`
