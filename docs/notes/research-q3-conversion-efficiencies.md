# Research question 3 — citable conversion efficiencies: findings

Read-only research task. No repo file touched, no vault file touched, nothing
committed. All working files are under `/private/tmp/`.

Throughout, **transcribed** means read straight off a published table or
sentence; **constructed** means I did arithmetic on published numbers, and the
arithmetic is shown.

---

## 0. Two findings you should see before the tables

### 0.1 The CCC *does* publish the gas/hydrogen split — just not in the report we read

`lcd-fuel-budget` D2 says "the CCC declines to publish the split". That is true
of the *advice* report. It is **not** true of the methodology report, published
three months later:

> "The modelling commissioned for this report typically favours the use of gas
> CCS over hydrogen, with **gas CCS making up 76% of low-carbon dispatchable
> capacity in 2050**."
> — CCC, *Methodology report*, May 2025, p.306 (also stated p.298)

> "As a sensitivity, we have tested the impacts of deploying a higher balance of
> **hydrogen-fired turbines (72% of capacity in 2050)**."
> — same page

So the CCC's own central case is roughly **29 GW gas CCS + 9 GW hydrogen** of
the 38.28 GW, with a published sensitivity at roughly **11 GW gas CCS + 27 GW
hydrogen**. (Constructed: 0.76 × 38.28 = 29.1; 0.72 × 38.28 = 27.6.)

This does not overturn the decision to run declared variants — the two published
cases *are* the two variants, and running them is now better supported, not
worse. But the design note's justification ("the CCC declines to publish the
split") needs rewording, because a reader who finds this page will say we did not
read the source properly. **That is the cheapest possible correction and it
should be made before anything else in that change.**

### 0.2 The CCC publishes no efficiency for anything in this question

I full-text searched all three CCC sources — the CB7 advice report, the CB7 full
dataset workbook, and the May 2025 methodology report. There is **no efficiency
figure** for hydrogen turbines, for gas CCS, or for any storage technology. The
methodology report says so in terms:

> "There is uncertainty on the future costs and efficiencies for gas CCS and
> hydrogen-fired turbines." — p.306

> "...due to uncertainty on their future costs and efficiencies, the precise
> future balance between gas CCS and hydrogen remains unclear." — p.298

The word "round-trip" does not appear anywhere in the methodology report. The
storage section (pp.298–299) names the technologies and gives durations up to
100 hours, and stops there.

So every number below comes from somewhere other than the CCC, and each one is a
choice we are making on the CCC's behalf. That has to be declared in the scenario
headers.

---

## 1. Hydrogen turbines — electricity out per unit of hydrogen in

### 1.1 The table

All figures **LHV** (lower heating value — the fuel's energy content excluding
the heat you could in principle recover by condensing the water vapour in the
exhaust; the convention gas-turbine makers use).

| Plant type | Net efficiency | Basis | Source | Year | Scale |
|---|---|---|---|---|---|
| CCGT, central | 58% | LHV | Baringa for DESNZ, *Hydrogen to Power: Costs and Barriers*, Table 11, p.39 | pub. Jan 2026 | commercial (gas today) |
| CCGT, state of the art | 64% | LHV | same, Table 11, p.39 | 2026 | commercial (gas today) |
| OCGT, central | 38% | LHV | same, Table 11, p.39 | 2026 | commercial (gas today) |
| OCGT, state of the art | 43% | LHV | same, Table 11, p.39 | 2026 | commercial (gas today) |
| 100%-hydrogen turbines **in service today** (sub-100 MW industrial, simple cycle) | ~35% | LHV | same, p.30 | 2026 | commercial, but small frame |
| Large-frame state-of-the-art simple cycle, for comparison | up to 42% | LHV | same, p.30 | 2026 | commercial |
| Reciprocating engines, central / SoA | 40–45% / 43–50% | LHV | same, Table 14, p.44 | 2026 | commercial |
| PEM fuel cells | c.50%, load-dependent | LHV | same, Table 15, p.49 | 2026 | early commercial |
| Hydrogen-fired CCGT, first-of-a-kind | 57.8% | LHV | Uniper for BEIS, *CCUS Technical Advisory — Report on Assumptions*, §3, p.4 | 2018 | modelled |
| Hydrogen-fired CCGT, nth-of-a-kind | 59.8% (= equal to unabated gas CCGT) | LHV | same, §5, p.6 | 2018 | modelled |
| Hydrogen to power (generic) | 55% | **basis not stated** | Royal Society, *Large-scale electricity storage*, Fig. 4.2 caption and SI §8 | 2023 | assumption |

