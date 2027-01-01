# Storage diagnostics — the baseline, 2026-07-26

The reference state of every committed scenario's storage, against which the
remaining `montford-2010-replication` changes are watched landing.

```sh
cargo run --release -p grid-adequacy --example storage_baseline
```

**Provenance, stated precisely.** Engine at the `storage-diagnostics` commit plus
the four defect fixes found by independent review (below). Data packs as
symlinked from the main checkout, **including the de-calibrated physical
capacity-factor traces** — this baseline is NOT taken before other changes moved
numbers, and an earlier version of this note wrongly claimed it was. The CCC
scenarios here run on `cf-physical`, so their unserved-energy figures are already
downstream of `future-fleet-cf-decalibration`.

**Corrected after review, 2026-07-26.** Four defects were found in the first
version of these diagnostics and are fixed; the numbers below are post-fix and
differ from the first issue of this note.

- A store that never moved could be reported as `Binding`, because it scores a
  state-of-charge-limited period whenever it sits at an empty floor while demand
  goes unserved. Throughput is now tested first.
- `horizon_bounded` keyed on the FIRST occurrence of the minimum, so any store
  bottoming out more than once — every binding store does, at zero — had its
  first minimum early and the flag never fired. It fired **zero** times across
  the whole of the first baseline. It now tests the final state of charge, and
  fires 22 times.
- Residual demand netted off exogenous supply as well as variable renewables,
  contradicting the source definition it quoted — and, worse, netting a
  pumped-storage trace off the denominator of a measurement of storage's own
  share. It is now variable renewables only.
- This note claimed several stores were flagged `initial_state_dominates`. None
  was, and none is now. The claim was contradicted by the harness output printed
  beneath it.

---

## What the baseline says

### 1. The figures that prompted the change are confirmed

CCC CB7 Balanced Pathway 2050:

| Store | Rating | Energy | Full-equivalent cycles/yr | Discharged |
|---|---:|---:|---:|---:|
| pumped hydro (CCC "medium-duration") | 6.92 GW | 433 GWh | **7.25** | 3.139 TWh |
| battery | 35.11 GW | 139 GWh | **14.47** | 2.011 TWh |

The audit found roughly 8 and roughly 15 on the pre-de-calibration traces; with
the physical traces the fleet does slightly less work, because there is more wind
and fewer deficits to cover. A real GB grid battery fleet cycles on the order of
a couple of hundred times a year.

### 2. Twenty-one stores across the committed set are INERT

Twenty-one store instances neither charged nor discharged at all over their whole
horizon — several across forty years. **No storage claim can rest on any of those
runs.** They include both stores of the pinned 2024 reference scenario and every
store of the 2-, 3-, 5- and 8-zone 2024 variants bar one.

This is not a defect in those scenarios: 2024 GB, as modelled, has essentially no
system surplus, so the stores are never called. It is a defect in what could
previously be *said* about them — the runs looked identical, in every number
reported, to runs whose storage was ample.

### 3. Six more worked but were never short

Six instances moved energy and never ran out — so the run establishes that they
coped with what it threw at them, and nothing about where their limit is. All
four Royal Society hydrogen stores are in this class: they discharge 1,627–3,047
TWh across forty years and still bottom out at 42–76% full. That is a real
finding and a different claim from "the storage was adequate".

Separating those two cases is why the verdict is three-way rather than a boolean.

### 4. Twenty-two stores are still falling when the run ends

The corrected `horizon_bounded` flag fires on **22 of the 43 store instances**:
their lowest state of charge is where the run stopped. For those, the run has not
shown that the store coped — it has shown that we stopped watching. Every
Royal Society hydrogen store is in this group, over a forty-year horizon.

Nothing is flagged `initial_state_dominates`: no committed store is deep enough,
relative to its horizon and rating, for its starting state to dominate on that
test. The starting state is still a live question — every scenario in the set
defaults to a full store and not one declares a value — but this particular flag
does not detect it, and the first issue of this note wrongly said it did.

