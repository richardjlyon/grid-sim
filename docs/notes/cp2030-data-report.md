# CP2030 endpoint fleet + 2030 demand — data report (data engineer, 2026-07-10)

**Status:** DRAFT pending review (per the work order's standing reviewer
gate). Serves Tasks 1, 2 and 3 of the CP2030 constraint study
(`docs/notes/cp2030-constraint-40y-work-order.md`, "What is new" item 1,
and item 2's planned-wire leg):
Task 1 pins the NESO/DESNZ Clean Power 2030 endpoint fleet and 2030 GB
demand (§§1–8); Task 2 allocates that fleet across the 3-zone GB family
under one citable convention per technology (§9); Task 3 pins the
planned-wire B4/B6 2030 boundary capabilities from the ETYS pack (§10).
New pack: `data/packs/cp2030/` (raw gitignored; manifest committed:
`data/packs/cp2030.sha256`). Derived tables: `data/packs/cp2030/cp2030_fleet.csv`
and `data/packs/cp2030/cp2030_fleet_zonal.csv` (**neither committed** —
see §1 on the gitignore finding). Task 3 uses the pre-existing
`data/packs/etys/` pack (manifest `data/packs/etys.sha256`; provenance in
`docs/notes/b6-etys-artefact.md`), adding one derived CSV to it (§10) —
same gitignore convention. Nothing here edits docs/02, docs/04, engine
crates, scenarios, or any other pack.

No private communications appear anywhere below. Every figure is drawn
from a public NESO or DESNZ document with a URL and retrieval date;
clean-licence (DESNZ/ETYS) figures are transcribed verbatim, and
licence-UNCLEAR NESO workbook/report figures are cited (document, sheet,
Category/Type/SubType, pathway, year, retrieval date) with a pointer to
the pinned, gitignored derived CSV rather than reproduced in bulk here —
see §3 for the licence finding and §4/§9 for the convention this applies
under.

---

## 1. Step 1 — does `fes2025` already cover this?

Checked `data/packs/fes2025/raw/fes2025_es1_v006.csv` (the FES 2025
capacity table). Its `Pathway` column has exactly five values:
`Falling Behind`, `Holistic Transition`, `Electric Engagement`,
`Hydrogen Evolution`, `Ten Year Forecast`. **No Clean Power 2030 pathway.**
FES 2025 postdates Clean Power 2030 (Nov/Dec 2024) by nine months and is a
different (longer-range, 2050-horizon) exercise with its own pathway set —
confirmed FES2025 cannot serve this task; a new fetch was required.

**Also worth recording (gitignore finding, controller's instruction to
check):** the repo-root `.gitignore` (lines 9–15) ignores everything under
`data/**` except `data/packs/` itself and `data/packs/*.sha256`. This means,
contrary to the task brief's literal wording ("`cp2030_fleet.csv` (committed
derived table)"), the derived CSV is **not actually committed** in this repo —
same as every other pack (`fes2025/raw/*`, `etys/raw/*`, `cb7/raw/*` are
all gitignored; `git ls-files data/packs` shows only the nineteen
`*.sha256` manifests). I have followed the **real, repo-wide convention**
(fetch-and-build law, `docs/05-validation.md` §"Decision (per
conversation)") rather than the brief's literal phrase: `cp2030_fleet.csv`
exists on disk at `data/packs/cp2030/cp2030_fleet.csv`, is checksummed in
the manifest, but is gitignored like every other pack's derived output.
Only the manifest and this report are committed. Task 2's zonal CSV
follows the same rule (§9).

## 2. Sources and retrieval record (2026-07-10)

Two distinct publications feed this task, from two different publishers:

| # | Document | Publisher/host | URL | Retrieved |
|---|---|---|---|---|
| A | Clean Power 2030 — Advice on achieving clean power for Great Britain by 2030 (main report) | NESO | `https://www.neso.energy/document/346651/download` | 2026-07-10 |
| B | Clean Power 2030 Annex 1: Electricity demand and supply analysis | NESO | `https://www.neso.energy/document/346791/download` | 2026-07-10 |
| C | Clean Power 2030 Annex 4: Costs and benefits analysis | NESO | `https://www.neso.energy/document/346806/download` | 2026-07-10 |
| D | Clean Power 2030 data workbook (charts-and-data behind the report) | NESO | `https://www.neso.energy/document/346781/download` | 2026-07-10 |
| E | Clean Power 2030 Assumptions workbook | NESO | `https://www.neso.energy/document/348206/download` | 2026-07-10 |
| F | Clean Power 2030 Action Plan: A new era of clean electricity — main report | DESNZ (gov.uk) | `https://www.gov.uk/government/publications/clean-power-2030-action-plan/clean-power-2030-action-plan-a-new-era-of-clean-electricity-main-report` | 2026-07-10 |

Files A–E saved under `data/packs/cp2030/raw/` as
`cp2030-main-report.pdf`, `cp2030-annex1-demand-supply.pdf`,
`cp2030-annex4-costs-benefits.pdf`, `cp2030-data-workbook.xlsx`,
`cp2030-assumptions.xlsx` respectively (note: document E serves the PDF
content-type header oddly but is actually an `.xlsx` — confirmed via
`file`, renamed with the correct extension). Document F was retrieved as
rendered HTML (`gov-uk-main-report-page.html`) because gov.uk publishes
this specific document as an HTML page, not a downloadable PDF — no
`.pdf` asset link exists on the page (checked). Two additional pages were
fetched purely as licence evidence (§3): `neso-publications-page.html`,
`neso-terms.html`. SHA256 of every raw file plus the derived CSVs is in
`data/packs/cp2030.sha256`; verified green (`shasum -c` from
`data/packs/`, all ten lines OK — Task 2 added the zonal CSV, §9).

**Why two publishers matter here:** NESO's November 2024 report gave
government two alternative "pathways" (**Further Flex and Renewables**
and **New Dispatch**) rather than a single number. DESNZ's December 2024
Action Plan (the actual "Plan" the work order names) responded by setting
its own **"Clean Power Capacity Range"** per technology — explicitly
*not* choosing between the two NESO pathways ("there is no singular path
… Government sets ranges for deployment of each technology by 2030 and
will maintain some optionality"). Where DESNZ publishes a range, this
pack uses it (§4); where DESNZ only publishes an aggregate that doesn't
map onto grid-core's per-technology ids, this pack falls back to NESO's
finer-grained data workbook and must then pick one of the two named NESO
pathways (§4, biomass/battery-energy rows) — recorded per the
controller's instruction. Task 2's wind zonal split (§9) also draws on
document D, a different sheet of the same workbook.

## 3. Licence findings (D1-discipline check against the two artefact families)

**DESNZ Action Plan main report (source F): CLEAN — Open Government
Licence v3.0.** The page's own footer states verbatim:

> © Crown copyright 2025
>
> This publication is licensed under the terms of the Open Government
> Licence v3.0 except where otherwise stated. To view this licence, visit
> nationalarchives.gov.uk/doc/open-government-licence/version/3 …

No overriding third-party-copyright statement was found on the specific
Table 1 content used here. Redistribution of derived numbers (the DESNZ
capacity ranges, §4) with Crown-copyright attribution is permitted.

**NESO's own documents (sources A–E, hosted at `neso.energy/document/*`):
UNCLEAR / LIKELY RESTRICTIVE — NOT the Data Portal Open Data Licence.**
This is the finding that matters for this task, and it differs from the
`fes2025`/`cb7` precedent, so it is flagged prominently rather than
assumed clean by analogy:

- NESO's public description of its Open Data Licence states it applies
  **only to Data Portal datasets** ("NESO's licence terms apply to NESO
  datasets specified within the NESO data portal service … this licence
  only applies to the datasets explicitly associated with this
  licence" — neso.energy/data-portal/neso-open-licence, cross-checked via
  search 2026-07-10). The Clean Power 2030 report, its annexes, and its
  data/assumptions workbooks are **published documents, not Data Portal
  datasets** — they live under `neso.energy/document/*` /
  `neso.energy/publications/*`, not `neso.energy/data-portal/*`.
- NESO's site-wide Terms and Conditions (`neso.energy/terms-and-conditions`,
  fetched into `data/packs/cp2030/raw/neso-terms.html`) state verbatim,
  under "Ownership, use and Intellectual Property Rights":

  > NESO owns the intellectual property rights in the content published
  > on the Website … Unless specifically prohibited by a notice published
  > on any page, you may make a print copy of such parts of the Website
  > or information accessible through the Services as you may reasonably
  > require for your own personal use provided that any copy has attached
  > to it any relevant proprietary notices and/or disclaimers.

  This is a personal-use print-copy allowance, not a redistribution
  grant.
