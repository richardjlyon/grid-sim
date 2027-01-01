# Work order — "Merchant vs CfD revenue with wind speed" binned twin-curve figure

**Status:** scoped, not started
**Owner (proposed):** figure/data-engineer track (Python plot over a committed run)
**Downstream use:** empirical answer to the CfD "merry-go-round" argument
(ukenergythoughts, AR7 essay); candidate figure for book ch. 18/19
cannibalisation material.

---

## 1. Origin and claim being answered

An industry commentary argues that a *merchant* (unsubsidised) wind developer
has no viable business case in a CfD-dominated market, illustrated with a
stylised twin-curve sketch, "Market vs CfD Revenue with Wind Speed":

- **Merchant revenue** = `power(v) × market_price(v)` — humped: it rises through
  moderate wind, then **collapses toward zero at high wind** because the CfD
  fleet bids in at ~£0 and floods the market.
- **CfD revenue** = `strike × power(v)` — monotone, rising to a **plateau** at
  rated power, because the price term is a fixed constant.

The sketch has unlabelled axes and is not empirical. The author explicitly
concedes it "lacks the % of time at each wind speed." This figure replaces the
sketch with a version grounded in the 2024 reference run, and supplies exactly
the occupancy weighting the author says is missing.

## 2. Deliverable

A single PNG, `figures/cfd-merchant-vs-cfd-revenue.png`, plus its build script,
reproducing the right-hand ("revenue") panel of the sketch from real dispatch:

- **x-axis:** national wind capacity factor (0–1), binned — the honest proxy for
  the sketch's "wind speed". (Rationale in §5.)
- **two curves:** merchant revenue and CfD revenue per bin (see §4 for the exact
  arithmetic).
- **occupancy layer:** a background histogram / secondary axis showing the number
  (or %) of half-hours in each bin — the author's missing "% of time".
- **footer caption:** engine git hash, scenario hash, data-pack checksum,
  transcribed from the committed run's metadata header (docs/06).

**Companion (optional, near-free):** the left ("power & price") panel — mean
delivered wind power and mean SMP per bin — from the same binned table. Build it
only if asked; the twin-curve revenue panel is the required deliverable.

## 3. Inputs (all already exist — no engine code)

- **Scenario:** `scenarios/gb-2024-reference.toml` (the same run the pinned
  capture-wedge regression uses, `grid-cli/tests/regression_capture_wedge_2024.rs`).
- **Run outputs** from `grid-cli run --scenario scenarios/gb-2024-reference.toml`:
  - `prices.csv` — `utc_start, smp_gbp_per_mwh, price_setter` per half-hour.
  - `dispatch.csv` — per-half-hour power columns incl. combined delivered wind
    (offshore + onshore, D3 total-wind convention; `run.rs::total_wind_delivered`).
- **Wind capacity** for the CF denominator: read from the scenario
  (offshore 14.7 GW + onshore; implementer reads the exact onshore figure from
  `scenarios/gb-2024-reference.toml`).
- **CfD strike price:** a single documented constant (a **decision** — see §6).

The run **must** be produced from a **clean, committed engine hash** (determinism
rule, CLAUDE.md). Tree is currently clean at `stage-7-validated-39-g85fbced`; if
other work lands first, re-run at whatever clean commit is current and update the
footer. Do not build the published figure from a dirty tree.

## 4. Method (binning arithmetic)

Join `prices.csv` and `dispatch.csv` on the half-hourly index (17,520 periods for
2024). For each period *t*:

- `cf_t = wind_delivered_t / wind_capacity` (national capacity factor, delivered
  basis — see §5 on why delivered).
- `smp_t` from `prices.csv`.

Bin *t* by `cf_t` into fixed-width bins over [0, 1] (start with 20 bins of width
0.05; the implementer may switch to deciles if the top bins are too sparse — note
whichever is used). Per bin *b*:

- `n_b` = period count (→ the occupancy layer).
- `merchant_revenue_b` = mean over `t ∈ b` of `(wind_delivered_t × smp_t)`
  — average realised £ per half-hour. This is capture-consistent: summed and
  divided by summed power it reproduces the merchant *capture price*.
- `cfd_revenue_b` = `strike × mean(wind_delivered_t over t ∈ b)`.

Plot `merchant_revenue_b` and `cfd_revenue_b` against the bin-centre CF.

