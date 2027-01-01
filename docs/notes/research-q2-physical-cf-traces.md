# Research question 2 — do physical (uncalibrated) capacity-factor traces exist?

## 1. Verdict in three sentences

**No physical trace files exist on disk — the pipeline computes the physical series in memory and writes only the calibrated one.** But this does not matter: the calibration is a single multiplicative number per technology with no per-period structure, it never hit its clipping limit in any of the 40 weather years, and the full-precision factors are already recorded in a shipped pack file — so the physical series is recoverable exactly, not approximately. **This is an afternoon**, and the cleanest form of it is a few minutes of local compute rather than arithmetic on the shipped product, because the ERA5 source data is still on disk.

---

## 2. The evidence

### 2a. Only calibrated traces are written

`scripts/era5-cf/derive_cf.py` separates the two steps cleanly and then discards the first:

- `derive_raw()` (line 338) — *"Cutout for `year` → the three raw half-hourly CF traces … calibration is separate"*.
- `calibrate()` (line 390) — `factor = target_annual_cf / cf_raw.mean()`, then `(cf_raw * factor).clip(0.0, 1.0)`.
- `write()` is called on `calibrated[name]` only (line 565). The raw series is never persisted.

Confirmed against the built files. Every trace directory contains one family only:

| Pack | Path | Contents |
|---|---|---|
| 2024 (Phase A) | `data/packs/2024/processed/gb_{onshore,offshore,solar}_cf_2024.{parquet,csv}` | calibrated |
| GB national, 40 years | `data/packs/cf/gb_*_cf_{1985..2024}` | calibrated |
| GB 2-zone / 3-zone | `data/packs/cf-gb2/{rgb,sco,nsco,ssco}_*` | calibrated |
| EU 7-zone | `data/packs/cf-eu/{be,de,dk1,fr,ie,nl,no2}/…` | calibrated per country, **except** where the factor fell outside the honesty band and the trace was shipped physical (e.g. `fr` offshore, `applied_factor: 1.0`) |

There is no `*_raw_*`, no `*_physical_*`, and no second column in any file — the schema is a single `cf` column plus a UTC index (`head gb_onshore_cf_2024.csv` → `utc_start,cf`).

### 2b. The calibration has no per-period structure — this is the load-bearing finding

`design.md` D3 worries that dividing out the factor "inherits any per-period structure the calibration introduced". It introduced none.

- **One scalar per technology, applied to the whole year.** `derive_cf.py:390–400`. No monthly, seasonal or diurnal term anywhere in the function.
- **The same scalars are reused verbatim for every weather year and every zone.** `derive_cf.py:105–118` (the pinned-factor decision); `derive_cf_gb2zone.py:32–38` — *"the pinned 2024 GB factors … applied to zone subsets"*, with a drift guard that aborts the run if the factors no longer reproduce.
- **The clip never bit.** The clip at 1.0 is the only thing that could make the operation non-invertible. Measured maxima over all 40 years, all 701,280 half-hours per technology (`awk` over `data/packs/cf/*.csv`):

  | Tech | Max calibrated CF, 1985–2024 | Clipped? |
  |---|---|---|
  | Onshore | 0.88586 | no |
  | Offshore | 0.76685 | no |
  | Solar | 0.61297 | no |

  This is structural, not luck: the wind power curve is capped at `PMAX × LOSSES = 0.95 × 0.90 = 0.855`, and the largest factor is onshore's 1.0395, so the ceiling is 0.889. It cannot reach 1.0. `era5_cf_report_2024.json` records `clipped_periods_at_1: 0` for all three.

- **The full-precision factors are already on disk**, in `data/packs/cf-gb2/gb2_cf_report.json` (and identically in `gb3_cf_report.json`) under `calibration_factors_applied`:

  ```
  offshore 0.897489070892334
  onshore  1.0394972562789917
  solar    0.8836961388587952
  ```

  The report note says factors "are not stored at full precision anywhere" (`derive_cf.py:108`). That was true when written and is no longer true — the zonal build wrote them out.