**The load-bearing sentence for our purposes**, transcribed:

> "All OEMs report that there is a viable technical pathway to developing 100%
> hydrogen-capable archetypes **with performance metrics equivalent to that of
> existing natural gas fired systems in the early 2030s** across the full range of
> existing turbine capacities currently available commercially, pending successful
> testing and product validation."
> — Baringa/DESNZ, p.30

and

> "Key performance metrics including efficiency and ramp rates are consistent
> between natural gas and hydrogen engine archetypes." — same, p.11

That is why the gas-fired numbers in Table 11 are usable as hydrogen numbers for
the 2040s, and it is also the assumption that would have to fail for the low end
of our range to be right.

### 1.2 Heating-value basis — the answer, explicitly

Baringa labels every efficiency "(LHV)" in the table header. The word HHV does
not appear anywhere in that report. Uniper's 59.8% is identifiable as LHV because
DESNZ's own *Electricity Generation Costs 2020* (p.13) gives the same reference
plant as "59.8% ... on a lower heat value (LHV) basis, and ... 54% on a higher
heat value (HHV) basis".

The conversion, constructed: hydrogen's higher heating value is 141.8 MJ/kg and
its lower heating value 120.0 MJ/kg, a ratio of **1.18**. So the same plant
quoted on an HHV basis reads about **15% lower** than on LHV: 58% LHV = 49% HHV.
Mixing the two would move our store-depth answer by roughly a day of full output.

**A caution that belongs in the change:** the CCC's 5–9 TWh hydrogen store is
itself quoted with **no heating-value basis stated**. I checked the advice report
(Chapter 12 key-values table, PDF p.229), the methodology report (p.346) and the
dataset workbook. So the 18% ambiguity sits on the input as well as the
efficiency, and the honest treatment is to say so in the header rather than
silently assume LHV.

### 1.3 Does NESO or DESNZ publish one?

- **DESNZ: yes**, via the Baringa report above — that is the current official UK
  evidence base for hydrogen-to-power performance, published 14 January 2026.
- **DESNZ *Electricity Generation Costs* series: no.** Neither the 2023 edition
  nor the 2020 edition carries a hydrogen-fired generation technology.
- **NESO Future Energy Scenarios: not found.** FES 2025 has a Hydrogen Evolution
  pathway with hydrogen-fired dispatchable plant, but I could not locate a
  published conversion efficiency in the FES documentation. I am reporting this
  as "not found", not as "does not exist" — FES's modelling assumptions are
  spread across several workbooks and I did not exhaust them.

### 1.4 Recommended declared range

**0.38 to 0.60, LHV**, run as a declared range, with **0.55 LHV** as the single
value if one is unavoidable.

Reasoning:

- The CCC's low-carbon dispatchable fleet runs 47.65 TWh from 38.28 GW, which is
  **1,245 hours a year, a 14% load factor** (constructed: 47,650 GWh ÷ 38.28 GW).
  At that load factor the plant could plausibly be either open-cycle (cheap to
  build, thirsty) or combined-cycle (dear to build, efficient). The CCC does not
  say which, and the two differ by 20 percentage points.
- The low end, 0.38, is today's central open-cycle figure. The high end, 0.60, is
  a combined cycle a little below today's state of the art, which is what OEMs
  say is achievable on hydrogen by the early 2030s.