### 5. Storage does far less work than the CCC's own figures imply

Storage's share of residual demand, binned the CCC's way — its Figure 7.5.5
construction, our measurement, corrected definition:

| Residual-demand event length | Ours, CCC 2050 | CCC published (2040, 1-in-20) |
|---|---:|---:|
| up to one day | 0.80% | 16.68% |
| up to one week | 3.50% | 18.91% |
| over a week | 1.39% | 14.39% |

**The basis is not like for like** and must travel with these numbers: the
published figures are for 2040 not 2050, on a 1-in-20 adverse weather year rather
than an ordinary one, and they bundle grid storage together with smart demand
flexibility (32.55 GW at peak), which our scenarios exclude entirely. Our figure
is storage alone and should come in lower for that reason before any other.

**Two caveats that were not in the first issue of this note, and that materially
weaken the comparison.**

The event definition severs on a single half-hour of surplus, with no gap
tolerance. Independent review measured the consequence: the longest 2050 event is
13.75 days at zero tolerance against the CCC's stated ~18 days, and a 4–6 hour
tolerance reproduces the CCC's figure. The over-a-week bin is highly sensitive to
that unchosen parameter. **A tolerance should be chosen once, repo-wide, before
any of these shares is quoted.**

And the comparison may not survive `flexibility-convention`. If our demand shape
is declared already-post-flexibility, the correct comparator is the CCC's bundled
share minus the flexibility contribution — which the CCC does not publish. The
first issue of this note asserted that a five-to-fifteen-fold gap "is not a basis
difference". That assertion is withdrawn pending the flexibility question.

### 6. Every store in the set starts full, and none of it was chosen

Every scenario defaults its initial state of charge to a full store. Not one
declares a value. For the deep stores that is a large adequacy-favourable
assumption presented as a default.

---

## The three named follow-on questions

**Should the full-initial-state default stand?** Every committed scenario takes
the default, and 22 stores end their run at their lowest point — so for half the
set the run neither starts nor ends in a state anyone chose. A burn-in year, or
an initial state solved for periodicity, would change published storage numbers.

**Does a foresighted storage policy change the answer?** Unrun, and cheap to
answer: the LP path exists, the diagnostics apply to its output unchanged. Note
the binding count is an upper bound under a foresight policy, which travels in
the output as `binding_basis`.

**Should multi-year runs carry storage state across year boundaries?** The
ordinary engine does. Per-year batch mode does not, and now says so.

## Open questions this baseline does not settle

**Should an untested store in a published-pathway scenario fail a test?** The
baseline argues both ways: a rule would fire on CCC 2035's pumped store, but also
on all four Royal Society scenarios, where the never-short verdict is itself the
finding. Any such test must key on the three-way verdict, and probably only on
`Inert`.

**What gap tolerance defines a residual-demand event?** Open, and load-bearing
(see §5). Zero is the current behaviour and is almost certainly wrong.

**Is the band decomposition validated?** No. The identity asserted in the first
issue — that the four bands sum back to the state-of-charge trajectory — is a
tautology: `decompose` returns differences that telescope by construction. It
checks the arithmetic, not the band cut. A fixture with a superposed
24 h + 10 d + annual signal and expected per-band depths would close it. The task
that claimed to close this is reopened.

## Two gaps this exposed, unrelated to storage

**The CCC 2050 scenario cannot be run through `grid-cli run` at all.** Pricing
refuses any period with unserved energy and no SRMC-bearing technology to bound
the price, and that scenario has both, so the command errors out before writing
any output. It has only ever been exercised through the library. This is why the
baseline is produced by an example. It also means **no provenance-stamped
artefact can currently be produced for the headline scenario**, which every
output convention in `docs/06-conventions.md` assumes.

