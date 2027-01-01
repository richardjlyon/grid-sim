# Independent audit — the CCC CB7 Balanced Pathway 2050 encoding

**Provenance.** Commissioned 2026-07-26 as an independent adversarial review of
`scenarios/ccc-cb7-bp-2050.toml` and its supporting data. The auditor worked
from the primary source first — re-downloading all four CCC Seventh Carbon
Budget artefacts and verifying them sha256-identical to `data/packs/cb7.sha256`
— and only then read our encoding. It found **no transcription errors**: every
capacity, storage figure and demand total in the two scenario files matches the
CCC's published tables. The eleven findings below are all in the modelling layer
built on top.

**Status.** All eleven findings are carried into OpenSpec changes under
`openspec/changes/`. This note is the provenance record: the reasoning, the
arithmetic and the source locations behind those changes.

**Verification.** The load-bearing claims were independently re-checked against
the CCC's own workbook before the changes were written — the 2035 and 2050
energy balances, the implied renewable load factors, the published low-carbon
dispatchable generation, the interconnection contribution by event duration, and
the "further 21 GW" statement. Each reproduced. Finding 5's classification was
revised in review: the merit order is a documented and correct rule for
adequacy, and what is undeclared is its consequence in this scenario, not the
rule itself.

---

# Independent audit — CCC CB7 Balanced Pathway 2050 as encoded in Grid Sim

## 1. Verdict

**No — this encoding is not yet fit to carry a published number.** The transcription of the CCC's tables is genuinely accurate (I re-fetched all four CCC files independently; every one is bit-identical to `data/packs/cb7.sha256`, and every capacity, storage and demand figure in the two scenario files matches the source), but the *scenario built on top of that transcription* contains two large errors that are not declared anywhere and that point in opposite directions: the demand it serves is roughly a quarter too light, and the wind and solar fleet it runs is roughly a fifth too weak. The single biggest problem is that the pinned headline — 5,251 GWh of unserved energy — is the small arithmetic residue of those two large undeclared errors cancelling, so the number looks reasonable for reasons that have nothing to do with the CCC's pathway.

---

## 2. Issues, most serious first

### Issue 1 — The 2050 fleet is run on 2024's *delivered* wind and solar performance, cutting the pathway's own renewable energy by about a fifth
**Class: SILENT ASSUMPTION** (the largest single number in the whole encoding, and it is nowhere named)

**What we did.** The scenario applies the 2024 capacity-factor traces — the fraction of nameplate each technology actually produced, half-hour by half-hour — to the 2050 fleet. Those traces were tuned to reproduce *observed 2024 GB output*: offshore 0.3530, onshore 0.2927, solar 0.0849 (`docs/notes/era5-cf-2024-report.md` §, calibration table). Convention 2 of the shared header says only "2024 ERA5-derived CF traces … calibrated to observed 2024 energies". No bias direction, no magnitude.

**What the source says.** The CCC's own 2050 average-weather-year generation (charts workbook sheet 7.5.3) implies offshore 0.4651, onshore 0.3278, solar 0.0993.

**The arithmetic.**

| | Our trace | CCC implied | 2050 energy, our trace | CCC published |
|---|---|---|---|---|
| Offshore wind (125 GW) | 0.3530 | 0.4651 | 387.6 TWh | 509.3 TWh |
| Onshore wind (37.41 GW) | 0.2927 | 0.3278 | 96.2 TWh | 107.4 TWh |
| Solar (106.4 GW) | 0.0849 | 0.0993 | 79.3 TWh | 92.6 TWh |
| **Total** | | | **563.1 TWh** | **709.4 TWh** |

That is **146 TWh, or 21%, of the pathway's weather-driven energy simply absent** — more than the electrolysis wedge and the losses wedge combined. I cross-checked this against the pinned run itself: back-solving the energy balance from the pinned unserved, curtailment, storage and thermal figures gives renewable availability of ~565 TWh, which matches.