- 0.55 as a single value is defensible because it is what the Royal Society used
  for exactly this calculation, and it sits between the two plant types.

**Direction of the assumption:** the *higher* the efficiency, the *more*
electricity comes out of the 5–9 TWh store, so the high end of this range is
adequacy-**favourable** and any shortfall found at 0.60 is a floor.

Constructed, for the change: at 38.28 GW,

| Store | @0.38 | @0.55 | @0.60 |
|---|---|---|---|
| 5 TWh fuel | 1.9 TWh-e = 2.1 days | 2.8 TWh-e = 3.0 days | 3.0 TWh-e = 3.3 days |
| 9 TWh fuel | 3.4 TWh-e = 3.7 days | 5.0 TWh-e = 5.4 days | 5.4 TWh-e = 5.9 days |

against the CCC's own longest residual-demand period of **around 18 days**
(CB7 advice report, PDF p.208, note 1 to the flexibility figure).

**One correction to the design note's arithmetic**, which currently assumes all
38.28 GW draws on the hydrogen store: in the CCC's central case only 24% of that
capacity is hydrogen-fired. If the store only has to feed ~9 GW, it lasts about
four times longer. The store-depth constraint is therefore much harsher in the
hydrogen-heavy variant (72% hydrogen) than in the CCC's central case, and the two
should not be conflated.

---

## 2. Gas with carbon capture — electricity out per unit of natural gas in

### 2.1 The table

| Plant | Net efficiency | Basis | Availability / load factor | Source | Year | Scale |
|---|---|---|---|---|---|---|
| CCGT + post-combustion capture, FOAK | **47%** | HHV | load factor 87% net of availability | DESNZ *Electricity Generation Costs 2020*, Table 2.5, p.12 | 2020 | first-of-a-kind |
| CCGT + post-combustion capture, NOAK | **47%** | HHV | load factor 92% net of availability | same, Table 2.5, p.12 | 2020 | nth-of-a-kind |
| CCGT + post-combustion capture | **52.6%** | LHV | breakdown availability 72% in year 1 rising to 95% by year 6 (FOAK); novel CCS components 95% from year 1 (NOAK) | Uniper for BEIS, summary table §4, p.5; availability §6, p.7 | 2018 | modelled |
| Unabated CCGT, same study | 59.8% | LHV | — | Uniper, §4, p.5 | 2018 | reference |
| Oxyfuel (Allam cycle) + capture | 55.2% | LHV | — | Uniper, §4, p.5 | 2018 | demonstration |
| Blue hydrogen chain: SMR + hydrogen CCGT, FOAK | 38.9% | LHV | — | Uniper, §4, p.5 | 2018 | modelled |
| Blue hydrogen chain, NOAK | ~41.9% | LHV | — | constructed: 70% reformer × 59.8% CCGT, Uniper §5, p.6 | 2018 | modelled |
| "the CCC assumes 56% efficiency" for gas CCS | 56% | not stated | — | Royal Society SI, §? (CCS/leakage section) | 2023 | **uncited** |

**The two headline figures are the same number.** Constructed: natural gas has an
HHV/LHV ratio of about 1.108, so 47% HHV = 52.1% LHV, against Uniper's 52.6%.
DESNZ's published table and the consultancy report behind it agree.

**The efficiency penalty**, constructed: 59.8 − 52.6 = **7.2 percentage points
LHV**, i.e. carbon capture eats about 12% of the plant's output.

### 2.2 Three things the change must know

**(i) The 47% is stale, and stale in the pessimistic direction.** DESNZ *EGC
2023* says explicitly, p.18: "We have not updated cost estimates for power
generation with carbon capture, usage, and storage." Meanwhile the *unabated*
CCGT reference was raised in EGC 2020 (p.13) from 59.8% to **62.4% LHV**. If the
same 7.2-point capture penalty is applied to the modern reference plant, the
constructed result is **55.2% LHV / 49.8% HHV**. That is the defensible upper end
for a 2050 plant.