### 2c. Division verified against the documented physical numbers

Dividing the shipped 2024 traces by those factors reproduces the published raw annual capacity factors to four decimal places:

| Tech | Calibrated mean (measured) | ÷ factor | `era5-cf-2024-report.md` raw | Error | Δ energy, 2024 fleet |
|---|---|---|---|---|---|
| Offshore | 0.353027 | 0.3933 | 0.3933 | +0.01 % | **+5.21 TWh** |
| Onshore | 0.292715 | 0.2816 | 0.2816 | −0.00 % | **−1.41 TWh** |
| Solar | 0.084926 | 0.0961 | 0.0961 | 0.00 % | **+1.84 TWh** |

Also confirmed: the Phase A 2024 files and the Phase B `cf/` 2024 files are value-identical (means agree to six decimals), as the docstring claims.

Note the sign on onshore. **De-calibration is not uniformly favourable** — the onshore factor is *above* 1, so removing it takes onshore yield **down** by 3.8 %. Net at 2024 capacities: +5.6 TWh.

### 2d. A rebuild is cheap, because the source data never left

| Pack | On disk? | Size | Years |
|---|---|---|---|
| `era5` (GB cutout) | yes | 7.9 GB | 1985–2024, complete |
| `era5-eu` | yes | 48 GB | 1985–2024, complete |

Only `fetch_era5.py` touches the network (`scripts/era5-cf/README.md:43–44`); `derive_cf.py` is purely local. The 240 output files of the 40-year GB build were all written inside a 52-second window on 2 July, so the derivation step for GB is minutes, not hours. The expensive part — the ~80-minute 2024 fetch and the ~50-minute 1985–2023 fetch (README lines 121, 140) — is already paid.

**Caveat on where to run it:** the packs are not in this worktree. Any rebuild must run in the main checkout, `/Users/rjl/Code/research-grid-sim`.

---

## 3. The recovery route I recommend

**Rebuild, don't divide — and use division as the test.**

Add a `--physical` flag to `derive_cf.py` that runs `derive_raw()` and writes its output, skipping `calibrate()` entirely, into a new `cf-physical` family. Then assert, as the red-green test, that the rebuilt physical trace equals the shipped calibrated trace divided by the pinned factor, to float tolerance.

Why this rather than plain division:

- It costs minutes, because the cutouts are local. The "clean rebuild vs arithmetic on a finished product" trade-off in `design.md` D3 does not actually exist here — you can have the clean route for the price of the dirty one.
- It removes the objection entirely rather than declaring it. The physical trace becomes something the pipeline *emits*, with its own provenance, not something reverse-engineered from a shipped artefact.
- The division identity then does useful work as a check: if the two routes ever disagree, either the cutout or the method has drifted, which is exactly what the existing pinned-factor guard is for.

**Its limitations, stated:**

1. The physical trace is only "physical" relative to this model. It carries the same approximate spatial weights, the same logistic power curve, and the same `WIND_LOSSES = 0.90` assumption. It is a *pre-curtailment* trace, not a measured one.
2. It is still 2024 hardware. `turbine-spec` remains open, as `design.md` D4 requires.
3. Roughly 540 MB of new gitignored data (110 MB national + 430 MB zonal) needing its own `.sha256` manifest, per the data-pack determinism rule.
4. If a future-fleet multi-zone scenario is ever built, the EU family needs the same treatment. Its per-country factors are already recorded in `data/packs/cf-eu/eu_cf_report.json` under `calibration`, and some countries are already shipped physical.

**The alternative I am not recommending**, so the choice is visible: a per-technology scale field on the scenario schema. It writes no new data, but it bumps the scenario schema version — which collides with the three engine changes already queued to do the same. Not worth the collision for a change whose whole merit is that it is cheap and can go first.

---

## 4. The over-correction bound