**Two distinct causes, both real.** (a) The 2050 fleet is physically different — taller turbines, better sites — and the CCC's ~46.5% offshore load factor reflects that. (b) More seriously, our 0.3530 is a *delivered* figure. The repo's own calibration note says so: the adjustment factor of 0.8975 exists partly because "the raw curve has no curtailment (GB curtails offshore-heavy wind)". So **GB's actual 2024 curtailment is already baked into the trace, and the adequacy engine then curtails on top of it** — the same energy is thrown away twice, and the model's reported 59 TWh of curtailment is not a clean number. Using the note's raw physical figure (0.3933) instead still leaves a 102 TWh / 14% shortfall.

**Direction of bias.** Strongly adequacy-ADVERSE. It makes the pathway look far worse than the CCC's own modelling of it.

**Why it matters.** This is the number a hostile reviewer will find first, because it is the one that would let them say the run was rigged. It also happens to be roughly the same size as Issue 2, in the opposite direction, which is how the headline came out looking plausible.

**Confidence: High** on the existence and rough size; **Medium** on the exact 146 TWh, because the split between "different fleet" and "curtailment double-count" cannot be settled from published sources.

---

### Issue 2 — The demand basis excludes transmission and distribution losses, and nothing anywhere says so
**Class: ERROR**

**What we did.** We run 692.025 TWh, described as "the CCC's own published headline basis", excluding 89 TWh of surplus electrolysis, and state the fleet is therefore "under-loaded ~13% (89/692)".

**What the source says.** 692.025 TWh is the sum of the nine *end-use sector* gross electricity demands in the CCC full dataset. I checked the electricity supply sector's own row: it is **zero**. So the figure carries no network losses, no station load and no storage losses. The CCC prints the point explicitly under Figure 7.5.3, note 2: "Figures are before losses through transmission, distribution, and storage."

The CCC's own 2050 balance closes as follows: generation 868.29 TWh, plus imports 82.43, minus exports 84.14 = **866.58 TWh available**. End-use demand 692.03 plus electrolysis 89.0 = **781.03 TWh consumed**. The **85.6 TWh difference is the losses**. The same check at 2035 gives 52.9 TWh on the same ~10% ratio, which confirms the reading rather than a coincidence.

Meanwhile the demand *shape* we scale — `underlying_demand`, national demand plus embedded generation — is a generation-side quantity that already contains those losses (GB 2024: 261.8 TWh against roughly 240 TWh of final consumption). **So we take a losses-inclusive shape and scale it to a losses-exclusive total.** The units do not match.