**(ii) The Royal Society says the CCC assumes 56%, and gives no citation for
it.** Transcribed, from the Royal Society supplementary information:

> "Power generation: BEIS assumes 47% generation efficiency and 90% capture. More
> optimistically, the CCC assumes i) 56% efficiency, which is very high given that
> CCS uses energy, and ii) that 95% can be captured..."

The 95% capture rate is corroborated — CB7's methodology report, p.297, says
capture rates improve "from 90% in 2030 to 95% in 2050". The 56% efficiency is
**not** corroborated: I could not find it anywhere in CB7 or its methodology
report, and the Royal Society footnotes the BEIS figure but not the CCC one. It
probably refers to the Sixth Carbon Budget. **Do not quote it as a CCC figure.**
If it matters, it needs chasing to a CB6 document; I have not done that.

**(iii) Availability — the honest answer is that nobody publishes what we need.**
DESNZ publishes *load factor net of availability* (87% FOAK, 92% NOAK), which is
a modelling output, not an availability assumption; and it is a load factor for a
baseload merchant plant, not for a fleet asked to run 14% of the year. Uniper
publishes a *breakdown availability* profile — 72% in year one climbing to 95%
from year six — which is the closest thing to a forced-outage rate in the UK
official evidence, and it is about a first plant, not a mature fleet.

Our model currently runs this plant flat out whenever called. Against Uniper's
mature-plant figure that is generous by about **5 percentage points** (95% vs
100%); against a first-of-a-kind plant it is generous by 28. There is no
published forced-outage rate for a 2050 gas CCS fleet, and I recommend declaring
95% as a mature-plant availability with Uniper as its citation rather than
inventing a fleet number.

### 2.3 Recommended declared range

**0.47 to 0.55, LHV** (equivalently 0.42–0.50 HHV), with **0.52 LHV** as the
single value.

- 0.52 LHV is the published UK official figure, twice over (DESNZ and its
  consultancy), and is what the Dynamic Dispatch Model actually uses.
- 0.55 is the constructed upper end from applying the published capture penalty
  to the modern reference plant — the "the technology improved by 2050" case.
- 0.47 LHV is a deliberate low end reflecting that 95% capture (which the CCC
  assumes) costs more energy than 90% capture (which the 47% HHV figure assumes).
  I could not find a published quantification of that extra penalty, so **0.47 is
  a judgement, not a transcription, and should be labelled as such.**

**Fuel constraint:** the design note's open question — does gas CCS have a
meaningful fuel constraint on the timescales we model? — nothing I found suggests
it does within a year. The CCC's own framing is that gas CCS fuel is a *supply
chain* question, not a *store depth* question, which is exactly why the gas-heavy
variant has to withdraw the autarky declaration rather than model a tank.

---

## 3. Medium-duration storage round-trip efficiencies

The CCC's category is "medium-duration electricity storage (excluding hydrogen
storage)", 6.92 GW / 433 GWh in 2050 (CB7 advice report, Table 7.5.1, p.207), and
the CCC's own list of what is in it, transcribed from p.202:

> "including pumped hydro and other technologies at different stages of
> commercialisation (for example, compressed and liquid air storage, flow
> batteries, and thermal storage)."

### 3.1 The table