**It cannot be established from what exists in the repo, and I recommend carrying it as an upper limit rather than a figure.** The upper limit is the whole factor: at most 10.25 % of offshore output and 11.7 % of solar output (5.21 TWh and 1.84 TWh respectively at 2024 capacities). The true value is well below that, for three reasons that are each documented in the repo.

**Outages are already deducted from the physical trace.** `derive_cf.py:206–208` sets `WIND_LOSSES = 0.90` with the comment *"explicit electrical + availability + wake losses (~10%, renewables.ninja-style)"*. Availability — outages — is inside the raw curve, not inside the factor. So the naive worry in the brief, that removing the factor treats outages as curtailment, is largely misplaced. What remains is the *residual*: whether the real 2024 fleet's availability losses were more or less than the modelled 10 %. That residual is unknown in both size and sign.

**Within-year capacity growth, measured where it can be measured.** From the REPD register already in the pack (`data/packs/b6/raw/repd_q1_2026.csv`), time-weighting each operational site by the fraction of 2024 it was operational:

| Tech | End-2024 operational | Time-weighted mean during 2024 | Ratio |
|---|---|---|---|
| Offshore | 14.679 GW | 14.679 GW | **1.0000** |
| Onshore | 15.077 GW | 14.661 GW | 0.9724 |
| Solar (≥1 MW) | 9.892 GW | 9.610 GW | 0.9714 |

So for onshore and solar, roughly 2.8 % of the factor is capacity growth — enough to account for a meaningful slice, and it runs in the direction the note describes.

**For offshore, the evidence points the opposite way to the note.** `era5-cf-2024-report.md` lines 88–90 attribute part of the offshore factor to *"2024 capacity grew through the year (Dogger Bank A, Moray West commissioning) while the denominator is the constant end-2024 fleet"*. But REPD classifies **both** of those as `Under Construction`, not Operational — Dogger Bank A & B (2,400 MW) and Moray West (882 MW) are outside the 14.679 GW that REPD counts as operational at end-2024, and 14.679 GW is essentially the 14.7 GW UKWED figure the calibration uses as its denominator (`scenarios/gb-2024-reference.toml:278–280`).

Those two wind farms did generate during 2024, and their output is inside the 82.61 TWh numerator. Energy in the numerator, capacity absent from the denominator, biases the calibrated capacity factor **up** and the factor **up** — the opposite sign to the caveat as written. On this reading, removing the whole factor **under**-corrects offshore rather than over-correcting it.

I cannot close this, because it turns on whether RenewableUK's UKWED 14.7 GW counts partially-energised turbines, and the UKWED source is not in the repo. **It is worth resolving before the headers are written**, since the note's stated bias direction may be wrong.

**Curtailment cannot be separated at all.** The repo already knows this and already knows the route. `docs/notes/b6-two-zone-data-report.md:283–285` records that curtailed volumes *are* computable from Elexon BOALF bid-offer acceptance data, and that this was deferred to a "v2 path". The NESO constraint-breakdown files in `data/packs/b6/raw/` give calendar-2024 constraint-management volumes by category (thermal −11.02 TWh, voltage +4.45 TWh, inertia +1.55 TWh), but these are net balancing-mechanism action volumes across all plant, in both directions — they are not wind curtailment and cannot be reduced to it without the BOALF work.

**The strongest in-repo signal that model bias, not curtailment, dominates the factor:** onshore's factor is 1.0395. The same machinery *under*-predicts onshore by 4 %, even though Scottish onshore wind is the most heavily curtailed fleet in Britain and is subject to the same outages. Correct onshore for its 2.8 % capacity growth and the model shortfall is nearer 7 %. Whatever curtailment and outages removed from observed onshore output, the physical model's own error was larger and in the opposite direction. There is no basis for assuming offshore is different in kind.

**Recommended declaration wording:** the over-correction is bounded above by the whole calibration factor, its true magnitude cannot be established without Elexon BOALF curtailment volumes, and it is judged small relative to the double-count being removed because availability losses are already netted out in the physical trace.

---

## 5. Affected scenarios

Every scenario under `scenarios/` was swept for capacity-factor trace references (`grep -oE 'data/packs/[A-Za-z0-9_./-]+' | grep -i cf`).