**The correct figure.** The fleet must serve 866.6 TWh; we ask it for 692.0. That is not a 13% under-load, it is **25% (866.6 ÷ 692.0)** — or 20% expressed as a share of the right number. On a more conservative basis (applying the FES loss rate of 7.2% rather than the CCC's implied ~10%), the losses wedge alone is ~54 TWh; on the CCC's own balance it is ~86 TWh. Either way it is not zero and it is not named.

**Direction of bias.** Adequacy-FAVOURABLE, and much larger than declared. The "a fortiori" defence in the header — any shortfall we find would only be worse under the true load — still holds logically, but the header's stated 13% understates the margin of comfort by a factor of two.

**Confidence: High.** The sector decomposition and the two-year energy balance both give the same answer.

---

### Issue 3 — The published FES-vs-CCC comparison is wrong, in the direction that flatters the CCC pathway
**Class: ERROR** (this one is a quotable claim, sitting in two committed files)

**What we did.** Both `scenarios/ccc-cb7-bp-2050.toml` (lines 14–16) and `data/reference/pathways-published.toml` (lines 551–557) state: "like-for-like gross-incl-electrolysis is ~781 (CCC) vs ~785 (FES EE) TWh — nearly identical, where the headline 692-vs-785 suggests a 93 TWh gap."

**What the source says.** The FES figure of 784.736 TWh *includes* network losses — the repo carries them itself, 14.959 TWh transmission plus 41.469 TWh distribution. The CCC's 692.025 does not. Adding 89 TWh of electrolysis to the CCC number puts the two on the same electrolysis basis but not on the same losses basis, so the comparison is still apples to oranges.

**The correct comparison.** CCC on a full generation-side basis is 866.6 TWh (UK); adjusting to GB at the repo's own ~3% Northern Ireland share gives ~841 TWh, against FES's 784.7 TWh. **The CCC pathway is about 7% larger than FES Electric Engagement, not "nearly identical".** The original 93 TWh gap was in the wrong direction, but "nearly identical" replaced it with a different wrong answer rather than the right one.

**Direction of bias.** Presentational, and favourable to the CCC — it makes the CB7 demand look reconciled with NESO's when it is not.

**Confidence: High.**

---

### Issue 4 — "Low-carbon dispatchable" runs as an unlimited-fuel machine, and it burns fuel the scenario has already deleted
**Class: SILENT ASSUMPTION** (the 38.28 GW capacity treatment is well declared; the *energy and fuel chain* behind it is not)

**What we did.** 38.28 GW carried as one firm fleet entry, availability 1.0, on its own merit rung, uncosted. The pinned run has it generating **92,039 GWh — 92.0 TWh**, a 27% load factor.

**What the source says.** The CCC's own low-carbon dispatchable generation in 2050 is **47.65 TWh** — a 14% load factor, and the report states the cost figures "assume a constant load factor of 20% for illustrative purposes". The category is "gas CCS and hydrogen" (Figure 7.5.3 note 3). Its fuel is inside the pathway's own energy balance: 2050 low-carbon hydrogen production is 72 TWh from electrolysis plus 29 TWh from methane reformation with CCS, with **5–9 TWh of hydrogen storage**, and that hydrogen also has to serve industry, shipping and the rest of the economy. The CCC says explicitly that its modelling "co-optimises electricity and hydrogen production, given the interactions between these two systems".

**Why it matters — the double-count is real and it is circular.** The 72 TWh of electrolytic hydrogen is made from the 89 TWh of surplus electricity that this scenario *removes from demand*. So the scenario (a) deletes the load, which frees 89 TWh of generation to serve firm demand, and then (b) lets the plant that eats the resulting hydrogen run without any fuel limit at all, at double the CCC's own annual output. The benefit is taken twice.

**A second, sharper point.** If the 92 TWh were all hydrogen-fired at ~55% efficiency it would need ~167 TWh of hydrogen — more than the UK's entire 2050 low-carbon hydrogen production of 101 TWh. If it were all gas with carbon capture at ~50% efficiency it would need ~184 TWh of natural gas, against UK 2050 gas production of 2 mtoe (~23 TWh). Either way the fuel is imported. **The scenario is declared "autarkic" — no electricity across the wire — while depending on an unlimited imported fuel chain.** That inconsistency is not named anywhere, and it is exactly what a critic will reach for.

**Direction of bias.** Strongly adequacy-FAVOURABLE, and it is the largest single favourable assumption in the file.

**Confidence: High** on the structure and the 92-vs-47.65 comparison; **Medium** on the fuel-quantity figures, since the gas-CCS/hydrogen split is genuinely unpublished.

---

### Issue 5 — The dispatch order puts that unlimited machine ahead of storage, so the storage never really works
**Class: SILENT ASSUMPTION**

**What we did.** `MERIT_ORDER` places `low_carbon_dispatchable` at rung 9, ahead of storage discharge. The pinned run therefore has **pumped/medium-duration storage discharging only 3,564 GWh from a 433 GWh store (about 8 full cycles in a year) and batteries 2,102 GWh from a 139 GWh store (about 15 cycles)**.

**What the source says.** The CCC's Figure 7.5.5 — its 1-in-20 adverse weather year for 2040 — has grid storage and smart demand flexibility together meeting 16.7% of residual demand over periods up to a day. That is a working, hard-cycling fleet.

**Why it matters, specifically for the question this branch exists to answer.** The Montford claim is about *storage depletion*. A dispatch rule that always reaches for an uncosted, unlimited-fuel plant before touching the batteries guarantees the storage is never stressed, and therefore that the depletion behaviour cannot be observed. **Whatever this scenario is measuring, it is not the storage question.** Any storage figure quoted from this run is an artefact of the merit order, not of the CCC's fleet.

**Direction of bias.** Adequacy-FAVOURABLE overall, but the specific effect is that storage results are meaningless rather than merely biased.

**Confidence: High.**

---

### Issue 6 — Excluding 32.55 GW of smart demand flexibility while using a demand shape that already assumes flattening
**Class: DECLARED CONVENTION, but the interaction between it and the demand shape is a SILENT ASSUMPTION**

**What we did.** The 32.55 GW is excluded with the magnitude named, on the grounds that it is a peak-GW quantity and not a storage power/energy pair. Separately, the demand shape is 2024's, uniformly scaled, with no reprofiling for electrified heat or EVs — declared as adequacy-favourable.

**What the source says.** The CCC defines it as "the flexibility at peak" (Figure 7.5.3 note 3): demand that can be moved away from the peak hour. In the pathway it is the third leg of the reliability stool alongside storable energy and interconnection, and it grows to 32.36 TWh of time-shifted demand a year.

**Why it matters.** 32.55 GW is **26% of the constructed peak of ~126 GW** — bigger than nuclear, BECCS and other generation put together. But the two declared biases are not independent, and I do not think the header's framing survives inspection. I checked the peakiness directly: GB 2024 underlying demand has a peak-to-average ratio of 1.594; NESO's own FES Electric Engagement 2050 — a fully reprofiled, heat-and-EV-dominated year — has 1.603. **They are almost the same, because NESO's 2050 shape is already flattened by exactly the sort of smart flexibility we have excluded.** So we have borrowed a flattened *shape* and then deleted the *mechanism* that flattens it. The two declared biases do not cancel cleanly; they are two halves of one inconsistency.

**Direction of bias.** Net effect genuinely ambiguous, which is the problem — it is currently reported as two confidently-signed opposing effects.

**Confidence: Medium-High.** The load-factor comparison is solid; the inference about *why* FES's ratio is flat is reasoned, not quoted.

---

### Issue 7 — Autarky is a bigger departure from the CCC's design than the header implies, and the CCC published the number that shows it
**Class: DECLARED CONVENTION** (fairly argued, but under-informed by the source)

**What we did.** 27.938 GW of interconnection carried inert at zero availability, on the grounds that assuming firm imports at nameplate is the "infinite-source convention" the project's own decision record rejects.

**What the source says.** In the CCC's 1-in-20 adverse year, **interconnection meets 30.9% of residual demand over periods up to a day**, 4.9% up to a week and 2.5% beyond (Figure 7.5.5 data). Crucially, the CCC has already discounted for the objection: "There is also the potential for neighbouring countries to be simultaneously impacted by weather extremes, which could limit cross-border trade. **The modelling for this report takes these constraints into account**." So the CCC's 30.9% is *already* a correlated-scarcity-constrained figure, not nameplate.

**Why it matters.** The argument in the header is between two extremes — nameplate or nothing — when the source supplies a defensible middle. Zero is not "the CCC's pathway stress-tested"; it is a different system. That is a legitimate thing to model, but it must not be described as running the CCC's fleet.

**Direction of bias.** Adequacy-ADVERSE, correctly signed, larger than implied.

**Confidence: High.**

---

### Issue 8 — A published CCC adequacy number we do not carry
**Class: MISSING SOURCE FACT**

The CCC states (report p.216): meeting a higher security standard — stress-tested against the most adverse year in the 1940–2022 record — "**would require a further 21 GW of capacity … by 2050**". That is the CCC's own admission of how much its 2050 fleet is short of a worst-case standard, expressed in the same units our scenario works in. It appears nowhere in the encoding, the data report, or the quarantine list. It is the most directly relevant published number to the question this branch is asking, and it is the obvious comparator for any shortfall we report.

**Confidence: High.**

---

### Issue 9 — "Pumped hydro" is our word, not the CCC's, and the round-trip efficiency is inherited rather than argued
**Class: SILENT ASSUMPTION** (the label is flagged as a fold; the efficiency is not argued for this category)

**What we did.** 6.92 GW / 433 GWh as `pumped_hydro` at 0.76 round-trip efficiency — the fraction of stored energy you get back out. The rounded-integer provenance of 433 GWh is correctly and prominently flagged.

**What the source says.** The CCC calls this "medium-duration electricity storage (excluding hydrogen storage)" and defines the category as "pumped hydro **and other technologies at different stages of commercialisation (for example, compressed and liquid air storage, flow batteries, and thermal storage)**" (report p.210). It publishes no efficiency for any of them. At 62.6 hours' duration this cannot in practice be GB pumped hydro — the largest project in the pipeline, Coire Glas, is 1.5 GW / 30 GWh.

**Why it matters.** 0.76 is a reasonable pumped-hydro figure and a generous one for compressed-air storage (typically 0.5–0.7). Applying it to a category the CCC deliberately left open is a modelling choice presented as an inherited convention. Battery 0.88 is uncontroversial.

**Direction of bias.** Mildly adequacy-FAVOURABLE. Small in this run only because the merit order barely uses the store (Issue 5).

**Confidence: High** on the mislabelling, **Medium** on materiality.

---

### Issue 10 — UK-as-GB: the direction is right, but the assumption it conceals is not named
**Class: DECLARED CONVENTION, one unnamed component**

The header's core reasoning is sound: carrying UK demand *and* UK capacity together preserves the supply/demand ratio, and inventing a Northern Ireland derate would be worse. I checked the scope independently — the CCC dataset is labelled "United Kingdom" throughout and the demand figures are UK-wide. Two refinements:

- **The unnamed assumption is a wire, not a derate.** Northern Ireland sits on the Irish synchronous system, connected to GB by the 0.5 GW Moyle link. Folding NI demand *and* NI generation into one copperplate zone assumes perfect sharing across a link that does not exist. That is adequacy-FAVOURABLE, and it is the thing a critic will name — not the 3%.
- **The 3% is not uniform across technologies.** Northern Ireland holds roughly 8% of UK onshore wind but no offshore and no nuclear, so the overstatement is technology-dependent, not a flat scalar. Second-order, but "ratios approximately unaffected" is a slightly stronger claim than the evidence supports.

**Confidence: High** on the copperplate point; **Medium** on materiality (small).

---

### Issue 11 — The constructed peak, correctly declared, mis-signed in aggregate
**Class: DECLARED CONVENTION**

Correctly and prominently flagged as a construction, not CCC data. But the header's implied direction — that uniform scaling of a 2024 shape badly understates a heat-and-EV-dominated 2050 peak — does not survive the check in Issue 6: the resulting peak-to-average ratio (1.594) is essentially identical to NESO's own fully-modelled 2050 figure (1.603), and the constructed 2050 peak of ~126 GW grosses up to ~137 GW on a losses-inclusive basis against NESO's 143.6 GW. **The aggregate peakiness is much closer to right than declared.** What is genuinely wrong is the *tail*: a 2024 shape has almost no heat-pump temperature signature, so the coldest, stillest, darkest days — precisely the hours where a wind-dependent system fails — are far too mild relative to the mean. The error is in the extreme hours, not the annual load factor, and stating it as a general "peak too low" caveat misdirects.

**Confidence: Medium-High.**

---

### Minor points

- **Arithmetic is clean.** `annual_scale = 2.6430732623529183` × the stated 2024 trace total of 261.8258865 TWh = 692.025000 TWh exactly; the 2035 figure checks out identically. The CCC's unrounded value is 692.0252594617826, a 0.00026 TWh difference — immaterial. Every capacity in both scenario files matches sheet 7.5.3 / 7.5.4 and Table 7.5.1, and the two storage cross-checks (21.04 + 5.71 = 26.75; 35.11 + 6.92 = 42.03) hold exactly. **I found no transcription errors.**
- **Zero unabated gas in 2050 is correct.** Sheet 7.5.3 gives 13 GW in 2045 falling to 0 in 2050, and the report confirms the phase-out. One nuance worth carrying: the CCC says the pathway "retains a reserve of unabated gas capacity into at least the 2040s", so 2050 is the first year with none — the fleet is at its most exposed in exactly the year we model, which is a point in the encoding's favour, not against it.
- **The reference file's own instruction was overridden.** `pathways-published.toml` line 562 says: "add the electrolysis load (as flexible or firm, a declared convention) before quoting adequacy/curtailment". The scenario declines, with reasoning. The reasoning is good — modelling interruptible load as firm would manufacture false shortfalls — but the override of a load-bearing warning from the data package should be visible as such, not just as a scenario convention.
- **2024 is a leap year (8,784 hours).** The CCC's 692 TWh is a 365-day total. Uniform scaling across 366 days puts mean demand 0.27% low. Trivial, internally consistent with the traces, but undeclared.
- **Hydro inside `other_generation` runs with no energy limit** — correctly named as small and pathway-favourable.
- **Solar siting.** The 2024 solar trace reflects an 18.7 GW, south-heavy GB fleet; applying it to 106.4 GW assumes the same geographic distribution at five times the scale. Minor.
- **The 1985–2024 trace packs are not used here** — this scenario is single-year 2024 only. The concern about old-fleet turbine characteristics applies to the 2024 traces regardless (Issue 1) and would apply with more force to a forty-year run.

---

## 3. What the CCC does not publish — where a critic will attack

1. **No system peak demand, in any form.** I searched the report text, the charts workbook and the full dataset. The CCC publishes "flexibility at peak" and time-shifted demand, never a peak-demand series. Every peak figure anyone quotes for CB7 2050 — ours at ~126 GW, Montford's at 200+ GW — is a construction, and neither side can appeal to the source.
2. **No loss-of-load expectation, and no adequacy result.** The report says the pathway "is designed to meet the UK Government's standards for security of supply, modelled on an hourly basis out to 2050", but the footnote (109) points to NESO's *Security and Quality of Supply Standard* — a network design standard — not to the GB reliability standard of three hours' loss of load per year. The CCC publishes no loss-of-load figure, no unserved energy, and no capacity margin. **What it does publish is the 1-in-20 design basis and Figure 7.5.5.** So the honest statement is not "the CCC never checked" — it did, hourly, to 2050, using 83 weather years (1940–2022) from a commissioned Newcastle University study — but rather that **it published the design intent and none of the results.** That distinction matters: getting it wrong in print would be the easiest thing for the CCC to rebut.
3. **The CCGT/OCGT split, the low-carbon dispatchable split, and the composition of "other generation".** Correctly quarantined already.
4. **What "low-carbon dispatchable" actually is.** The report says gas CCS *or* hydrogen and never resolves the balance — indeed the hydrogen storage range of 5–9 TWh exists precisely *because* the split is unresolved. There is no named technology, no availability assumption, no load factor other than the "20% for illustrative purposes" used in the cost table.
5. **Storage energy volumes only as rounded whole numbers** in one printed table. No machine-readable series exists. Already correctly flagged.
6. **No round-trip efficiencies, no availabilities, no forced-outage rates** for anything.
7. **The composition of the 692 TWh's excluded losses.** The CCC states figures are before losses but publishes no loss series, so the ~86 TWh has to be derived from the balance rather than read off.
8. **How the 1-in-20 adverse year was constructed** — the underlying Newcastle study is a separate publication we have not extracted, and the CCC's quarantine list already notes (§7 item 5) that the methodology report's per-technology assumptions were never pulled. Given Issue 1, that extraction is now the highest-value outstanding data task: the CCC's own load-factor assumptions are the missing piece.

---

## 4. Sources

**Primary — Climate Change Committee, *The Seventh Carbon Budget*, 26 February 2025.** All four artefacts re-downloaded this session and verified sha256-identical to `data/packs/cb7.sha256`.

- Report PDF — https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget.pdf
  - Table 7.5.1 "Key values in the Balanced Pathway for electricity supply", p.208 — demand 692 TWh; battery 35 GW / 139 GWh; medium-duration storage 7 GW / 433 GWh; low-carbon dispatchable 38 GW; levelised cost 165–194 £/MWh at an assumed 20% load factor
  - p.208, immediately under Table 7.5.1 — "The production of hydrogen from surplus generation accounts for an additional 29 TWh of electricity use in 2035 and 89 TWh in 2050"
  - pp.209–211 — the pathway elements: nuclear 11 GW; BECCS runs inflexibly; low-carbon dispatchable "gas with CCS or hydrogen-fired turbines"; batteries "up to 9 hours"; medium-duration storage "pumped hydro and other technologies … compressed and liquid air storage, flow batteries, and thermal storage"; interconnection 10 → 28 GW with correlated-weather constraints "taken into account"
  - pp.215–216, "Ensuring reliable electricity supply" — 1-in-20 adverse weather year, hourly modelling to 2050, footnote 109 = NESO Security and Quality of Supply Standard; storable fuels 149 TWh in the 2040 1-in-20 year; **"a further 21 GW of capacity … by 2050"** for the higher standard
  - Figure 7.5.5, p.216 + notes — residual demand met over three timescales; longest residual-demand period ~18 days
  - Box 7.5.1, p.217 — Newcastle University study, 1940–2022 (83 weather years) plus UKCP18; dimensioning at the 20-year return period; emissions and generation on an average-emissions weather year
  - Figures 7.5.3 notes 2/3/6, p.213 — "before losses through transmission, distribution, and storage"; "'Other' includes unabated biomass, energy from waste, hydro, and combined heat and power. Low-carbon dispatchable includes gas CCS and hydrogen. Smart demand flexibility capacity represents the flexibility at peak"; "Generation includes surplus electricity used for electrolytic hydrogen production"
  - Table 7.7.1 and pp.239–240 — 2050 hydrogen: 72 TWh electrolysis, 29 TWh methane reformation with CCS, 5–9 TWh storage; "Our modelling co-optimises electricity and hydrogen production"
- Charts and data workbook v2 — https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget-Charts-and-data-in-the-report-v2.xlsx
  - Sheet **7.5.3** — the 2050 capacity and generation mix in full (the table reproduced in Issue 1 and the 866.58 TWh balance in Issue 2)
  - Sheet **7.5.4** — annual milestone series; battery 35.11 GW and medium-duration 6.92 GW at 2050
  - Sheet **7.5.5** — interconnection 30.89% / 4.86% / 2.47% of residual demand by timescale
- Full dataset — https://www.theccc.org.uk/wp-content/uploads/2025/02/The-Seventh-Carbon-Budget-full-dataset.xlsx
  - "Economy-wide data": Balanced Pathway, **United Kingdom**, "Energy: gross demand electricity", 2050 = 692.0252594617826 TWh
  - "Sector-level data": the nine sector components; **Electricity supply = 0** (the basis for Issue 2)
  - "Variable definitions": the gross-demand definition
- Corrections log — https://www.theccc.org.uk/wp-content/uploads/2025/02/Seventh-Carbon-Budget-and-devolved-carbon-budgets-corrections-log.pdf — read in full; nothing touches the capacity, storage or demand rows used here. The repo's existing assessment of this file is correct.

**Repo files read (no edits made).** `scenarios/ccc-cb7-bp-2050.toml`, `scenarios/ccc-cb7-bp-2035.toml`, `scenarios/fes2025-ee-2035.toml` (conventions 1–8), `data/reference/pathways-published.toml`, `data/packs/cb7.sha256`, `docs/notes/stage7-pathways-data-report.md`, `docs/notes/d3-embedded-convention.md`, `docs/notes/era5-cf-2024-report.md`, `grid-adequacy/tests/acceptance_stage7_pathways.rs`, `grid-adequacy/src/dispatch.rs` (`MERIT_ORDER`), `grid-core/src/scenario.rs` (`Reliability`), `docs/06-conventions.md`.

Scratch files are in `/private/tmp/ccc/` only. Nothing in the repo was modified, no commits, no vault writes.