| Technology | Round-trip efficiency | Source | Year | Scale |
|---|---|---|---|---|
| Pumped hydro | **80%** | PNNL/DOE, *Grid Energy Storage Technology Cost and Performance Assessment 2022*, §4.6 | 2022 | **commercial** (mature, TRL 9) |
| Pumped hydro | 78–85% | DESNZ, *LDES: designing a policy framework* consultation, Table 1, p.23 | 2024 | commercial — **developer-reported** |
| Compressed air (diabatic, as actually built) | **52%** | PNNL 2022, §4.5 | 2022 | **commercial** (Huntorf, McIntosh) |
| Compressed air | 55–60% | DESNZ LDES consultation, Table 1, p.23 | 2024 | **developer-reported** |
| Advanced/adiabatic compressed air (ACAES) | **68% assumed** | Royal Society SI, §5 (Modelling ACAES) | 2023 | **modelled, not demonstrated at this efficiency** |
| Advanced compressed air, MIT's assumption for comparison | 58.8% | Royal Society SI, §8.4 | 2023 | modelled |
| Liquid air (LAES) | **50–55%** (2021), 52–57% (2030) | PNNL 2022, Table 4.51 | 2022 | first commercial plant under construction |
| Liquid air, no cold recovery | up to 35% | Royal Society SI, §5 | 2023 | physics bound |
| Liquid air, with cold recovery | up to 55% | Royal Society SI, §5 | 2023 | — |
| Liquid air, with 150–200 °C waste heat | 70–80% | Royal Society SI, §5 | 2023 | requires a co-located heat source |
| Liquid air | 55% | DESNZ LDES consultation, Table 1, p.23 | 2024 | **developer-reported** |
| Flow batteries (vanadium redox) | **65% AC-to-AC** (71% DC-to-DC) | PNNL 2022, Table 4.9 | 2022 | **commercial** |
| Flow batteries | 76–96% | DESNZ LDES consultation, Table 1, p.23 | 2024 | **developer-reported; top of range not credible** |
| Thermal storage (conventional, electricity in / electricity out) | **41–51%** (2021), 43–53% (2030) | PNNL 2022, Table 4.50 | 2022 | **demonstration** |
| Pumped heat (PHES) | 35–60% | PNNL 2022, Table 4.52 | 2022 | **demonstration** (TRL 3–4) |
| Composite of all thermal routes | 35–60% | PNNL 2022, Table 4.52 | 2022 | mixed |

### 3.2 Demonstration versus commercial — the finding the brief asked for

- **Pumped hydro is the only member of this category that is commercially mature.**
  DESNZ's LDES consultation uses it as its worked example of a Technology
  Readiness Level 9 technology — "a Marketable Product that is in its final form
  and has been proven through successful operations" (p.24).
- **Compressed air has commercial data, but only for the old, inefficient
  design.** The 52% figure describes plants that burn gas on discharge (Huntorf,
  1978; McIntosh, 1991). The efficient version — ACAES, which stores the heat of
  compression instead of throwing it away — is the one everybody models at 68%
  and nobody has operated at that efficiency in Europe. The Royal Society is
  explicit that "performance of demonstration systems to date falls below
  theoretical values".
- **Liquid air has no commercial round-trip data at all.** Highview's Carrington
  plant (50 MW / 300 MWh) is the first commercial-scale unit and is under
  construction, not operating. Every LAES efficiency in the table is a projection
  or a demonstration figure.
- **Flow batteries are commercial**, but note the 30-point gap between the
  independent assessment (65% AC-to-AC) and what developers told DESNZ (up to
  96%). PNNL's is the AC-to-AC figure that includes the inverter and transformer;
  the developer figures typically do not. Ours must be AC-to-AC, because that is
  what the model means by round-trip.
- **Thermal storage is demonstration only** — and there is a trap. PNNL footnotes
  its thermal figures: the efficiency "includes energy related to fuel consumed
  and electricity for resistance heating". Some published thermal RTEs are not
  electricity-in / electricity-out at all. Do not fold one of those into an
  electrical round-trip without checking.

### 3.3 What this says about the 0.76 we currently use

0.76 is below PNNL's pumped-hydro figure of 0.80 and above *every other
technology in the CCC's list*: above flow batteries (0.65), above liquid air
(0.50–0.55), above real compressed air (0.52), above modelled ACAES (0.68), well
above thermal (0.41–0.51).

The audit's characterisation was right, and if anything understated: the store is
mostly not pumped hydro (433 GWh against a GB pumped-hydro fleet of roughly
24 GWh), so 0.76 is an outlier for whatever this fleet actually is.

### 3.4 Recommended declared range

**0.45 to 0.80**, run as a declared range, with **0.55** as the single value if
one is needed.