**Numeric sanity gate (required):** the merchant capture price implied by the
binned table —
`Σ_t (wind_delivered_t × smp_t) / Σ_t wind_delivered_t` — must reconcile (within
rounding) with `capture_price_delivered` from the tested pricing machinery
(`grid-adequacy::pricing`, field on the run's priced series) on the **same run**.
This is how a Python-side plot stays honest without its own regression test: the
one number that could be quoted is cross-checked against tested code.

## 5. Modelling choices, stated not hidden

- **CF as the wind-speed axis, not a cube curve.** The simulator ingests realised
  capacity factors (ERA5-derived, `scripts/era5-cf`), which already embed the
  turbine power curve *and* the geographic smoothing of the national fleet. The
  x-axis is therefore national CF, **not** a single turbine's local wind speed,
  and the figure must **not** be dressed up as the sketch's single-turbine cube
  law. This is a strength (realised distribution, not an assumed one), but the
  caption must say what the axis is.
- **Delivered basis.** Use delivered wind (post-curtailment) for both curves:
  curtailed MWh are not sold and earn nothing, which is the merchant's actual
  revenue. Matches `capture_price_delivered`.
- **£0 price floor (conservative).** grid-core SMP convention floors surplus
  periods at £0 — no negative prices. The essay invokes negative prices at high
  wind, so this figure **understates** the merchant's problem: the merchant curve
  bottoms at £0, not below. State this in the caption.
- **Perfect wind correlation.** Binning the merchant farm by national CF treats it
  as perfectly correlated with the CfD fleet — which is the author's own
  assumption ("their own development will also lack wind"). Faithful to the
  argument; partial correlation is a future extension (§7).

## 6. Open decision (for Richard, do not pick silently)

**Which CfD strike price sets the CfD curve's height?** Options: (a) a
representative AR-round strike in 2024 real terms (cite the round and the
deflator); (b) the run's own baseload/reference price; (c) a round value chosen
for illustration, labelled as such. Recommendation: (a) with an explicit citation
in the caption, because the whole point is the gap between a real strike and the
realised merchant capture price. The curve's *shape* is strike-independent; only
its height moves, so this does not block building the machinery — parameterise the
strike in the script and set the default once decided.

## 7. Non-goals

- No new engine code; no CLI subcommand. Python plot over committed run CSVs,
  matching the `scripts/geothermal-continuum/plot.py` pattern.
- No negative-price modelling, no partial-correlation merchant model, no
  LCOE/cost calculation (the sketch's third panel is out of scope).
- No new published *number* beyond the capture price already cross-checked in §4.
  If prose later quotes a figure from this work, it must come from the tested
  pricing machinery, not the plot script — and then this figure graduates to a
  pinned Rust binning test (the heavier design deferred here).

## 8. Acceptance

1. `figures/cfd-merchant-vs-cfd-revenue.png` builds from a committed reference
   run via a script under `scripts/` (dataviz palette; follow the `dataviz`
   skill). → verify: script runs clean, PNG produced.
2. Merchant curve is humped and returns toward £0 at high CF; CfD curve rises and
   plateaus. → verify: visual + the underlying binned CSV.
3. Occupancy layer present (n or % of half-hours per bin). → verify: visual.
4. Footer carries engine hash + scenario hash + data-pack checksum from the run's
   metadata header. → verify: read the footer against the run's header.
5. Capture-price reconciliation (§4) holds within rounding. → verify: print both
   numbers in the script's stdout / a comment; they match.
6. Caption documents the three caveats in §5 (CF axis meaning, £0 floor
   conservatism, perfect-correlation assumption). → verify: read the caption.
7. A REGISTRY row (figure id, data source, build method, scenario + hashes,
   figure type) is added wherever the figure registry lives. → verify: row present.

## 9. Standing discipline (verbatim, per CLAUDE.md)

> **Private communications never enter the repo** (policy: Richard, 2026-07-07).
> No correspondent names in private-communication context, no email addresses, no
> message quotes, no unpublished business facts — in ANY committed file or commit
> message: work orders, run reports, reviews, code comments, test strings, the
> ledger. Refer to people as "an industry correspondent (identity on file)";
> attribute private-communication data with anonymous citation keys (e.g. [PC26])
> until written consent to name. The repo may be open-sourced; history preserves
> amendments, so redaction-after-commit is not containment. The amendment-record
> discipline protects technical records only. Repeat this rule verbatim in every
> subagent work order.

The source essay is public (a Substack post); cite it by URL, not as a private
communication.