- The report's own "Legal notice" page (p.84 of source A) contains **only
  a liability disclaimer** ("readers … should not place any reliance in
  law on the contents of this report … NESO does not accept any
  responsibility …") — **no copyright/licence grant statement at all**,
  unlike the CCC report's own permissive reproduction notice found in the
  Stage 7 pathways package (`docs/notes/stage7-pathways-data-report.md`
  §2).
- `neso.energy/publications/clean-power-2030` (the landing page linking
  to A–E) was checked for an overriding site-specific open-licence
  statement, similar to the CCC copyright-terms-page override that
  resolved D1's CCC addendum. **None found** — no copyright/licence
  string appears on that page.

**Verdict: licence status of sources A–E is UNCLEAR, leaning restrictive
by default (NESO IP ownership asserted, no redistribution grant found).**
Per Step 3's instruction and the "report, don't silently substitute"
hard rule, this is **not** treated as clean by analogy to the Data
Portal licence used for `fes2025`. Consequences applied in §4/§5:

1. Every fleet number sourced *only* from A–E is tagged
   `licence_status=UNCLEAR-NESO-ToC` in `cp2030_fleet.csv` and is treated
   as **quote-with-attribution, not confirmed freely redistributable** —
   usable for internal scenario-building (a legitimate research use of a
   publicly accessible document) but flagged for anyone assembling a
   public-facing output (book, site) to get written clarification from
   NESO or drop the number.
2. Wherever DESNZ's Crown-copyright Table 1 independently republishes the
   same quantity (offshore/onshore/solar/nuclear/gas/LDES-aggregate/
   battery-power), that clean-licence republication is used as the
   primary citable figure instead, and the NESO-only figure is kept only
   as an unclear-licence cross-check (§4).
3. Per the brief's fallback rule, raw files A–E were fetched for
   extraction purposes but are (like every pack) gitignored, never
   committed; only the sha256 manifest is committed. No NESO-workbook
   number that fails the licence test is embedded anywhere *except* this
   report and the gitignored CSV — nothing has been silently dropped, and
   nothing has been silently assumed clean.
4. This is a new, task-specific finding, not a resolution of the D1 row
   itself (D1 is scoped to weather-data licensing). It is written up
   here per the brief's "report findings against decision D1" framing so
   the reviewer/supervisor can decide whether it needs its own decision
   row or an amendment to D1's scope. **Task 2 update:** the wind zonal
   split (§9) draws on a different sheet (ES5) of the same NESO document
   D already logged here — the same UNCLEAR-NESO-ToC finding applies to
   it; no new licence question is raised.

## 4. Extracted table (Step 4) — the DESNZ "Clean Power Capacity Range" (Table 1) + NESO Table 2 cross-checks

**DESNZ Action Plan, main report, Table 1** ("Installed capacity in 2030
in the NESO 'Further Flex and Renewables' and 'New Dispatch' scenarios,
and the DESNZ 'Clean Power Capacity Range', compared to current installed
capacity (GW)") — transcribed in full from the page HTML:

| Technology | Current (2023/24) | NESO FF&R | NESO New Dispatch | DESNZ Clean Power Capacity Range |
|---|---|---|---|---|
| Offshore wind | 14.8 | 51 | 43 | 43 – 50 |
| Onshore wind | 14.2 | 27 | 27 | 27 – 29 |
| Solar | 16.6 | 47 | 47 | 45 – 47 |
| Nuclear | 5.9 | 4 | 4 | 3 – 4 |
| Low Carbon Dispatchable Power (biomass/BECCS + gas CCUS + H2P) | 4.3 | 4 | 7 | 2 – 7 |
| Unabated gas | 35.6 | 35 | 35 | 35 |
| LDES (PHES + LAES + CAES + iron-air) | 2.9 | 8 | 5 | 4 – 6 |
| Batteries | 4.5 | 27 | 23 | 23 – 27 |
| Interconnectors | 9.8 | 12 | 12 | 12 – 14 |
| Consumer-led flexibility | 2.5 | 12 | 10 | 10 – 12 |

**NESO main report, Table 2** ("Capacity by technology in the clean power
pathways (GW)", Chapter 3, p.47; source A, §2, retrieved 2026-07-10) — a
*different* NESO-only table, more finely split on dispatchable/biomass
than DESNZ's Table 1, giving both pathways (Further Flex and Renewables,
New Dispatch) with no DESNZ range column, for: Offshore Wind, Onshore
Wind, Solar, Nuclear, Biomass/BECCS, Gas CCS/Hydrogen, Unabated gas, LDES,
Batteries, Interconnectors, Demand-side flexibility (excl. storage
heaters), and Annual demand (TWh). **Licence: UNCLEAR-NESO-ToC (§3).**
Values pinned in `data/packs/cp2030/cp2030_fleet.csv` (gitignored; sha256
in `data/packs/cp2030.sha256`); reproduce by re-extracting Table 2 from
source A at the citation above (no automated build script exists for
Task 1's fleet extraction — contrast §9's scripted, `build_zonal.py`
zonal-allocation step). Not transcribed here. The one figure from this
table that is a load-bearing convention value — 287 TWh 2030 annual
demand, identical under both pathways — is stated with its own citation
in §6.

**NESO data workbook, sheet `ES1`** ("Electricity supply", the granular
model output behind both tables above; source D, §2, retrieved
2026-07-10) — `Capacity (MW)` and `Storage Capacity (GWh)` rows, filtered
to `2030`, both pathways (Further Flex and Renewables, New Dispatch), GB
total (Transmission + Distributed connection, summed), Category/Type rows
covering: Renewable/Offshore Wind, Renewable/Onshore Wind, Renewable/
Solar PV, Low Carbon/Nuclear (Large + SMR), Renewable/Biomass (+ CHP,
excl. CCS), Low Carbon/CCS Biomass (folded into a single Biomass figure),
Renewable/Hydro, Thermal/Gas (+ Gas CHP), Storage/Battery (power and
energy), Storage/LDES (power and energy), Interconnectors, Demand Total
excl. electrolysis, and Electrolysis demand. **Licence: UNCLEAR-NESO-ToC
(§3).** Values pinned in `data/packs/cp2030/cp2030_fleet.csv` (gitignored;
sha256 in `data/packs/cp2030.sha256`); reproduce by re-extracting sheet
ES1 from source D at the citation above. Not transcribed here. Three of
this sheet's FF&R figures are load-bearing convention values stated in
full elsewhere in this report with their own citation, not retranscribed
here: biomass (folded) 3.994 GW, hydro 1.897 GW, battery energy
48.86 GWh — all three appear in §9.2's zonal table and §9.4's check-script
transcript.

Cross-check (values not reproduced here — see the pinned CSV above for
the row-by-row figures): the ES1 workbook's per-technology capacities
reproduce NESO Table 2's 1-decimal-place numbers to within rounding on
every comparable row, and the folded biomass figure (incl. CCS Biomass)
reproduces Table 2's Biomass/BECCS row exactly at 1dp. This is a
meaningful independent check because Table 2 and the ES1 workbook are
different artefacts (report table vs. underlying model dump) — the
agreement supports both being internally consistent, though it does not
change the licence position of either (both are NESO documents, §3).

## 5. Ranges, midpoint rule, and pathway choice

**Midpoint rule (Step 4):** where DESNZ publishes a range, `capacity_gw`
in the CSV is the arithmetic midpoint, and both bounds are carried in
`range_low_gw`/`range_high_gw`. Applied to: offshore_wind (46.5 = mid of
43–50), onshore_wind (28.0), solar (46.0), nuclear (3.5),
battery_power_gw (25.0), and the informational `ldes_aggregate_gw` row
(5.0). `ccgt` (unabated gas) is a single published value (35), no range.

**Pathway choice (Step 4), only needed where DESNZ has no split:**
DESNZ's own "Low Carbon Dispatchable Power" range (2–7 GW) mixes biomass/
BECCS with gas CCUS and hydrogen-to-power — not separable into
grid-core's `biomass` id from the DESNZ table. For `biomass` and
`battery_energy_gwh` (which DESNZ doesn't publish energy for at all),
this pack falls back to the NESO workbook and must name one pathway.
**Committed pathway: "Further Flex and Renewables" (FF&R).** Justification:
FF&R is listed first in every NESO/DESNZ table and figure in the Action
Plan (Table 1, Table 2, Figures 6/7/9), and it is the pathway that adds
*no* new dispatchable low-carbon thermal plant (gas CCS/H2P), which is
closer to today's committed build pipeline than New Dispatch's tranche of
first-of-a-kind gas CCS/hydrogen-to-power plant (Table 2's "Gas
CCS/Hydrogen" row, §4 — figure not reproduced here per that section's
licence note). The alternate (New Dispatch) pathway's value is
carried alongside every such row in the CSV (`alt_pathway_name`,
`alt_pathway_value` columns of `data/packs/cp2030/cp2030_fleet.csv`,
gitignored, sha256 in `data/packs/cp2030.sha256`) — licence
UNCLEAR-NESO-ToC (§3), not reproduced here; regenerate by re-extracting
the New Dispatch column from source D sheet ES1 (§4). **This is a stated
convention, not a claim** — any downstream
scenario quoting these two rows must carry "Further Flex and Renewables,
NESO CP2030 pathway" as a caveat, per the work order's quote-duty rule.
(This same FF&R commitment is reused for Task 2's wind zonal split, §9 —
one pathway, named once, not re-litigated per task.)

**LDES / pumped hydro — genuinely unmappable, not invented.** Neither
DESNZ's Table 1 nor NESO's Table 2 nor the ES1 workbook splits the LDES/
"Flexible" storage bucket into pumped-hydro-only vs. other long-duration
technologies (LAES, compressed air, iron-air). NESO's technical Annex 1
(§3.1.3) states the 2030 LDES mix is "achieved largely through PHES and
LAES across our pathways" but gives no per-technology GW split, and
separately states current PHES capacity (~3 GW, ~28 GWh) is assumed to
remain on the system while *new* LDES capacity could come from either
new PHES or new LAES/CAES — i.e. the split is a live modelling choice
NESO itself did not commit to a single number for. Per the brief's
"anything unmappable gets a report row + exclusion note, not an invented
split" rule, `pumped_hydro_power_gw` and `pumped_hydro_energy_gwh` are
**left empty in the CSV** with an exclusion note; the aggregate is
carried as an informational `ldes_aggregate_gw` row instead. A secondary
inconsistency worth flagging: NESO's Annex 1 prose (§3.1.2) states the
2030 LDES range should be **"5 – 8 GW"**, which does not match DESNZ
Table 1's **"4 – 6 GW"** for the same nominal quantity — both are
CP2030-family documents; the discrepancy is unresolved in the source
material and is simply recorded here, not adjudicated. (Task 2's
resolution for the *zonal pack* — carry the committed 2024 PHES fleet
unchanged rather than inventing a 2030 PHES-only split — is in §9.)

## 6. Demand (Step 4)

**`annual_demand_twh_2030 = 287`**, identical under both NESO pathways.
Primary citable location: NESO main report p.21 — *"This results in an
electricity demand growth of approximately 11% to 287 TWh from today to
2030"* — and Table 2's "Annual demand (TWh)" row (258 / 287 / 287). This
is licence-UNCLEAR (§3) since it comes only from the NESO report; the
DESNZ Action Plan shows the same growth only as an uncaptioned bar chart
(Figure 8, values embedded in an SVG, not machine-readable text), so no
clean-licence citable number for this quantity was found.

**Definition wedge (load-bearing, same pattern as the FES-vs-CCC wedge in
`docs/notes/stage7-pathways-data-report.md` §6):** the 287 TWh figure is
described in NESO's own prose as **"consumer electricity demand"**
(Figure 3/8's framing: residential + industrial & commercial + transport
growth from a 2023 base). It is **not** the same boundary as the ES1
workbook's own `Demand Total (GWh) - Excluding Electrolysis` variable,
which is **315.16 TWh** for 2030 under both pathways — 28 TWh higher,
almost certainly because the workbook total includes transmission/
distribution losses, pumped-storage consumption and/or other system-level
uses that the "consumer demand" headline nets out. Including grid-
connected electrolysis on top of that broader total: FF&R
315.16 + 14.86 = **330.02 TWh**; New Dispatch 315.16 + 13.39 =
**328.55 TWh**. No source document reconciles these three numbers
explicitly; the wedge is stated, not resolved. Any downstream scenario
must pick one demand boundary and state which (per the brief's own
instruction: "the definition matters downstream"). (Zonal demand
allocation is out of scope for Task 2, which allocates fleet only — see
§9's scope note. The 3-zone scenario's own demand-split convention,
already committed in `scenarios/gb-2024-3zone.toml`, is a level-only
33%/67%/89.9% GB share and is untouched here.)

## 7. Files delivered (Task 1)

- `data/packs/cp2030/raw/` — six fetched/rendered source artefacts +
  two licence-evidence pages (gitignored, not committed; see §1).
- `data/packs/cp2030/cp2030_fleet.csv` — the derived table (gitignored,
  not committed; see §1). Columns:
  `technology,capacity_gw,range_low_gw,range_high_gw,pathway,
  alt_pathway_name,alt_pathway_value,licence_status,source_ref,note`.
  13 rows: the 10 the brief requires (`offshore_wind`, `onshore_wind`,
  `solar`, `nuclear`, `ccgt`, `biomass`, `hydro`, `battery_power_gw`,
  `battery_energy_gwh`, `pumped_hydro_power_gw`,
  `pumped_hydro_energy_gwh`, `annual_demand_twh_2030` — that's actually
  11; `pumped_hydro_power_gw`/`pumped_hydro_energy_gwh` are present but
  empty per §5) plus one informational extra (`ldes_aggregate_gw`).
- `data/packs/cp2030.sha256` — manifest (Task 1 delivered nine lines;
  Task 2 adds a tenth, §9).
- This report.

## 8. Open questions for the reviewer/supervisor (Task 1)

1. **The NESO-artefact licence finding (§3)** is new and, if confirmed,
   may affect other in-flight or future work that cites NESO Clean Power
   2030 report/annex/workbook numbers directly (as opposed to Data Portal
   datasets) — worth a decision row or a D1-scope note, supervisor's call.
2. **Pathway choice (§5)** — Further Flex and Renewables was picked for
   the two NESO-workbook-only rows on stated grounds (§5); if the
   supervisor wants New Dispatch instead (or wants both carried forward
   into the scenario package rather than one committed choice), the
   alternate values are already in the CSV (`alt_pathway_*` columns) —
   no new evidence needed. Task 2's wind zonal split (§9) reuses this same
   FF&R commitment, so revisiting it would also move the zonal shares.
3. **`pumped_hydro_*` are empty** (§5) — resolved for the zonal pack by a
   controller ruling at Task 2 (§9): carry the committed 2024 PHES fleet
   unchanged. If a downstream task needs a genuine 2030 PHES-only
   forecast (as opposed to a "no LDES build-out" stated assumption), it
   will need either a different named source (e.g. a specific PHES
   pipeline/TEC-register count) or its own stated assumption.
4. **Zonal allocation** (work order "What is new" item 1, second half) —
   **done at Task 2, see §9.**

## 9. Allocation (Task 2) — zonal split, a stated convention

**Scope.** Allocates Task 1's GB-total fleet (§4/§5) across the three
zones of `scenarios/gb-2024-3zone.toml` (NSCO / SSCO / RGB). Fleet only —
demand is out of scope (§6). Output:
`data/packs/cp2030/cp2030_fleet_zonal.csv` (gitignored, not committed —
same rule as §1; pinned by `data/packs/cp2030.sha256`). Build/check
script (committed, stdlib-only Python ≥ 3.11):
`scripts/cp2030-zonal/build_zonal.py` (README:
`scripts/cp2030-zonal/README.md`).

**Every number below is a stated convention, not a claim.** The
allocation method must be quoted alongside every zonal figure drawn from
this pack — this is not optional decoration; it is the caveat the work
order's quote-duty rule requires.

### 9.1 Wind — Step 1: Scotland/rest split, then REPD-northing N/S sub-split

Preference (a) from the brief was workable: the NESO Clean Power 2030
data workbook (document D, already logged in §2/§3) has a sheet **ES5
"Generation Spatial data"** ("These data show our regional projections
for different generation and storage types") giving 2030 `Capacity (MW)`
by technology for eight NESO regions (East England, Midlands, North
England, **North Scotland**, South East, **South Scotland**, South West,
Wales), for both pathways. Committed pathway: Further Flex and
Renewables — the same commitment already made in §5, not re-litigated.

Cross-checks (independent artefacts, same underlying model; exact figures
not reproduced here — licence UNCLEAR-NESO-ToC, §3 — see the pinned CSV
below):
- Summing all eight ES5 regions reproduces the ES1 sheet's GB totals to
  the last quoted decimal, for both offshore and onshore wind.
- ES5's onshore Scotland total (North + South Scotland) matches Annex 1
  §4.1.2.3's prose almost exactly: *"We have assumed there is 20 GW of
  onshore wind in Scotland in 2030"* and *"an additional 2 GW of onshore
  wind in England and Wales, reaching 7 GW in 2030."* Two independent
  NESO artefacts (a data-workbook sheet and prose in a different annex
  PDF) agree to within rounding — this is the strongest cross-check in
  either data report.
- No equivalent offshore Scotland/rest prose split was found in the main
  report or Annex 1 (checked both, `grep -in scotland` across
  `pdftotext -layout` extracts) — ES5 is the *only* source found for the
  offshore split, not merely the preferred one.

**GB-total Scotland shares derived from ES5 (FF&R).** Regional
`Capacity (MW)` by technology, eight NESO regions, Further Flex and
Renewables pathway; sheet ES5 of source D (§2, retrieved 2026-07-10).
**Licence: UNCLEAR-NESO-ToC (§3).** Values (per-region MW, the
Scotland/rest-of-GB share derived from them) pinned in
`data/packs/cp2030/es5_spatial_ffr.csv` (gitignored; sha256 in
`data/packs/cp2030.sha256`); regenerate via
`scripts/cp2030-zonal/build_zonal.py` after fetching source D and
extracting sheet ES5's regional Capacity (MW) rows into that file (the
script errors with a fetch-first message if the file is absent). Not
transcribed here.

**Within-Scotland N/S sub-split:** the committed REPD-northing capacity
shares already adopted for the 2024 3-zone scenario
(`data/packs/cf-gb2/gb3_cf_report.json`, key
`adopted_capacity_n_share_repd_northing`): offshore 0.994, onshore
0.4078. Using ES5's own regional split directly (North Scotland ÷
(North+South Scotland)) would give a *different*, pathway-specific N/S
ratio — not reproduced here (same ES5 licence status) — but the brief
explicitly names the REPD-northing shares as "already a committed
convention, cite it" in preference to deriving a second one from ES5, so
REPD-northing is used for the N/S step and ES5 only for the
Scotland/rest step. This is a **deliberate two-source stack**, not an
oversight: Scotland/rest from the Plan's own regional projection;
N/S-within-Scotland from the boundary convention the 3-zone scenario
itself already uses for the 2024 fleet — consistency with the scenario
family's existing convention was judged to matter more than internal
consistency of a single NESO table.

Applying both steps to Task 1's GB totals (46.5 GW offshore, 28.0 GW
onshore) gives the final NSCO/SSCO/RGB wind split — **licence
UNCLEAR-NESO-ToC** (it encodes the ES5 Scotland/rest proportion), not
reproduced here; values pinned in
`data/packs/cp2030/cp2030_fleet_zonal.csv` (gitignored; sha256 in
`data/packs/cp2030.sha256`), regenerate via `build_zonal.py` as above.

**Caveat to carry on every quote:** "NESO CP2030 Further Flex and
Renewables pathway, ES5 regional Scotland/rest share × the 2024 3-zone
scenario's REPD-northing N/S sub-split — a stated convention, not a
claim." Licence: UNCLEAR-NESO-ToC (§3), same finding as every other FF&R
workbook figure — no new licence question.

### 9.2 Non-wind — Step 2: 2024 zonal proportions scaled to Plan totals

For solar, nuclear, biomass, hydro, and battery (power and energy), the
2024 zonal capacities read from `scenarios/gb-2024-3zone.toml`
`[[zones.fleet]]` / `[[zones.storage]]` blocks are converted to
proportions and applied to Task 1's GB total for that technology
("siting inertia" — a stated convention, not a claim: it assumes 2030
build-out follows today's fleet footprint, which is not obviously true
for solar/battery where siting is far less locationally constrained than
offshore wind or nuclear).

- **Solar:** RGB-dominant (18.2 / 18.7 = 97.3% of the 2024 GB total),
  per the committed 2024 proportions, exactly as the brief's Step 2
  anticipated.
- **Nuclear:** NSCO has none in 2024 (no nuclear station north of B4) —
  stays absent in 2030 per the "absent stays absent" rule. SSCO (Torness)
  and RGB (Heysham 1+2, Hartlepool, Sizewell B) split the Plan's 3.5 GW
  midpoint by their 2024 shares (20.2% / 79.8%).
- **Biomass:** NSCO and SSCO both absent in 2024 (Drax/Lynemouth/MGT are
  all English, RGB-only per the committed 2-zone convention) — stay
  absent; all 3.994 GW (FF&R) lands in RGB.
- **Hydro:** all three zones present in 2024 (Scottish hydro is
  overwhelmingly north of B4 per the REPD-northing convention already
  baked into the 2024 scenario file's own NSCO/SSCO hydro split) — simple
  three-way proportion.
- **Battery power/energy:** both scaled by the *same* 2024 zonal shares
  used for storage in the scenario file (NSCO/SSCO/RGB storage blocks).
  **Mixed-bases caveat carried forward from Task 1 (§5):** battery power
  (25.0 GW, DESNZ midpoint) and battery energy (48.86 GWh, NESO FF&R
  workbook) are not from the same source, so the zonal power:energy
  ratio per zone will not exactly match either the 2024 ratio or a single
  clean duration figure — this is a Task 1 defect inherited unchanged,
  not introduced here.

**ccgt — a judgment call, stated explicitly.** Task 1's ruling folds
*all* unabated gas onto the `ccgt` id (no 2030 `ocgt` row). The 2024
scenario file, however, has both `ccgt` and `ocgt` fleet rows (RGB has
1.0 GW of 2024 OCGT that would be silently dropped from the siting base
if the 2024 proportion were computed from the `ccgt` row alone). **Stated
convention:** the 2024 zonal base for the 2030 `ccgt` row is 2024
**ccgt + ocgt capacity combined** by zone (NSCO 1.18 GW, SSCO 0, RGB
29.82 GW — Peterhead is the only Scottish unabated gas plant either way),
so RGB's OCGT siting is folded into the base rather than dropped. The
effect on the result is small (RGB share moves from 96.07% ccgt-only to
96.19% combined) but the choice is recorded rather than made silently.

| Technology | NSCO GW | SSCO GW | RGB GW | Note |
|---|---|---|---|---|
| ccgt | 1.332258 | 0.000000 | 33.667742 | 2024 base = ccgt+ocgt combined |
| solar | 0.853706 | 0.376241 | 44.770053 | |
| nuclear | 0.000000 | 0.705932 | 2.794068 | NSCO absent both years |
| biomass | 0.000000 | 0.000000 | 3.994000 | NSCO/SSCO absent both years |
| hydro | 1.599479 | 0.085247 | 0.212274 | |
| battery_power_gw | 1.773282 | 1.864218 | 21.362500 | DESNZ midpoint basis |
| battery_energy_gwh | 3.465699 | 3.643431 | 41.750870 | NESO FF&R basis — mixed bases, see above |

### 9.3 Pumped hydro — controller ruling, carried unchanged

Task 1 found no PHES-only 2030 figure — LDES is published only as an
aggregate (DESNZ 4–6 GW; NESO ES1 workbook 7.86/4.57 GW by pathway),
mixing PHES with LAES/CAES/iron-air, and NESO's own Annex 1 states the
split is a live modelling choice it did not commit to (§5). **Ruling
(task-2 brief, controller's instruction):** carry the committed 2024
pumped-hydro fleet unchanged — no LDES build-out beyond today's PHES plus
the Plan's batteries.

| Technology | NSCO | SSCO | RGB |
|---|---|---|---|
| pumped_hydro_power_gw | 0.74 | 0 | 2.088 |
| pumped_hydro_energy_gwh | 13.4 | 0 | 10.5 |

Values read directly from `scenarios/gb-2024-3zone.toml`
`[[zones.storage]]` (`kind = "pumped_hydro"`): NSCO Cruachan 440 MW +
Foyers 300 MW = 740 MW / 7.1 + 6.3 = 13.4 GWh; RGB Dinorwig 1,728 MW +
Ffestiniog 360 MW = 2,088 MW / 9.1 + 1.4 = 10.5 GWh; SSCO has no PHES.

**Stated convention (must travel on every quote of these two rows):**
"2024 PHES fleet held flat to 2030 — no LDES build-out modelled." Today's
committed 2.83 GW PHES fleet sits inside DESNZ's 4–6 GW 2030 LDES
aggregate, so this convention **understates** 2030 storage relative to
the Plan. **Direction of bias: UP on constrained/curtailed energy** (less
storage than the Plan's LDES range implies means less capacity to shift
wind off constrained hours) — a conservative-for-the-headline direction
if the constraint study's finding is "the grid we're buying isn't
big/flexible enough", since the true Plan fleet would curtail somewhat
less than this pack's fleet does.

There is no Task 1 GB total to check these two rows against (§8 item 3),
so the build script's 1e-9 reproduction check is skipped for them by
design — flagged in the check-script output (`SKIP`, not a silent pass).

### 9.4 Check-script output (build run, this session)

```
$ python3 scripts/cp2030-zonal/build_zonal.py
OK       offshore_wind            zonal_sum=46.500000000 gb_total=46.500000000 diff=0.00e+00
OK       onshore_wind             zonal_sum=28.000000000 gb_total=28.000000000 diff=0.00e+00
OK       ccgt                     zonal_sum=35.000000000 gb_total=35.000000000 diff=0.00e+00
OK       solar                    zonal_sum=46.000000000 gb_total=46.000000000 diff=0.00e+00
OK       nuclear                  zonal_sum=3.500000000 gb_total=3.500000000 diff=0.00e+00
OK       biomass                  zonal_sum=3.994000000 gb_total=3.994000000 diff=0.00e+00
OK       hydro                    zonal_sum=1.897000000 gb_total=1.897000000 diff=0.00e+00
OK       battery_power_gw         zonal_sum=25.000000000 gb_total=25.000000000 diff=0.00e+00
OK       battery_energy_gwh       zonal_sum=48.860000000 gb_total=48.860000000 diff=0.00e+00
SKIP  pumped_hydro_power_gw: no Task 1 GB total to check against
SKIP  pumped_hydro_energy_gwh: no Task 1 GB total to check against
PASS: all checked rows reproduce their Task 1 GB total to <= 1e-09
Wrote data/packs/cp2030/cp2030_fleet_zonal.csv
```

Every checked row reproduces its Task 1 GB total to machine precision (by
construction: each split computes two zones from a proportion and derives
the third as the exact remainder, so floating-point rounding — not the
proportion arithmetic itself — is the only source of residual, and it is
~15 orders of magnitude below the 1e-9 gate).

### 9.5 Files delivered (Task 2)

- `data/packs/cp2030/cp2030_fleet_zonal.csv` — derived table (gitignored,
  not committed; §1/§9). Columns: `technology,nsco_gw,ssco_gw,rgb_gw,
  convention_ref,note`. 11 rows, matching Task 1's 11 fleet rows exactly
  (`annual_demand_twh_2030` and the informational `ldes_aggregate_gw` row
  are demand/informational, not fleet, and are not zonally split).
- `scripts/cp2030-zonal/build_zonal.py` + `README.md` — committed
  build/check script (stdlib-only Python ≥ 3.11; reads Task 1's CSV, the
  2024 scenario TOML, and the REPD-northing JSON; writes the zonal CSV;
  asserts the 1e-9 reproduction check; exits nonzero on failure). This is
  the pack's own reproducibility guard, not a one-off computation —
  re-running it after any upstream change (a re-pinned Task 1 CSV, an
  edited scenario file) regenerates and re-checks the zonal CSV.
- `data/packs/cp2030.sha256` — one line added
  (`cp2030/cp2030_fleet_zonal.csv`), ten lines total. Verified:
  `shasum -a 256 -c data/packs/cp2030.sha256` from `data/packs/` → all
  ten `OK`.
- This section.

**Fix round (2026-07-10, merge ruling on `cp2030-constraint-40y`):**
`build_zonal.py` previously hardcoded the ES5 regional-MW dict
(`ES5_FFR_CAPACITY_MW`) inline. Moved to a gitignored data file,
`data/packs/cp2030/es5_spatial_ffr.csv` (columns:
`technology,region,capacity_mw`), loaded at run time; the script now
errors with a fetch-first message if the file is absent. One line added
to `data/packs/cp2030.sha256` for the new file (eleven lines total). See
§9.1 for the corresponding prose trim (citation + pointer, no bulk ES5
transcription left in this report).

### 9.6 Concerns / limitations, stated not hidden

1. **The two-source stack (§9.1)** — Scotland/rest from ES5 (a 2030
   pathway projection), N/S-within-Scotland from REPD-northing (a 2024
   *committed capacity* convention, not a projection) — is a genuine
   apples-to-oranges join. It was chosen because the brief explicitly
   privileges REPD-northing as "already a committed convention", but a
   reviewer could reasonably prefer ES5's own North/South Scotland
   regional split throughout (a different N-share for each technology —
   figure not reproduced here, licence UNCLEAR-NESO-ToC, §3/§9.1) for
   internal consistency with a single source. Both are defensible; only
   one is committed here.
2. **Siting-inertia is a stronger assumption for some technologies than
   others** (§9.2) — plausible for nuclear/hydro (site-constrained,
   long-lived), much weaker for solar/battery (siting is comparatively
   unconstrained, and 2030 battery capacity is 5.6× the 2024 GB total, so
   "follow today's footprint" is doing a lot of extrapolation on a small
   base). Flagged, not resolved — the brief's own Step 2 mandates this
   rule regardless.
3. **The ccgt combined-base choice (§9.2)** is a judgment call with a
   small (~0.1pp) effect on the result; recorded so it is not mistaken
   for a transcription.
4. **Pumped-hydro rows carry no GB-total check** (§9.3) — by construction
   (no such total is published), not a gap in the check script.

## 10. Task 3 — planned-wire B4/B6 2030 boundary capabilities (ETYS)

Serves the work order's item 2 "Planned wire" leg: pin the post-
reinforcement B4/B6 capabilities the Plan assumes, from the committed
ETYS pack, cited and checksummed. Uses the pre-existing pack
`data/packs/etys/` (raw gitignored; manifest `data/packs/etys.sha256`;
full provenance, licence finding and reproduction steps already recorded
in `docs/notes/b6-etys-artefact.md` — this section does not repeat that
diligence, only extends the pack with one derived CSV per the
fetch-and-build convention used throughout this report (§1, §9.5)).

### 10.1 Verification (Step 1)

`shasum -c data/packs/etys.sha256` (from `data/packs/`), before and after
adding the derived CSV line: all lines `OK` both times (output in §10.5).
The load-bearing raw artefact,
`etys/raw/etys_2025_boundary_chart_data.xlsx`
(sha256 `5199c86cc4038bddf46928df0e23565f8315bbd50debc6b63db08fef2b2c56d7`),
is unchanged from the addendum's retrieval (2026-07-06, neso.energy,
NESO Open Data Licence per the addendum's §"Licence" — that finding
stands unchanged; nothing new is redistributed here beyond the ETYS-
sourced derived numbers already covered by that verdict).

### 10.2 Extraction (Step 2) — re-derived, not trusted from memory

Sheet "ETYS 2025 Chart Data", rows keyed `Boundary=B4|B6`,
`Category=Capability`, `Scenario` (FES25 background) ∈ {HT, EE, HE},
years 2025 and 2030 (2025 carried alongside 2030 purely as the
re-derivation check against the addendum's cited anchor — it is not a
"planned wire" figure). Read by `scripts/etys-boundary-2030/build.py`,
which verifies the workbook checksum against `data/packs/etys.sha256`
before reading and writes the CSV deterministically (stdlib + openpyxl,
no network).

Full extracted table (`data/packs/etys/etys_boundary_capability_2030.csv`,
12 rows, transcribed here per the pack's fetch-and-build convention —
the derived CSV itself is gitignored, only its checksum is committed):

| boundary | fes_background | year | capability_mw | sheet_ref |
|---|---|---|---|---|
| B4 | HT | 2025 | 4002 | 'ETYS 2025 Chart Data'!row71,col=2025 |
| B4 | HT | 2030 | 7313 | 'ETYS 2025 Chart Data'!row71,col=2030 |
| B4 | EE | 2025 | 4002 | 'ETYS 2025 Chart Data'!row78,col=2025 |
| B4 | EE | 2030 | 7313 | 'ETYS 2025 Chart Data'!row78,col=2030 |
| B4 | HE | 2025 | 4002 | 'ETYS 2025 Chart Data'!row85,col=2025 |
| B4 | HE | 2030 | 7313 | 'ETYS 2025 Chart Data'!row85,col=2030 |
| B6 | HT | 2025 | 6700 | 'ETYS 2025 Chart Data'!row113,col=2025 |
| B6 | HT | 2030 | 15354 | 'ETYS 2025 Chart Data'!row113,col=2030 |
| B6 | EE | 2025 | 6700 | 'ETYS 2025 Chart Data'!row120,col=2025 |
| B6 | EE | 2030 | 15354 | 'ETYS 2025 Chart Data'!row120,col=2030 |
| B6 | HE | 2025 | 6700 | 'ETYS 2025 Chart Data'!row127,col=2025 |
| B6 | HE | 2030 | 15354 | 'ETYS 2025 Chart Data'!row127,col=2030 |

**Both anchors from `b6-etys-artefact.md` re-derived exactly**: B4 2025 =
4,002 MW (all backgrounds), B6 2030 HT = 15,354 MW. Not a coincidence to
gloss over: **B4 and B6 Capability is identical across HT/EE/HE, in both
2025 and 2030** — every other boundary in the sheet (e.g. B0, SC1) does
vary the `Capability`/`5pc`/`25pc` flow rows by scenario, but for these
two boundaries the *network capability* line (as opposed to the flow
percentile lines) does not depend on the FES25 demand background. This
makes sense physically — capability is a statement about what the
committed transmission reinforcement plan physically delivers by a given
year, not a function of how much power flows across it under a given
demand scenario — but it means the "choice of background" the brief
asks to make visible turns out not to change the number for this pack.
The choice is still recorded below because (a) the brief asks for it
named, (b) it is the right general practice for a pack whose *other*
boundaries do vary by background, and (c) a future ETYS edition could
break the invariance.

**Chosen pair for the planned-wire variant: (B4_2030_mw, B6_2030_mw) =
(7,313, 15,354), under FES25 background "Holistic Transition" (HT).**

### 10.3 Background-mapping decision (HT) — evidence

The brief's judgment point: which FES25 background (HT/EE/HE) maps to
the Clean Power 2030 Action Plan. Checked the CP2030 documents first
(the brief's suggested first stop), then ETYS, then FES 2025 — and the
CP2030 documents are NOT silent; they state the mapping directly:

- **CP2030 main report** (`data/packs/cp2030/raw/cp2030-main-report.pdf`,
  already pinned for Task 1) glossary entry, verbatim:

  > "HT — Holistic Transition (Future Energy Scenarios pathway)"

  i.e. NESO's own report defines "HT" as shorthand for exactly the FES
  pathway named in this task's ETYS Scenario column.
- **CP2030 Annex 1** (demand and supply analysis,
  `data/packs/cp2030/raw/cp2030-annex1-demand-supply.pdf`, already
  pinned for Task 1), "Basis for our analysis", verbatim:

  > "We have based demand on the Holistic Transition pathway from
  > Future Energy Scenarios: ESO Pathways to Net Zero 2024 (FES 2024)
  > ... "

  This is a direct, first-party statement that the Clean Power 2030
  analysis is built on Holistic Transition (FES 2024 edition — see the
  vintage note below).
- **CP2030 Annex 4** (costs and benefits,
  `data/packs/cp2030/raw/cp2030-annex4-costs-benefits.pdf`, already
  pinned for Task 1) corroborates: "Holistic Transition pathway (FES
  2024) narrative", and cites Hydrogen Evolution only for a gas-price
  sensitivity, not the central case.
- Cross-checked against **the FES 2025 report**
  (`data/packs/fes2025/raw/fes2025-report.pdf`, pack `data/packs/fes2025/`,
  already committed for Task 1's ES1 sourcing, NESO Open Data Licence —
  see `scripts/fes-pathway/build.py` header), which independently
  confirms the same linkage from NESO's later publication, p.43:

  > "NESO's Clean Power 2030 advice (November 2024) was based on
  > electricity demand from the Holistic Transition pathway in FES 2024."

  and p.31: "As with FES 2024, Holistic Transition is the only pathway
  achieving the 2030 NDC" — Holistic Transition is FES's continuing
  central net-zero pathway name across the 2024→2025 editions, so the
  FES 2024 anchor above carries forward to the FES 2025 background
  labelled "HT" in the ETYS 2025 workbook's Scenario column used here.
- **Vintage note (honesty item):** the CP2030 documents were built on
  FES **2024**'s Holistic Transition, and this task extracts from an
  ETYS 2025 workbook keyed to FES **2025** backgrounds — the pathway
  *name* ("Holistic Transition") is continuous across editions (per the
  FES 2025 report's own "As with FES 2024" framing above), but the
  underlying numbers are not identical vintages. This is the same
  vintage-continuity reasoning already accepted elsewhere in this repo:
  `data/reference/fes-pathway.toml` (Task 1's Q8 pathway reference) uses
  FES 2025's HT and cites the same p.43 sentence for the CP2030
  linkage, without re-deriving from FES 2024. This task follows that
  precedent rather than reopening it.
- **CP2030 pathways vs. FES backgrounds are still a disjoint pair of
  vocabularies** (Task 1 §1 already established FES 2025 carries no
  "Clean Power 2030" pathway of its own; CP2030's own two pathways are
  "Further Flex and Renewables" / "New Dispatch", used elsewhere in this
  report for the *fleet* numbers, §5, §9.1). The finding above answers a
  narrower, different question — which FES pathway *the CP2030 analysis
  itself was demand-modelled on* — which is exactly the question this
  task's ETYS Scenario column poses (ETYS backgrounds are FES pathways,
  not CP2030 pathways). The two document families agree with each other
  on that narrower question, which is why the ruling below is not a
  fallback-convention guess.

**Ruling: HT.** Stated convention, carried as a caveat on every quote of
this pair — though per §10.2 the caveat is moot for the capability
number itself (EE/HE give the same MW), it still matters for which
background any *co-quoted* FES25-background-dependent number (e.g. a
demand or flow percentile row from this same sheet) must be taken from
if this pack is ever extended.

### 10.4 Reverse capabilities (Step 3 ruling)

Checked: does the workbook publish `Category = "Capability (Reverse)"`
rows for B4 or B6? **No.** The sheet publishes reverse capability only
for five *other* boundaries — SC1, SC1.5, SC2, SC3, SW1 (all Scotland-
internal or Scotland/England boundaries in NESO's own numbering, none of
them B4 or B6) — confirmed by enumerating every `(Boundary, Category)`
pair in the sheet (457 data rows; distinct categories:
`5pc/25pc/75pc/95pc/Capability/Capability (Reverse)/Economy_RT/
Security_RT`; distinct boundaries: B0, B1a, B2, B4, B5, B6, B7a, B8, B9,
B13, EC5, LE1, NW1-4, SC1, SC1.5, SC2, SC3, SW1). B4 and B6 have no
`Capability (Reverse)` row in any background.

**Ruling: keep the committed 2024 reverse values unchanged.** Per
`scenarios/gb-2024-3zone.toml`:
- B4 `reverse_capacity_gw = 4.0` (comment: "ETYS planning applied
  symmetrically (no import series)" — already a stated assumption for
  exactly this reason).
- B6 `reverse_capacity_gw = 3.5` (HARETORIM 2021-22 median import — not
  ETYS-sourced at all, so the ETYS workbook's silence is irrelevant to
  it).

Neither figure is touched by this task; the CSV carries forward-only
Capability rows. `scripts/etys-boundary-2030/build.py` asserts this
finding programmatically (exits nonzero if a future edition adds
Capability (Reverse) rows for B4/B6, so the ruling cannot go silently
stale).

### 10.5 Files delivered (Task 3) + verification transcript

- `data/packs/etys/etys_boundary_capability_2030.csv` — derived table
  (gitignored, not committed — same convention as every other pack's
  derived CSV in this report, §1). Columns:
  `boundary,fes_background,year,capability_mw,sheet_ref`. 12 rows (§10.2).
- `scripts/etys-boundary-2030/build.py` — committed build script
  (stdlib + `openpyxl`; reads the checksum from `data/packs/etys.sha256`
  itself rather than duplicating it, verifies the raw xlsx, writes the
  CSV, asserts the no-reverse-rows finding, exits nonzero on any
  mismatch).
- `data/packs/etys.sha256` — one line added:
  `etys/etys_boundary_capability_2030.csv`. Now 5 lines total.
- This section.

Verification transcript (this session):

```
$ python3 scripts/etys-boundary-2030/build.py "$(pwd)"
wrote data/packs/etys/etys_boundary_capability_2030.csv
reverse-capability check: no Capability (Reverse) rows for ('B4', 'B6') — OK

$ cd data/packs && shasum -c etys.sha256
etys/raw/etys_2025_publication.pdf: OK
etys/raw/etys_2025_boundary_chart_data.xlsx: OK
etys/raw/etys_b6_boundary_chart.html: OK
etys/raw/scottish_boundaries_page.html: OK
etys/etys_boundary_capability_2030.csv: OK
```

### 10.6 Concerns / limitations, stated not hidden

1. **B4/B6 forward capability is background-invariant in this ETYS
   edition** (§10.2) — the HT ruling (§10.3) is well-evidenced for the
   pack generally, but it happens to make zero numerical difference to
   the pair this task delivers. Flagged so a reader doesn't assume the
   evidence trail was pointless busywork, or mistake invariance in this
   edition for a guaranteed property of future ones.
2. **ETYS Capability is a single planning figure per boundary per year**,
   not itself scenario-conditioned on demand the way FES25's flow-
   percentile rows are — consistent with (1), but worth stating
   explicitly: the "capability" numbers here answer "what can the wires
   physically carry", the FES25 background answers "how much power do
   the wires need to carry", and this pack's brief asked for the latter
   question's label to be attached to the former's answer. That
   attachment is the stated convention (§10.3), not a claim that
   background changes the wire.
3. **The chosen pair is a *capability* ceiling, not a claim that the
   Plan's 2030 flows would actually reach it** — same status as every
   other ETYS Capability figure already in this repo (the 2024-wire
   pins in `gb-2024-3zone.toml` are observed day-ahead *limits*, a
   different, tighter, empirically-anchored quantity; §"B4 LINK" /
   "B6 —" comments in that file). The planned-wire variant (work order
   item 2) is explicitly this ETYS *planning* ceiling by design — carry
   that distinction on every quote, per the work order's own framing
   ("today's wire" vs "the wire we're buying").
4. **2025 rows are a re-derivation check, not a deliverable** — included
   in the CSV for traceability against `b6-etys-artefact.md`'s anchor,
   not because the study needs a 2025 planned-wire figure.

## 11. Task 4 — tiled 2024 traces (`data/packs/tiled-2024/`)

Genfuel and B4/B6 day-ahead limit traces for the CP2030 3-zone family's
40 weather years, built on the **D9 convention** already committed for
demand (`data/packs/demand-tiled/`, `scripts/era5-cf/tile_demand.py`):
for weather year Y, `trace(Y, month, day, half-hour) = trace(2024, month,
day, half-hour)`; Feb 29 is omitted for non-leap target years and kept
for leap ones (1988, 1992, ..., 2020, 2024); 2024's own file is the real
2024 data, not a copy, so the per-year family is uniform.

Two shapes, both built by `scripts/tiled-2024/build.py`:

- **`genfuel_<YEAR>.{parquet,csv}`** — DENSE. Columns are the exact union
  read from `generation_by_fuel_2024.parquet` by the
  `[[zones.exogenous_supply]]` blocks in `scenarios/gb-2024-3zone.toml`:
  the ten `int*` interconnector columns, `ps` (pumped-storage net) and
  `other`, plus `utc_start`. The source is a complete 17,568-period leap
  year with no gaps, so target row counts are exactly demand-tiled's
  (17,568 leap / 17,520 non-leap — checked against `demand-tiled/
  demand_{1985,1988,2024}.parquet` in the build script).
- **`b4_limits_<YEAR>.{parquet,csv}`, `b6_limits_<YEAR>.{parquet,csv}`**
  — SPARSE. Column `limit_mw` only, sliced to the 2024 calendar subset
  of `data/packs/b6/processed/{b4,b6}_da_flows_limits.parquet` (a rolling
  multi-year NESO fetch spanning 2023 to date). That 2024 subset itself
  has gaps inherited from the raw feed — whole missing days (b4: 8
  dates/288 rows; b6: 9 dates/354 rows) and a few present-but-null rows
  (3 each, `limit_mw` null). Per the brief, sparsity is preserved
  exactly: a target year gets a row for calendar date D only if the 2024
  source has one (present-but-null rows ARE carried, since the row
  itself is present); missing dates propagate as absent rows in every
  target year, never filled. Row counts consequently do NOT match
  demand-tiled's — e.g. b4: 17,280 (2024, real) / 17,232 (non-leap,
  = 17,280 - 48 Feb-29 rows) / 17,280 (leap); b6: 17,214 / 17,166 /
  17,214. Both families keep `utc_start` as `timestamp[us, tz=UTC]`
  (docs/03-domain-model.md, ADR-3), matching the source file's own
  layout (genfuel: plain column; b4/b6: pandas index) — physically the
  same Arrow column either way, which is all `grid-core/src/trace.rs`
  inspects (`TIME_COLUMN`).

Identity check (brief step 2): `genfuel_2024`, `b4_limits_2024`,
`b6_limits_2024` are asserted value-identical to their sources on the
shared columns (`DataFrame.equals`) in the build script — all three pass.
Spot-check (brief step 1): genfuel row counts for 1985/1988/2024 checked
against `demand-tiled/demand_{YEAR}.parquet` in the build script — all
three pass. Sorted/unique/UTC-tz timestamps verified post-build for a
sample of output files (required by `load_sparse_power_trace_mw`'s
strictly-increasing-timestamp check and the dense loader's uniform-
half-hourly-spacing check; neither loader was modified — read-only
verification against the existing `grid-core` contract).

### 11.1 Files delivered (Task 4)

- `scripts/tiled-2024/build.py` — committed build script (pandas +
  pyarrow, pinned era5-cf venv per `scripts/fetch-b6/requirements.txt`
  precedent; deterministic, no network).
- `data/packs/tiled-2024.sha256` — 240 lines (3 trace families x 40
  years x 2 formats). `shasum -a 256 -c tiled-2024.sha256`, run from
  `data/packs/`, is all-OK.
- `data/packs/tiled-2024/genfuel_{1985..2024}.{parquet,csv}`,
  `b4_limits_{1985..2024}.{parquet,csv}`,
  `b6_limits_{1985..2024}.{parquet,csv}` — gitignored per the
  fetch-and-build rule (`data/**`, docs/05-validation.md); reproduced by
  running the build script, not committed.
- This section.

### 11.2 Concerns / limitations, stated not hidden

1. **B4/B6 day-of-week misalignment**, same caveat as demand-tiled: a
   2024 Tuesday's limit lands on whatever weekday year Y's same
   calendar date falls on. Standard for fixed-profile tiling studies
   (D9 precedent); the multi-year record's purpose is weather
   variability against a fixed fleet, wires, and (here) limit schedule.
2. **B4/B6 source window is NOT calendar-2024-only** — the processed
   file is a rolling ~3.5-year fetch (2023-01 to the fetch date); this
   task slices out the 2024 calendar subset before tiling, discarding
   the rest. Re-running `scripts/fetch-b6/build.py` and then this script
   reproduces the same 2024 subset as long as NESO has not revised
   historic 2024 rows in the interim (not checked here — out of this
   task's scope, flagged for the reviewer).
3. **Gap causes are not investigated** — the 8-9 missing days and 3 null
   rows are carried as NESO published them; no attempt is made to
   distinguish outage, publication gap, or masking convention. Per the
   brief, sparsity is preserved, not explained.