- **0.80** is the upper bound: an all-pumped-hydro fleet, which we know it is
  not, but which bounds the optimistic case with a citable number.
- **0.45** is the lower bound: a fleet weighted to thermal storage, sitting
  inside PNNL's published 0.41–0.51 thermal band rather than at its floor.
- **0.55** as the single value is constructed: the mean of PNNL's central figures
  for the four non-pumped-hydro technologies the CCC names — compressed air 0.52,
  liquid air 0.525, flow batteries 0.65, thermal 0.46 — which is 0.54, rounded to
  0.55. **This is a construction, not a transcription, and must be labelled as
  one.** It is defensible precisely because it assumes nothing about the mix
  beyond the CCC's own list.

**Direction:** higher round-trip efficiency is adequacy-**favourable**, because
less surplus is needed to refill the store. But note what the efficiency does and
does not touch — it governs the **cost of filling** the store, not its **depth**.
A full 433 GWh store discharges 433 GWh whatever its efficiency. So this range
will matter most in a scenario where the store is repeatedly refilled from a
tight surplus, and least in a single deep drought. That reinforces the design
note's materiality caveat: judge it after `lcd-fuel-budget` lands, not before.

---

## 4. What I could not source

Stated plainly, because a declared range beats a confident wrong number.

1. **Any CCC efficiency figure, for anything in this question.** Searched all
   three CB7 documents in full text. The CCC states the uncertainty and declines
   to resolve it.
2. **The heating-value basis of the CCC's 5–9 TWh hydrogen store.** Not stated
   anywhere I could find. An 18% ambiguity sitting on the input to our headline
   calculation.
3. **A NESO FES hydrogen-to-power efficiency.** Not found; not proven absent.
4. **The Royal Society's claim that the CCC assumes 56% for gas CCS.** Made
   without a citation, and not corroborated in CB7. Probably CB6. Not chased.
5. **A forced-outage or availability assumption for a mature gas CCS fleet.**
   DESNZ publishes a load factor, not an availability. Uniper's 95%
   mature-plant breakdown availability is the closest published thing and it is
   about a single first-of-a-kind unit.
6. **Any commercial round-trip efficiency for liquid air or for advanced
   compressed air.** No plant of either type is operating at commercial scale in
   the UK. Everything published is a projection or a demonstration figure. This
   is the answer to the change's open question: **only demonstration data exists,
   and the low end of the range depends on it.**
7. **Any further CCC detail on the medium-duration technology mix.** The
   methodology report's storage section (pp.298–299) names the technologies and
   gives durations, and publishes no proportions. The change's open question is
   answered: the range does not narrow.
8. **The energy penalty of moving from 90% to 95% carbon capture.** Not found in
   a UK source. This is why my 0.47 LHV low end for gas CCS is a judgement.

---

## 5. Sources

1. **Baringa Partners for DESNZ**, *Hydrogen to Power: Costs and Barriers*,
   report dated 9 December 2025, published by DESNZ 14 January 2026.
   Landing page: https://www.gov.uk/government/publications/hydrogen-to-power-cost-and-technical-assumptions
   PDF: https://assets.publishing.service.gov.uk/media/69663541e8b93f59c3aecd76/hydrogen-to-power-cost-barriers.pdf
   Used: Table 11 p.39; Table 14 p.44; Table 15 p.49; narrative p.11, p.30.
   *Note:* the PDF carries a "Client Confidential" footer on every page. That is
   Baringa's standard template boilerplate — the document is published by DESNZ
   on gov.uk and is freely citable. A copy is already in the repo's
   `costs-evidence` data pack.