**Residual-demand binning is near-degenerate on a thermal-dominated system.** In
the 2024 scenarios, variable renewables rarely exceed demand, so residual demand
is positive almost continuously and the whole year collapses into a handful of
events (2024 reference: one event up to a day, four over a week, 171 TWh). That
is arithmetically correct and analytically useless. The metric is meaningful for
the pathway scenarios and should not be quoted for the 2024 family.

---

## The baseline

Verbatim harness output.

```text
## ccc-cb7-bp-2035.toml
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        5.71 GW /    312.0 GWh     1.12 cycles/yr  discharged    0.349 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 111.01 GWh (period 16695), max 312.00 GWh; full while curtailing in 5877 periods
      initial SoC 312.00 GWh (defaulted to full)
      realised depth 200.99 GWh (64.42% of capacity); by band diurnal 38.16 / synoptic 200.99 / seasonal 46.66 / inter-annual 4.21 GWh
    battery            21.04 GW /     54.0 GWh     1.14 cycles/yr  discharged    0.062 TWh
      state of charge limited discharge in 8 periods
      SoC min 0.00 GWh (period 16645), max 54.00 GWh; full while curtailing in 5989 periods
      initial SoC 54.00 GWh (defaulted to full)
      realised depth 54.00 GWh (100.00% of capacity); by band diurnal 42.18 / synoptic 54.00 / seasonal 10.56 / inter-annual 0.60 GWh
    residual demand up_to_one_day   149 events,    13.441 TWh, storage met   0.000%
    residual demand up_to_one_week   63 events,    86.050 TWh, storage met   0.390%
    residual demand over_a_week       2 events,    19.399 TWh, storage met   0.388%

## ccc-cb7-bp-2050.toml
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        6.92 GW /    433.0 GWh     7.25 cycles/yr  discharged    3.139 TWh
      state of charge limited discharge in 241 periods
      SoC min 0.00 GWh (period 14806), max 433.00 GWh; full while curtailing in 5452 periods
      initial SoC 433.00 GWh (defaulted to full)
      realised depth 433.00 GWh (100.00% of capacity); by band diurnal 55.07 / synoptic 455.50 / seasonal 435.48 / inter-annual 40.67 GWh
    battery            35.11 GW /    139.0 GWh    14.47 cycles/yr  discharged    2.011 TWh
      state of charge limited discharge in 527 periods
      SoC min 0.00 GWh (period 322), max 139.00 GWh; full while curtailing in 6128 periods
      initial SoC 139.00 GWh (defaulted to full)
      realised depth 139.00 GWh (100.00% of capacity); by band diurnal 111.53 / synoptic 211.05 / seasonal 147.03 / inter-annual 13.87 GWh
    residual demand up_to_one_day   151 events,    19.253 TWh, storage met   0.797%
    residual demand up_to_one_week   65 events,   137.173 TWh, storage met   3.500%
    residual demand over_a_week       1 events,    14.040 TWh, storage met   1.392%

## cp2030-3zone-2024wire.toml
  zone NSCO
    horizon 40.00 calendar years, 701280 periods
    pumped_hydro        0.74 GW /     13.4 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 13.40 GWh (period 0), max 13.40 GWh; full while curtailing in 535180 periods
      initial SoC 13.40 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             1.77 GW /      3.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 3.47 GWh (period 0), max 3.47 GWh; full while curtailing in 535180 periods
      initial SoC 3.47 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone SSCO
    horizon 40.00 calendar years, 701280 periods
    battery             1.86 GW /      3.6 GWh     0.49 cycles/yr  discharged    0.072 TWh
      state of charge limited discharge in 274 periods
      SoC min 0.00 GWh (period 883), max 3.64 GWh; full while curtailing in 306891 periods
      initial SoC 3.64 GWh (defaulted to full)
      realised depth 3.64 GWh (100.00% of capacity); by band diurnal 3.33 / synoptic 4.98 / seasonal 3.35 / inter-annual 0.24 GWh
  zone RGB
    horizon 40.00 calendar years, 701280 periods
    pumped_hydro        2.09 GW /     10.5 GWh     0.59 cycles/yr  discharged    0.247 TWh
      state of charge limited discharge in 293 periods
      SoC min 0.00 GWh (period 887), max 10.50 GWh; full while curtailing in 239494 periods
      initial SoC 10.50 GWh (defaulted to full)
      realised depth 10.50 GWh (100.00% of capacity); by band diurnal 8.51 / synoptic 15.61 / seasonal 10.52 / inter-annual 0.55 GWh
    battery            21.36 GW /     41.8 GWh     0.18 cycles/yr  discharged    0.305 TWh
      state of charge limited discharge in 41 periods
      SoC min 0.00 GWh (period 281360), max 41.75 GWh; full while curtailing in 239551 periods
      initial SoC 41.75 GWh (defaulted to full)
      realised depth 41.75 GWh (100.00% of capacity); by band diurnal 22.12 / synoptic 41.76 / seasonal 41.15 / inter-annual 1.70 GWh

## cp2030-3zone-plannedwire.toml
  zone NSCO
    horizon 40.00 calendar years, 701280 periods
    pumped_hydro        0.74 GW /     13.4 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 13.40 GWh (period 0), max 13.40 GWh; full while curtailing in 531914 periods
      initial SoC 13.40 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             1.77 GW /      3.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 3.47 GWh (period 0), max 3.47 GWh; full while curtailing in 531914 periods
      initial SoC 3.47 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone SSCO
    horizon 40.00 calendar years, 701280 periods
    battery             1.86 GW /      3.6 GWh     0.45 cycles/yr  discharged    0.066 TWh
      state of charge limited discharge in 262 periods
      SoC min 0.00 GWh (period 883), max 3.64 GWh; full while curtailing in 263897 periods
      initial SoC 3.64 GWh (defaulted to full)
      realised depth 3.64 GWh (100.00% of capacity); by band diurnal 3.33 / synoptic 5.00 / seasonal 3.70 / inter-annual 0.24 GWh
  zone RGB
    horizon 40.00 calendar years, 701280 periods
    pumped_hydro        2.09 GW /     10.5 GWh     0.56 cycles/yr  discharged    0.236 TWh
      state of charge limited discharge in 268 periods
      SoC min 0.00 GWh (period 891), max 10.50 GWh; full while curtailing in 263439 periods
      initial SoC 10.50 GWh (defaulted to full)
      realised depth 10.50 GWh (100.00% of capacity); by band diurnal 8.61 / synoptic 15.37 / seasonal 10.53 / inter-annual 0.55 GWh
    battery            21.36 GW /     41.8 GWh     0.16 cycles/yr  discharged    0.270 TWh
      state of charge limited discharge in 37 periods
      SoC min 0.00 GWh (period 281360), max 41.75 GWh; full while curtailing in 263483 periods
      initial SoC 41.75 GWh (defaulted to full)
      realised depth 41.75 GWh (100.00% of capacity); by band diurnal 20.66 / synoptic 38.94 / seasonal 38.07 / inter-annual 1.56 GWh

## cp2030-gb-copperplate.toml
    horizon 40.00 calendar years, 701280 periods
    pumped_hydro        2.83 GW /     23.9 GWh     0.41 cycles/yr  discharged    0.396 TWh
      state of charge limited discharge in 158 periods
      SoC min 0.00 GWh (period 896), max 23.90 GWh; full while curtailing in 315154 periods
      initial SoC 23.90 GWh (defaulted to full)
      realised depth 23.90 GWh (100.00% of capacity); by band diurnal 16.37 / synoptic 31.69 / seasonal 21.73 / inter-annual 1.09 GWh
    battery            25.00 GW /     48.9 GWh     0.08 cycles/yr  discharged    0.158 TWh
      state of charge limited discharge in 73 periods
      SoC min 0.00 GWh (period 281265), max 48.86 GWh; full while curtailing in 315353 periods
      initial SoC 48.86 GWh (defaulted to full)
      realised depth 48.86 GWh (100.00% of capacity); by band diurnal 36.87 / synoptic 44.83 / seasonal 39.28 / inter-annual 1.53 GWh
    residual demand up_to_one_day  5116 events,   303.010 TWh, storage met   0.000%
    residual demand up_to_one_week 2126 events,  2035.938 TWh, storage met   0.019%
    residual demand over_a_week     188 events,   860.303 TWh, storage met   0.019%

## fes2025-ee-2035.toml
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        8.58 GW /     89.4 GWh    12.47 cycles/yr  discharged    1.115 TWh
      state of charge limited discharge in 453 periods
      SoC min 0.00 GWh (period 320), max 89.40 GWh; full while curtailing in 4839 periods
      initial SoC 89.40 GWh (defaulted to full)
      realised depth 89.40 GWh (100.00% of capacity); by band diurnal 51.41 / synoptic 135.97 / seasonal 95.70 / inter-annual 9.29 GWh
    battery            32.60 GW /     45.9 GWh     8.86 cycles/yr  discharged    0.407 TWh
      state of charge limited discharge in 416 periods
      SoC min 0.00 GWh (period 326), max 45.95 GWh; full while curtailing in 4938 periods
      initial SoC 45.95 GWh (defaulted to full)
      realised depth 45.95 GWh (100.00% of capacity); by band diurnal 37.56 / synoptic 70.44 / seasonal 49.86 / inter-annual 4.12 GWh
    residual demand up_to_one_day   120 events,    10.206 TWh, storage met   0.459%
    residual demand up_to_one_week   61 events,    84.742 TWh, storage met   1.548%
    residual demand over_a_week       6 events,    40.670 TWh, storage met   0.404%

## fes2025-ee-2050.toml
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro       16.58 GW /    223.4 GWh     4.88 cycles/yr  discharged    1.090 TWh
      state of charge limited discharge in 178 periods
      SoC min 0.00 GWh (period 563), max 223.40 GWh; full while curtailing in 2532 periods
      initial SoC 223.40 GWh (defaulted to full)
      realised depth 223.40 GWh (100.00% of capacity); by band diurnal 104.35 / synoptic 290.67 / seasonal 230.91 / inter-annual 18.92 GWh
    battery            40.44 GW /     60.3 GWh     2.93 cycles/yr  discharged    0.176 TWh
      state of charge limited discharge in 155 periods
      SoC min 0.00 GWh (period 790), max 60.26 GWh; full while curtailing in 2589 periods
      initial SoC 60.26 GWh (defaulted to full)
      realised depth 60.26 GWh (100.00% of capacity); by band diurnal 49.24 / synoptic 72.14 / seasonal 61.09 / inter-annual 4.15 GWh
    residual demand up_to_one_day    97 events,    12.830 TWh, storage met   0.000%
    residual demand up_to_one_week   49 events,   135.217 TWh, storage met   0.553%
    residual demand over_a_week      11 events,   155.425 TWh, storage met   0.333%

## gb-2024-2zone.toml
  zone SCO
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        0.74 GW /     13.4 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 13.40 GWh (period 0), max 13.40 GWh; full while curtailing in 2454 periods
      initial SoC 13.40 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             0.68 GW /      1.0 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 0.96 GWh (period 0), max 0.96 GWh; full while curtailing in 2454 periods
      initial SoC 0.96 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone RGB
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        2.09 GW /     10.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 10.50 GWh (period 0), max 10.50 GWh; full while curtailing in 0 periods
      initial SoC 10.50 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             4.02 GW /      5.6 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 5.64 GWh (period 0), max 5.64 GWh; full while curtailing in 0 periods
      initial SoC 5.64 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh

## gb-2024-3zone.toml
  zone NSCO
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        0.74 GW /     13.4 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 13.40 GWh (period 0), max 13.40 GWh; full while curtailing in 8708 periods
      initial SoC 13.40 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             0.33 GW /      0.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 0.47 GWh (period 0), max 0.47 GWh; full while curtailing in 8708 periods
      initial SoC 0.47 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone SSCO
    horizon 1.00 calendar years, 17568 periods
    battery             0.35 GW /      0.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 0.49 GWh (period 7446), max 0.49 GWh; full while curtailing in 221 periods
      initial SoC 0.49 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone RGB
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        2.09 GW /     10.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 10.50 GWh (period 0), max 10.50 GWh; full while curtailing in 0 periods
      initial SoC 10.50 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             4.02 GW /      5.6 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 5.64 GWh (period 0), max 5.64 GWh; full while curtailing in 0 periods
      initial SoC 5.64 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh

## gb-2024-5zone.toml
  zone GB
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        2.80 GW /     24.0 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 24.00 GWh (period 0), max 24.00 GWh; full while curtailing in 23 periods
      initial SoC 24.00 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             4.70 GW /      6.6 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 6.60 GWh (period 0), max 6.60 GWh; full while curtailing in 23 periods
      initial SoC 6.60 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone FR
    (no stores)
  zone CONT-NW
    (no stores)
  zone NO2
    (no stores)
  zone DK1
    (no stores)
  zone IE-SEM
    (no stores)

## gb-2024-8zone.toml
  zone NSCO
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        0.74 GW /     13.4 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 13.40 GWh (period 0), max 13.40 GWh; full while curtailing in 9440 periods
      initial SoC 13.40 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             0.33 GW /      0.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 0.47 GWh (period 0), max 0.47 GWh; full while curtailing in 9440 periods
      initial SoC 0.47 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone SSCO
    horizon 1.00 calendar years, 17568 periods
    battery             0.35 GW /      0.5 GWh     1.88 cycles/yr  discharged    0.001 TWh
      state of charge limited discharge in 6 periods
      SoC min 0.00 GWh (period 551), max 0.49 GWh; full while curtailing in 175 periods
      initial SoC 0.49 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.49 GWh (100.00% of capacity); by band diurnal 0.46 / synoptic 0.45 / seasonal 0.58 / inter-annual 0.13 GWh
  zone RGB
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        2.09 GW /     10.5 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 10.50 GWh (period 0), max 10.50 GWh; full while curtailing in 11 periods
      initial SoC 10.50 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             4.02 GW /      5.6 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 5.64 GWh (period 0), max 5.64 GWh; full while curtailing in 11 periods
      initial SoC 5.64 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
  zone FR
    (no stores)
  zone CONT-NW
    (no stores)
  zone NO2
    (no stores)
  zone DK1
    (no stores)
  zone IE-SEM
    (no stores)

## gb-2024-benign-battery.toml
    horizon 1.00 calendar years, 17568 periods
    battery             3.00 GW /     36.0 GWh     0.53 cycles/yr  discharged    0.019 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 16.50 GWh (period 16646), max 36.00 GWh; full while curtailing in 5695 periods
      initial SoC 36.00 GWh (defaulted to full)
      realised depth 19.50 GWh (54.16% of capacity); by band diurnal 13.89 / synoptic 19.50 / seasonal 3.74 / inter-annual 0.15 GWh
    residual demand up_to_one_day   100 events,     5.595 TWh, storage met   0.000%
    residual demand up_to_one_week   61 events,    46.859 TWh, storage met   0.041%
    residual demand over_a_week       6 events,    23.132 TWh, storage met   0.000%

## gb-2024-reference.toml
    horizon 1.00 calendar years, 17568 periods
    pumped_hydro        2.80 GW /     24.0 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 24.00 GWh (period 0), max 24.00 GWh; full while curtailing in 2 periods
      initial SoC 24.00 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    battery             4.70 GW /      6.6 GWh     0.00 cycles/yr  discharged    0.000 TWh
      INERT — the store neither charged nor discharged; no storage claim can rest on this run
      SoC min 6.60 GWh (period 0), max 6.60 GWh; full while curtailing in 2 periods
      initial SoC 6.60 GWh (defaulted to full)
      FLAG: minimum at the horizon end — bounded by the run, not the physics
      realised depth 0.00 GWh (0.00% of capacity); by band diurnal 0.00 / synoptic 0.00 / seasonal 0.00 / inter-annual 0.00 GWh
    residual demand up_to_one_day     1 events,     0.048 TWh, storage met   0.000%
    residual demand up_to_one_week    0 events,     0.000 TWh, storage met   0.000%
    residual demand over_a_week       4 events,   171.089 TWh, storage met   0.000%

## royal-society-37y-heated.toml
    horizon 40.00 calendar years, 701280 periods
    hydrogen          100.00 GW / 100000.0 GWh     0.60 cycles/yr  discharged 2414.824 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 58383.65 GWh (period 211889), max 100000.00 GWh; full while curtailing in 299931 periods
      initial SoC 100000.00 GWh (defaulted to full)
      realised depth 41616.35 GWh (41.62% of capacity); by band diurnal 820.36 / synoptic 11479.55 / seasonal 39972.50 / inter-annual 7348.18 GWh
    residual demand up_to_one_day  6236 events,  1179.463 TWh, storage met 100.000%
    residual demand up_to_one_week  615 events,  1149.479 TWh, storage met  99.984%
    residual demand over_a_week       7 events,    86.086 TWh, storage met  99.977%

## royal-society-37y-lean.toml
    horizon 40.00 calendar years, 701280 periods
    hydrogen          100.00 GW / 100000.0 GWh     0.76 cycles/yr  discharged 3046.860 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 41589.74 GWh (period 461295), max 100000.00 GWh; full while curtailing in 106324 periods
      initial SoC 100000.00 GWh (defaulted to full)
      realised depth 58410.26 GWh (58.41% of capacity); by band diurnal 747.07 / synoptic 9896.97 / seasonal 55105.24 / inter-annual 35120.46 GWh
    residual demand up_to_one_day  6559 events,  1095.214 TWh, storage met 100.000%
    residual demand up_to_one_week 1187 events,  1765.316 TWh, storage met 100.000%
    residual demand over_a_week      20 events,   186.330 TWh, storage met 100.000%

## royal-society-37y-mid.toml
    horizon 40.00 calendar years, 701280 periods
    hydrogen          100.00 GW / 100000.0 GWh     0.55 cycles/yr  discharged 2183.662 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 71677.39 GWh (period 211874), max 100000.00 GWh; full while curtailing in 279293 periods
      initial SoC 100000.00 GWh (defaulted to full)
      realised depth 28322.61 GWh (28.32% of capacity); by band diurnal 703.53 / synoptic 9481.07 / seasonal 26617.11 / inter-annual 4254.89 GWh
    residual demand up_to_one_day  6553 events,  1082.949 TWh, storage met 100.000%
    residual demand up_to_one_week  707 events,  1036.531 TWh, storage met 100.000%
    residual demand over_a_week       7 events,    64.182 TWh, storage met 100.000%

## royal-society-37y.toml
    horizon 40.00 calendar years, 701280 periods
    hydrogen          100.00 GW / 100000.0 GWh     0.41 cycles/yr  discharged 1627.025 TWh
      NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never limited it, so this run does not establish where its limit is (how much it moved is the cycle count's question, not this one)
      SoC min 76136.87 GWh (period 86740), max 100000.00 GWh; full while curtailing in 385422 periods
      initial SoC 100000.00 GWh (defaulted to full)
      realised depth 23863.13 GWh (23.86% of capacity); by band diurnal 700.78 / synoptic 9471.97 / seasonal 20834.92 / inter-annual 2316.88 GWh
    residual demand up_to_one_day  6044 events,   947.329 TWh, storage met 100.000%
    residual demand up_to_one_week  445 events,   661.051 TWh, storage met 100.000%
    residual demand over_a_week       2 events,    18.645 TWh, storage met 100.000%
```