### Carries the defect — future fleet on delivery-calibrated traces

| Scenario | Weather years | Trace family | Offshore / onshore / solar GW | Δ energy from de-calibration |
|---|---|---|---|---|
| `ccc-cb7-bp-2035.toml` | 2024 | `packs/2024/processed` | 70.0 / 28.89 / 70.01 | **+28.8 TWh/yr** |
| `ccc-cb7-bp-2050.toml` | 2024 | `packs/2024/processed` | 125.0 / 37.41 / 106.4 | **+51.1 TWh/yr** |
| `fes2025-ee-2035.toml` | 2024 | `packs/2024/processed` | 67.5 / 38.6 / 62.1 | **+26.2 TWh/yr** |
| `fes2025-ee-2050.toml` | 2024 | `packs/2024/processed` | 96.4 / 50.7 / 100.9 | **+39.1 TWh/yr** |
| `royal-society-37y.toml` | 1985–2024 | `packs/cf` | 240 / 80 / 200 | **+96.9 TWh/yr** |
| `royal-society-37y-heated.toml` | 1985–2024 | `packs/cf` | 240 / 80 / 200 | **+96.9 TWh/yr** |
| `royal-society-37y-mid.toml` | 1985–2024 | `packs/cf` | 204 / 68 / 170 | **+82.4 TWh/yr** |
| `royal-society-37y-lean.toml` | 1985–2024 | `packs/cf` | 168 / 56 / 140 | **+67.8 TWh/yr** |
| `cp2030-gb-copperplate.toml` | 1985–2024 | `packs/cf` | 46.5 / 28.0 / 46.0 | **+18.3 TWh/yr** |
| `cp2030-3zone-2024wire.toml` | 1985–2024 | `packs/cf-gb2` | zonal split of the above | ≈ +18.3 TWh/yr |
| `cp2030-3zone-plannedwire.toml` | 1985–2024 | `packs/cf-gb2` | zonal split of the above | ≈ +18.3 TWh/yr |

**Eleven scenarios, not two.** The FES pair and all four Royal Society scenarios do carry the defect, as `design.md` D5 suspected. The three CP2030 scenarios were not on the change's list at all and carry it too.

Also affected transitively: `scenarios/sweeps/module4-storage-overbuild.toml`, which is a sweep spec rather than a scenario and takes `royal-society-37y-lean.toml` as its base (line 24). Every point on that surface moves, including the pinned storage requirements (23.9 / 28.3 / 58.4 TWh) quoted in its header.

The +51.1 TWh figure for CCC 2050 corroborates the proposal's "about 40 TWh for offshore wind alone" — my offshore-only component is +44.3 TWh.

### Does not carry the defect — 2024 validation family

`gb-2024-reference.toml`, `gb-2024-2zone.toml`, `gb-2024-3zone.toml`, `gb-2024-5zone.toml`, `gb-2024-8zone.toml`, `gb-2024-benign-battery.toml`. All are 2024 fleet on 2024 weather; delivery-calibrated traces are the correct input, per D2.

`scenarios/events/gb-2019-08-09.toml` references no capacity-factor traces (stability event scenario).

### One judgement call I am flagging rather than deciding

The exemption for the 2024 family rests on *purpose* — reproducing measured output — not on the family being free of the defect. Strictly, any scenario where the engine computes curtailment is double-counting. The reason it does not matter there is quantitative and worth putting in the change as the justification: at the 2024 fleet the engine curtails **0.14 GWh over 116 half-hours** (`docs/manual/manual.typ:1586`), i.e. essentially nothing. There is no meaningful double-count to remove. That is a stronger defence of D2 than "reproducing 2024 is the purpose", and it is checkable.

The `gb-2024-*` zonal scenarios were verified as 2024-weather-only (6–25 trace references each, all year 2024), so no counterfactual-weather variant of this question arises there.

---

**Nothing was written to the repository or the vault. Working tree unchanged.**