2. **Uniper Technologies for BEIS**, *BEIS: CCUS Technical Advisory — Report on
   Assumptions*, UTG/18/ESD/329/R Rev.1, September 2018 (published with the CCUS
   Action Plan, November 2018).
   Landing page: https://www.gov.uk/government/publications/power-carbon-capture-usage-and-storage-ccus-technologies-technical-and-cost-assumptions
   PDF: https://assets.publishing.service.gov.uk/media/65ddc4e8b8da630011c86284/ccus-technical-advisory-assumptions-report.pdf
   Used: summary table §4 p.5; hydrogen CCGT §3 p.4 and §5 p.6; availability §6 p.7.

3. **DESNZ**, *Electricity Generation Costs 2020*, August 2020.
   https://assets.publishing.service.gov.uk/media/5f450b9be90e07529c25a9c5/electricity-generation-cost-report-2020.pdf
   Used: Table 2.5 p.12 (gas CCS); p.13 (CCGT efficiency, LHV/HHV both given).

4. **DESNZ**, *Electricity Generation Costs 2023*, November 2023.
   https://assets.publishing.service.gov.uk/media/6556027d046ed400148b99fe/electricity-generation-costs-2023.pdf
   Annex A: https://assets.publishing.service.gov.uk/media/6555cb6d046ed4000d8b99bb/annex-a-additional-estimates-and-key-assumptions.xlsx
   Used: p.18 ("we have not updated ... power CCUS"); Annex A "Technical and cost
   assumptions" sheet, row "Average fuel efficiency".

5. **DESNZ**, *Long duration electricity storage: designing a policy framework to
   enable investment*, consultation, January 2024.
   https://assets.publishing.service.gov.uk/media/659bde4dd7737c000ef3351a/long-duration-electricity-storage-policy-framework-consultation.pdf
   Used: Table 1 p.23 (duration and cycle efficiency by technology, obtained from
   developers); §4.5.1 p.24 (TRL 9 definition, pumped hydro as the example).

6. **PNNL / US DOE**, *2022 Grid Energy Storage Technology Cost and Performance
   Assessment*, PNNL-33283, August 2022.
   https://www.energy.gov/sites/default/files/2022-09/2022%20Grid%20Energy%20Storage%20Technology%20Cost%20and%20Performance%20Assessment.pdf
   Used: §4.5 (CAES 52%); §4.6 (PSH 80%); Table 4.9 (flow batteries); Table 4.50
   and footnote 52 (thermal); Table 4.51 (liquid air); Table 4.52 (composite).

7. **The Royal Society**, *Large-scale electricity storage*, DES8330, September 2023.
   Report: https://royalsociety.org/-/media/policy/projects/large-scale-electricity-storage/large-scale-electricity-storage-report.pdf
   Supplementary information: https://royalsociety.org/-/media/policy/projects/large-scale-electricity-storage/large-scale-electrricity-storage-report---supplementary-information.pdf
   Used: report p.14 (round-trip 41%) and Fig. 4.2 caption (74% electrolyser,
   55% generation); SI §5 (LAES and ACAES); SI §8 (efficiency sensitivity table
   SI 8.1); SI CCS section (the BEIS/CCC comparison).

8. **Climate Change Committee**, *The Seventh Carbon Budget*, February 2025.
   https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget.pdf
   Used: Table 7.5.1 PDF p.207 (capacities); PDF p.202 (medium-duration
   composition); PDF p.208 note 1 (18-day longest residual-demand period);
   Chapter 12 key-values table PDF p.229 (5–9 TWh hydrogen storage).

9. **Climate Change Committee**, *Methodology report — UK, Northern Ireland,
   Wales, and Scotland carbon budget advice*, May 2025.
   https://www.theccc.org.uk/wp-content/uploads/2025/05/Methodology-report-CCC-carbon-budgets-advice-2025.pdf
   Used: p.297 (capture rates 90%→95%); p.298 and p.306 (the 76% / 72%
   gas-hydrogen split and the efficiency uncertainty); pp.298–299 (grid storage);
   p.346 (hydrogen storage 5–9 TWh).

10. **CB7 full dataset workbook**, in the repo's `cb7` data pack
    (`cb7-full-dataset.xlsx`). Searched in full; contains no generation or storage
    efficiency assumptions.
