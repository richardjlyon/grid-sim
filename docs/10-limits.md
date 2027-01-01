# What Grid Sim does not do

This is the one page of the model's limits. Other pages point here and do not
repeat it. Read it before quoting any figure.

The first ten limits come from the second hostile review (20 December 2026).
Richard ruled that they are limits of the model and not faults to fix in that
round. Each says what the model does not do, which way that pushes the figures,
and which figures are therefore not offered. Where a guard in the code enforces
it, the guard is named.

What we say, and how each sentence fares when the contested choices are made
another way, is on the claims page, `docs/11-claims.md`. What the model does not
do is here. The third review's 30 findings are each placed below, in the section
"The third review".

## The guard

A price, a capture price, a cost stack or a cost per MWh is offered only for a
scenario whose content is listed in `data/reference/price-checked-scenarios.toml`.
Today that is `GB-2024-reference`, the one file whose prices have been checked
against 2024 outturn (`grid-adequacy/tests/acceptance_stage2_2024.rs`). For any other file
the command line and the library refuse, and say that no check against outturn
exists for this file. A pathway run writes its dispatch and carries no price and
no cost. The arithmetic stays in the library under names ending `_unvalidated`,
for its own tests, and a test checks that no command reaches those names.

How the guard knows a file. It goes by the digest of the scenario's content (the
SHA-256 of the parsed file, so comments and layout do not count and every number
does), not by its name. A copy of the 2024 file with one number changed, or a
pathway file renamed to the listed name, is refused. The list is compiled into
the program: a list placed beside a run changes nothing. To list a changed file
on purpose, run its check, put its new digest in the list and build again.

What the guard does not do. It cannot tell whether a changed file would still
pass its check: any change to the listed file, even one that leaves its prices
as good as before, takes its price away until the list is updated. No command
offers a cost stack or a cost per MWh at all; the cost arithmetic is
unvalidated arithmetic kept for the library's own tests, and no cost figure has
been compared with a published one. The library's multi-zone wind sweeps still work out prices without the
proof, for the tests of curtailment that use them, and no command offers those
prices for a file that is not listed. The PyPSA export reads each technology's
marginal cost from the price inputs to build its merit order; it offers no
price. The 3-zone 2024 file is not on the list: its check is of border flows,
not of prices, so the zonal wind sweep is refused for it. A pathway run gives no
emissions total either, because emissions are worked out with the prices.

## How stores are run (third review, R3-C2)

Added 21 December 2026. Richard ruled that this limit is fenced now and built after
the release.

**What it does not do.** There is no rule the engine has both cycles daily and holds
energy back for a shortage. A real operator does both: stores charge when power is
cheap or in surplus, discharge when it is dear, and keep some back when a shortage
is likely. The engine has three store rules and each does only part of that.

- `rule_based`: a store charges only from surplus and discharges only after the
  whole fuel-burning stack has run out. It never cycles for the sake of it. A store
  that has emptied refills only from surplus.
- `top_up`: the same, and a store also charges from spare plant. It is kept as full
  as the half-hour allows, and it still never cycles.
- `cycling`: a store discharges ahead of the fuel-burning plant, whenever there is
  anything to discharge. It has room for every surplus, and it may be empty when a
  shortage comes. It does not look ahead.

**Which way each rule pushes.**

| Rule | Energy not served | Wind thrown away |
|---|---|---|
| `rule_based` | too high, because a store that has emptied cannot refill without a surplus | too high, because stores sit full and take no surplus |
| `top_up` | too low, because stores are kept as full as they can be, which is the best case for a shortage | too high, because stores sit full and take no surplus |
| `cycling` | too high, because stores are emptied before the shortage | too low, because stores always have room |

The right answer is between the rules, and which way it leans is not known. The
three can differ by a large factor on the same file, so no figure is quoted under
one rule alone.

**What is shown.** Every run that is not the recorded year (the 2024 reference file)
shows the three rules side by side: energy not served, wind thrown away and store
output under each, with the scenario's own rule marked. The table is on unless it is
turned off with `--no-store-rule-table`, which tests and tools that do not need it
use for speed. On a multi-zone file each figure is the sum over every zone.
The three Clean Power 2030 files name `cycling` as their own rule, the rule their
wind-thrown-away figures already use. Their study page leads with those figures and
keeps the stores-idle figures as rows.

**Not offered.** Any figure for energy not served, wind thrown away, fuel burnt or
store output under one store rule alone, as if it were the answer. The rule that
cycles daily and also holds back for a shortage is built after the release.

## Flows between zones (third review, R3-C3)

Added 21 December 2026. Richard ruled that this limit is fenced now and built after
the release.

**What it does not do.** The default rule settles the borders between zones one at
a time, in an order taken from the order the zones are listed in the file. On a
network with a loop (two zones joined by more than one route) the flows then depend
on that order, which is not physics. The third review reversed the zone list of the
eight-zone file: the B6 flow went from 11.5 to 5.8 TWh a year on identical inputs.
The rule that settles every border at once (`flow_signal = "joint"`) does not
depend on the order, and it refuses a network with a loop.

**Which way it pushes.** Not known. The flows, the imports and the wind thrown away
by the network can each be too high or too low on a looped network, and by how
much depends on how the file happens to be written.

**Which networks are refused flows.** A run on a network with a loop, settled by a
rule that goes one border at a time (the default), prints no flow, no import and no
constrained-wind figure. It says they are not offered and names this page. The
dispatch files are still written, with a note at the top; no file of flows is
written; the summary carries a fingerprint of the flows so that a test can tell the
arithmetic has not moved. The only committed file with a loop is
`scenarios/gb-2024-8zone.toml`. The loop test is the one the joint rule uses, so
the two cannot disagree. Energy not served is not printed for such a run either, as
it moves with the flows. The store-rule table is left out of it for the same reason.

**The others are held to a reversal test.** For every committed multi-zone file
that is offered flows, a test lists the zones in reverse order and checks that each
link's yearly flow moves by less than 1 GWh. The test finds the files by itself, so
a new multi-zone file is covered, and it fails if it finds none. The files that
pass are the two-, three- and five-zone 2024 files and the two three-zone Clean Power
2030 files. They are held to it by the rule that settles every border at once, not
by this test alone.

**Not offered.** Flows, imports and constrained wind for any network with a loop.
The flow solve for looped networks is built after the release.

## The third review (21 December 2026): where each of its 30 findings stands

The third blind review made 30 findings, named here as it names them with R3 in
front (R3-C1 is its first critical finding). Each finding is in one place below,
and each entry says which of four things it is:

- **fixed**: the fault was mended, and the entry says in which batch of fixes;
- **fenced**: the engine does not do it yet, and the run says so; the limit has
  its own section above, and is built after the release;
- **challenge**: the model makes a choice that can be made another way, and every
  claim is run both ways. How each claim fares is on the claims page
  (`docs/11-claims.md`) and is not repeated here;
- **limit**: the model does not do it. The entry says which way that pushes the
  figures and which figures are therefore not offered.

A finding can be more than one of these, one line for each part. Each limit below
was checked against the code or the data before it was written; where the review's
words no longer hold, the entry says so. The review itself is not part of this
repository.

### R3-C1. Study pages quoted figures the model no longer gives

- **fixed.** Batch 1. The three study pages under `investigations/` now quote
  only figures equal to a pinned value or to a file in their own `expected/`
  folder, and their checksum files match. The wind subsidy page is withdrawn at
  the top, because the model no longer gives its prices.

### R3-C2. How stores are run

- **fenced.** The section "How stores are run" above. No rule both cycles daily
  and holds energy back for a shortage; the three rules are shown side by side
  and nothing is quoted under one alone. The rule that does both is built after
  the release.
- **challenge.** Every claim is also run under each of the three rules:
  `store-rule`. Where the engine refuses a rule for a figure, the claims page
  says so (`docs/11-claims.md`).

### R3-C3. Flows that change with the order zones are listed

- **fenced.** The section "Flows between zones" above. A network with a loop is
  refused flows, imports and constrained wind under any rule that settles one
  border at a time; the others are held to a reversal test. The flow solve for
  looped networks is built after the release.
- **challenge.** The claims are run with the zones in either order and under both
  flow rules: `zone-order` and `flow-rule`, on the claims page
  (`docs/11-claims.md`). Order is run only under the rule that settles every
  border at once, which does not depend on it.

### R3-C4. The stability pathway restates its inputs

- **challenge.** How much demand falls as frequency falls (`load-damping`, from
  0 to 2.5 per cent for each hertz) and which hours the grid is tested in
  (`system-condition`). The claim about the largest loss survived was made a range
  from the runs by the third review, and since 21 December 2026 it is a central
  figure with no bounds (see "The fourth review" below). The old direction, that
  the loss is always below 1,800 MW, is withdrawn: at the top damping setting the
  result is above it. See `docs/11-claims.md`.
- **limit.** The result for each year of a pathway is the response held plus the
  damping, and the same holdings are used in every year, so it hardly moves
  between 2024 and 2050 whatever the fleet does. The inertia the pathway reports
  for a later year counts hydrogen turbines, gas with capture and stores as
  spinning at the share the 2024 gas fleet spun at (0.21 in the least-inertia
  hours, 0.45 on average), with no unit commitment. **What it does not do.** It
  does not say what the fleet of a given year contributes to riding through a
  loss. **Which way it pushes.** The inertia of later years is probably too high,
  by an amount not known; the largest loss survived barely depends on it.
  **Not offered.** A largest survivable loss, by year, as a finding about the
  fleet; any count of hours below an inertia floor (see F-24).

### R3-M1. Nuclear's least output is the 2024 fleet's

- **challenge.** `nuclear-minimum`, run at 0, 0.5 and the 0.96 the files carry.
  On the claims page the wind-thrown-away claims move with it (on 2024 wires,
  53.3 to 49.7 TWh a year at 0) and the backup claims do not
  (`docs/11-claims.md`).

### R3-M2. A publisher's fleet loses a quarter of its peak demand in the model

- **challenge.** The claims about the Committee's 2050 system are run with
  vehicle charging managed or not (`vehicle-charging`), electrolysers firm or on
  surplus only (`electrolysis`), demand raised by 9% in every half-hour
  (`peak-demand-method`) and heat pumps performing worse or better in the field
  (`heat-pump-performance`). See `docs/11-claims.md`. The independent check of
  20 December 2026 (`docs/notes/independent-check.md`) records the gap to NESO's
  own peak.

### R3-M3. Clean Power 2030 trade follows Britain's own residual, and gas never broke down

- **fixed.** Batch 2, the gas part. Every dispatchable plant in the three Clean
  Power 2030 files carries NESO's availability (gas, and also nuclear and
  biomass), and a test fails for any pathway file that leaves one out.
- **challenge.** What the neighbours do when Britain has surplus
  (`trade-in-surplus`) and the plant breakdown rates of 2030-31 against those the
  2024 fleet recorded (`plant-availability-2030`). The cables' share in a
  shortage is R3-M8. See `docs/11-claims.md`.
- **limit.** The two three-zone files carry the same trade series as the
  one-zone file, worked out from the whole of Britain's residual demand. Whether
  those exports can be met from the zone behind a limited boundary is not
  tested. **Which way it pushes.** Not known. **Not offered.** The gas burnt, or
  the gas saved by the planned wires, as a figure about the wires. The share of
  wind the planned wires recover is judged on the claims page, where it does not
  move with the trade setting.

### R3-M4. The 2024 match is closure, not skill

- **fixed.** Batch 1, the citation files. `.zenodo.json` and `CITATION.cff` say
  closure checks, with yearly gas missing by up to 10% when nothing is fitted,
  and a test fails if either says "validated".
- **limit.** The half-hourly table the review asked to print beside every 2024
  figure is not printed. Its largest entries are under F-06 and F-07 (gas at zero
  in 1,074 half-hours against 9, no negative prices, a top price of £108 against
  £605). **Which way it pushes.** The 2024 run looks closer to the record than it
  is, half-hour by half-hour. **Not offered.** The 2024 gas, biomass, hydro or
  price series as a match to the record by the half-hour.

### R3-M5. The wind lift makes calm spells windier than the mean

- **challenge.** `wind-lift`: speed lifted at every site, output scaled to the
  same yearly energy, or no lift. See `docs/11-claims.md`.

### R3-M6. Stability assumptions that each lean towards survival

- **challenge.** `load-damping`, `frequency-floor` (48.8 or 49.2 Hz),
  `rate-limit` (1.0 or 0.5 hertz a second), `response-counted` (the last is
  listed and not run: the 2019 holdings contain no Dynamic Containment, so it
  counts nothing on them). See `docs/11-claims.md`.
- **limit.** The 2019 event file is built from inputs: every loss, its size and
  its time are given, and one 200 MW loss was worked out by the grid operator
  from the same frequency record. The damping is fitted to one plateau of that
  event. **What it does not do.** The event is a check that the swing arithmetic
  reproduces what it is given, not a prediction. **Which way it pushes.** Not
  known; the claims page shows the spread of the damping. **Not offered.** The
  2019 event as proof that the model predicts a loss of infeed.

### R3-M7. Counts the page says are not offered were printed

- **fixed.** Batch 1. `stability inertia` prints and writes no count of hours
  below an inertia floor, and says the count is not offered (F-24).

### R3-M8. The fleet at the standard is firmer than its inputs

- **challenge.** What the cables deliver in a shortage (`cables`, from none to
  0.8063 of their rating, against 0.6159 in the files). See `docs/11-claims.md`.
- **limit.** In the measure that counts unit breakdowns, stores never break down:
  only the fuel-burning plant gets a table of outages, and the stores, about 42 GW
  on the Committee's 2050 file, are always there. **Which way it pushes.** Hours
  short are counted too low, so the fleet at the standard is too small.
  **Not offered.** A fleet at the standard as one that allows for store faults.
- **limit.** The measure gives no sampling interval. Three hours short a year over
  forty years is a few hundred half-hours, usually a handful of separate events,
  and the answer is given to the nearest gigawatt (the one-gigawatt step) with no
  interval round it. **Which way it pushes.** Neither way; the figures are less
  certain than their precision looks. **Not offered.** An interval, or a claim
  that two figures a gigawatt or two apart differ.

### R3-M9. Norway and Denmark lose load in the 2024 five-zone run

- **limit.** Checked by running `scenarios/gb-2024-5zone.toml` on the Mac Mini:
  Norway's southern zone has 0.463 TWh of energy not served and Denmark's western
  zone 0.191 TWh (the continental zone 0.001). Norway's hydro is a weekly budget
  of the observed water, spent as fast as the zone asks, so it can run dry late in
  the week; Denmark's zone has wind, solar and one cable and no plant that can be
  called on. **What it does not do.** The neighbours do not have a water value or
  enough of their own neighbours to balance. **Which way it pushes.** Not known for
  Britain's flows with these two zones, which are fitted to 2024 in any case; the
  neighbours' own balance is wrong in the weeks they run dry.
  **Not offered.** Any figure for a neighbour's energy not served; it is an
  artefact of the model, not a finding about Norway or Denmark. See also F-20.

### R3-M10. The price guard knew a file by its name

- **fixed.** Batch 1. The guard goes by the digest of the scenario's content and
  the list is built into the program (the section "The guard" above). The cost
  entry points the review found without a caller are covered by F-26.

### R3-M11. "Regenerable and pinned" is weaker than stated

- **fixed.** Batch 1, the reference files. `data/packs/reference.sha256` lists
  every file in `data/reference/`, and a run refuses a changed one.
- **limit.** The pin tooling is unchanged. A re-pin writes every moved pin under
  one reason for the item (`scripts/repin.py`, `docs/notes/pin-changes.md`), with
  the old and new values listed; while the pin log variable is set every pin
  passes, and nothing in the test run refuses it. The stale-figure check reads
  only `// was N` comments in test files. The result digest covers the written
  dispatch table; heating, prices and links have their own digests; the summary
  figures people quote are not hashed. **Which way it pushes.** A pin shows that a
  number has not moved since the last re-pin, not that it is right. **Not
  offered.** A pinned figure as evidence of correctness.

### R3-M12. The perfect-foresight bound is not available where it is cited

- **fixed.** Batch 1, the solver's verdict. A solve that does not end optimal is
  an error, not a result.
- **limit.** The solve over a whole horizon is refused above 2.5 million
  variables (`LP_VARIABLE_CAP`), because the solver aborted the whole program at
  3.5 million when this was measured. A forty-year case is about 700,000
  half-hours, and even one store with no fuel-burning plant takes five variables
  a half-hour, so 3.5 million: the whole-horizon form does not run it. The
  rolling form runs in windows. The first window starts full (the stores begin
  full), and the end of each window gives stored energy only a small value (the second review's fix,
  F-15; on the lean Royal Society fleet it now does no worse than the simple
  rule). **Which way it pushes.** A forty-year result from the rolling form can
  be flattered by the free full store at the start, and a foresight gap on a
  single store with no fuel-burning plant is a boundary convention, not a
  finding. **Not offered.** A perfect-foresight bound for the forty-year case.

### R3-M13. Rebuilt demand years had artefact minima

- **fixed.** Batch 2. The weekday difference is dropped on the days copied by
  date between 24 December and 2 January; every rebuilt year's lowest half-hour
  is held to within 10% of the lowest recorded one; the held-out error is given
  without taking each year's mean away, beside the error on the ten highest days.
- **challenge.** The coldest days can still run low, so the claims are also run
  with every half-hour raised by 9% (`peak-demand-method`). See
  `docs/11-claims.md`.

### R3-M14. The hydrogen store has one rating, 100 GW each way

- **challenge.** Round-trip efficiency, 0.35, 0.40 and 0.45 (`store-efficiency`).
  The separate ratings, with electrolysers at 58 to 89 GW (`store-power`), are
  listed and not run, because the file format has one rating for both. See
  `docs/11-claims.md`.
- **limit.** The Royal Society store sizes are for 100 GW of electrolysers and
  100 GW of turbines. **Which way it pushes.** A store with smaller electrolysers
  would need to be larger. The third review found no size that serves all demand
  at 80 GW or 60 GW on the files of its day. The fourth review, re-running the
  store rule outside the engine on the current files, found a size at each
  electrolyser rating from 89 down to 58 GW, as the reviewer's figures: 43.1 TWh
  at 89 GW, 43.3 at 80, 43.8 at 70 and 45.4 at 58, against 42.9 at 100 GW.
  We have not run it. **Not offered.** A store size at any other rating, or a
  comparison with the Royal Society's own cases.

### R3-m1. Weather traces

- **limit.** The wind files are hourly weather. Each half-hour between two hours
  is the average of its neighbours, so the half-hourly wind is joined by straight
  lines (`scripts/era5-cf/derive_cf.py`). Each technology has one calibration
  factor, taken from 2024's energy and used in all forty years. Solar has no
  panel-tilt model, and in 2024's derived series it is low in winter months
  (January 11% low, October 17% low, November 7% low) and high in late spring
  (May 9% and June 6% high). **Which way it pushes.** Ramps and short dips are
  too gentle. Winter solar is too low, so winter shortage is too high. Hourly
  energy changes little. **Not offered.** Ramps, reserve, response speed, or a
  winter month's solar output as a finding. See also `docs/notes/limitations.md`.

### R3-m2. Construction interest

- **fixed.** Batch 2. The build length used is the stated `build_years`, and a
  file whose phasing list disagrees is refused. The review's two other points
  (a cost in 2019 to 2023 money in a 2024 stack, and variable running cost in the
  stack but not in the price recipe) were not part of the fix. No cost per MWh is
  offered (F-26), so no figure rests on them.

### R3-m3. Rounding dust

- **fixed.** Batch 2. No output file carries negative energy not served, and a
  half-hour counts as short only above the 1 kW threshold.

### R3-m4. Iteration caps

- **limit.** Two walks stop at a fixed count and say nothing if they run out. The
  border walk in `flow.rs` stops after 96 passes and keeps the flow it has (from
  the 65th pass a recovery rule makes it finish, and walks that ended earlier are
  unchanged). The sweeps that settle every border at once stop after 500
  rounds per half-hour, or earlier when a round moves less than a millionth of a
  gigawatt. The loss search in the stability code keeps halving until it is within
  its tolerance; a file with a tolerance of zero or less is refused, but a caller
  of the library can set it to zero. **Which way it pushes.** Not known. **Not offered.** A statement that every
  half-hour reached its flow solution; the run does not count the caps it hits.

### R3-m5. What "curtailment" counts

- **limit.** The engine's curtailment is pooled surplus: what is left when
  everything that must be taken (wind, solar, nuclear held at its least output,
  and any import or export series fixed in advance) exceeds demand and what the
  stores can take. It is not attributed to wind or to anything else. So it
  includes nuclear held at its floor and frozen imports that keep coming in a
  surplus, and it is not renewable curtailment alone. **Which way it pushes.**
  Wind thrown away is too high by that part. On the claims page, nuclear's least
  output at 0 instead of 0.96 takes 3.6 TWh a year off the 2024-wires figure (53.3
  to 49.7); freezing the neighbours' trade at the fitted series moves it by 0.3, and
  neighbours that take none of the surplus put it up by 29. **Not offered.** The
  figure as wind alone: it is not wind alone. Where this page and the claims page say "wind thrown away" they mean
  this pooled figure.

### R3-m6. Pumped storage appears twice in the 2024 files

- **limit.** The 2024 files carry pumped storage twice: once as the observed
  series of what it did, and once as a store the engine can run. They are
  harmless only while the store does nothing, which the rule that discharges after
  the fuel-burning plant guarantees on 2024 data. The three-zone file's header
  warns of it. **Which way it pushes.** Any run that makes the store act, the
  `cycling` rule or the optimiser, counts pumped storage twice, so its storage
  help is too high. The side-by-side table on the 2-, 3- and 5-zone 2024 files
  runs `cycling`, so its `cycling` row carries that. **Not offered.** A `cycling`
  or optimiser figure for a 2024 file.

### R3-m7. What a green test run shows

- **limit.** A passing run shows that numbers have not moved. Of 1,658 pinned
  values in `grid-adequacy/tests/pins.toml`, nearly all are the model's own output
  at the last re-pin. About 30 comparisons with outturn or with a publisher's own
  tables are skipped because the model misses them, each kept with its miss in the
  skip text; `tools/test.sh` prints the list on every run. **Which way it
  pushes.** A green run reads as agreement it does not show. **Not offered.** A
  green suite as evidence that the model matches a publisher or the record.

### R3-m8. Code structure

- **limit.** The function that runs a multi-zone case is about 800 lines and holds
  three flow rules. The optimiser builds its own copy of the rule engine, and the
  two are kept in step by comments, not by a shared piece of code. The lock file
  lists 266 crates, including a web client, a plotting library and a spreadsheet
  reader in the same program as the engine. **Which way it pushes.** No figure
  directly; a change to one engine may not reach the other. **Not offered.** The
  optimiser's figures as a check on the rule engine for a feature one of them
  lacks.

### R3-m9. Clocks

- **limit.** The heat profile is laid out by half-hour of the UTC day, because its
  source does not say which clock it used and the file reads it as Greenwich time
  (`data/reference/heat-daily-profile.toml`). Vehicle charging is laid out on the
  UK clock. In summer time the two are an hour apart if the heat profile was
  really on the UK clock. **Which way it pushes.** Not measured; the evening heat
  peak could sit an hour late in summer-time months, which are months of little
  heat. The winter peaks the claims rest on are not affected. **Not offered.** The
  hour of day of a summer heat or charging peak.

### R3-m10. A changed tree was marked citable

- **fixed.** Batch 1. A build from a changed tree is stamped not citable and says
  so. The result digest is covered under R3-M11.

### R3-n1. Stale headers

- **fixed.** Batch 1. The 2024 scenario header quotes no result digest, and the
  FES pathway file says oil, waste and hydrogen plant are synchronous at 4.0
  seconds, as the code does.

### R3-n2. Small things

- **fixed.** Batch 2, the `-0.000` in the summary. The `unreachable!` in the
  command line's top level was left: the two commands it names are handled before
  it. The F-21 comparison on this page, 11.0 TWh, was the thermal constraint
  volume of every plant and not wind; it now gives the 8.3 to 10.5 TWh of wind
  curtailed from the reference file.

## The fourth review (21 December 2026): what it found that this page had not said

The fourth blind review was asked to break the thirteen claims, using only the
repository as published. It broke eleven. Every claim written as a range broke,
most by one unit, and the one direction it attacked, that the Committee's 2050
system needs more backup than it publishes, stood. What was done: the ranges are
dropped. Eleven claims are now central figures, each with the assumptions in its
sentence and a table of what moves it, and no bounds (see `docs/11-claims.md`).
There is no fifth blind review. Each entry below was checked against the code or
the scenario file before it was written, and says which way it pushes the
figures, or says the direction is not established where the code does not show
it. The review itself is not part of this repository.

### R4-1. Flexible demand levels gross demand and does not see wind

**What it does not do.** The flexibility code (`shift_load` in
`grid-adequacy/src/bookends.rs`) moves demand inside a block towards a level
line fixed by the demand alone. It does not look at wind or at how short supply
is in the block. **Which way it pushes.** Direction not established: a rule that
looked at supply would shift differently, and we have not run one. **Not
offered.** A figure for flexible demand that is steered by wind or by the
shortage.

### R4-2. Commercial vehicles charge on a home car profile

**What it does not do.** Vans, lorries and buses are charged on the measured
2017 home-charging profile for cars. The scenario header says 19% of the
vehicle energy has no published profile. **Which way it pushes.** Direction not
established; the header says so. This is now also a challenge,
`commercial-vehicle-charging`, run on the claims page (`docs/11-claims.md`).
**Not offered.** A vehicle charging profile for vans, lorries or buses.

### R4-3. No vehicle-to-grid

**What it does not do.** Parked vehicles never give power back to the grid. The
scenario header names this. **Which way it pushes.** Against the pathway: the
backup and unserved figures are higher than they would be if cars could give
power back in a calm spell, by an amount we have not run. **Not offered.** Any
figure for a system with vehicle-to-grid.

### R4-4. Non-residential heat does not follow the weather

**What it does not do.** Heat for shops, offices and public buildings stays in
the part of demand that is the 2024 shape repeated, so it does not rise in a
cold spell. **Which way it pushes.** In favour of the pathway: the cold-year
peak and the backup and unserved figures are too low. The scenario header says
the missing heat is at least 20 TWh a year and plausibly 40 to 60. **Not
offered.** A cold-year peak that counts non-residential heat.

### R4-5. The Committee's 2050 system is one zone with no wires inside it

**What it does not do.** The Committee's 2050 file has a single zone, so power
moves anywhere in it at no limit. **Which way it pushes.** In favour of the
pathway for the shortage figures: a limit on a wire inside the system could only
add shortage, never remove it. The size of that is not known. **Not offered.**
Any figure about where in Britain the shortage falls, or about wires inside the
Committee's system.

### R4-6. A warmed 2050 climate's heat demand is run on the 1985 to 2024 record

**What it does not do.** The Committee's 2050 heat demand is for a warmer
climate. It is put on the weather of 1985 to 2024, which is colder. **Which way
it pushes.** Against the pathway, slightly: the scenario header says heat is
overstated. The header lists other heat biases, and some push the other way
(see R4-4). **Not offered.** A heat demand for a warmed climate worked on a
warmed weather record.

### R4-7. Clean Power 2030 demand has none of NESO's 2030 demand flexibility

**What it does not do.** Clean Power 2030 demand is each zone's 2024 shape,
scaled to NESO's yearly energy (315.162 TWh). None of NESO's 2030 demand
flexibility is in it, so the claim that 2030 demand is NESO's own is true of the
energy and not of the shape. **Which way it pushes.** Flexible demand takes up
surplus, so the thrown-away figures here are probably too high. We have not run
it, and the direction on the share recovered is not established. **Not
offered.** A thrown-away figure with NESO's flexibility in it.

### R4-8. 4 to 6 GW of long-duration storage is left out of the Clean Power 2030 files

**What it does not do.** The files carry the 2024 pumped hydro unchanged. The
4 to 6 GW of long-duration storage in the published plan is one total that
cannot be split into types, so none is in. **Which way it pushes.** Up: the
thrown-away figures are too high (convention 3 of the file header). **Not
offered.** A thrown-away figure with the plan's long-duration storage.

### R4-9. NESO's 3.65 GW of electrolysers are left out of the Clean Power 2030 files

**What it does not do.** The files leave out the 3.65 GW of electrolysers NESO
plans, and the engine cannot yet run electrolysers on a file with several
zones: the multi-zone path refuses an electrolysis load. **Which way it pushes.**
Up: electrolysers run on surplus, so the thrown-away figures are too high, by up
to the 14.9 TWh a year they would use. The claim sentences now say so. The
reviewer's runs of this are on the claims page as the reviewer's. **Not
offered.** A thrown-away figure with the electrolysers in; the engine change is
built after the release.

### R4-10. A corner is not always the extreme, and a share is not bounded by its corners

**What it does not do.** The claims page runs each claim at two corners, taking
for each challenge the setting that moved the figure most when set alone. Where
two settings tie, the as-built one is taken (`corner_picks` in
`grid-adequacy/tests/claims_common/mod.rs`), so a corner is not always the
lowest or highest case. And a share, which is a ratio of two differences, does
not move steadily with each setting, so its corners do not bound it: the review
found combinations of listed settings outside them. **Which way it pushes.**
Both ways, by amounts not known. This is why the corners are shown as cases run,
under the names "highest case run" and "lowest case run", and not as bounds.
**Not offered.** A bound on any figure.

### R4-11. Flexibility windows are fixed blocks counted from the first half-hour

**What it does not do.** The flexibility code cuts the record into fixed blocks
from its first half-hour, and a block's start is arbitrary. The window lengths
are a challenge, and so are three later starts (`flexibility-window`, on the
claims page). **Which way it pushes.** Direction not established by us; the
reviewer's runs with later starts moved some figures a little. **Not offered.** A figure
for blocks that start at any other time than the three that are run.

### R4-12. The heat-pump challenge does not recalibrate the heat

**What it does not do.** `heat-pump-performance` changes the performance factor
and leaves the heat quantum as it was, so the yearly demand moves with the
factor. It does not recalibrate the heat, so it is not a case of a different
heat pump on the same heat. **Which way it pushes.** A better factor lowers yearly demand and a worse one raises it, so
the challenge moves the backup both for the factor and for the demand. Our own
run agrees with the reviewer's to the digits the reviewer printed, but the three
yearly figures are not pinned, so none is quoted here. **Not offered.** The
effect of a heat-pump factor on the same yearly heat.

### R4-13. Backup under the cycling store rule is not run by us

**What it does not do.** The engine refuses a backup figure under the cycling
store rule, as the section "How stores are run" and R3-C2 say. The reviewer ran
it in a copy of the engine with the refusal lifted, and the reviewer's figures
are on the claims page as the reviewer's, and in the sentences of the two backup
claims as the reviewer's. **Which way it pushes.** Up: a store emptied on a
small deficit is not there for the shortage. **Not offered.** Any backup figure
of ours under that rule.

### R4-14. The store's unit

**What it does not do.** The engine splits the round trip evenly between
filling and emptying, so a Royal Society store size is counted in a unit that is
neither hydrogen nor electricity delivered. The challenge `store-unit` lists the
hydrogen count and it is not run, because the engine has no separate legs.
**Which way it pushes.** Up for a store counted as hydrogen: the reviewer found
a larger figure, which is the reviewer's and is on the claims page. **Not
offered.** A store size in hydrogen, or in delivered electricity.

## The ten limits of the second review

### F-06. No unit commitment

**What it does not do.** Plant is dispatched up to its capacity with no minimum
stable output, no start-up, no ramp limits and no must-run for system services.
In 2024 the model has gas at zero in 1,074 half-hours. The record has 9.

**Which way it pushes.** Gas is too low when demand left over is low. Wind
thrown away is too small, and the cause of negative prices is missing. It also
creates a tail of low-inertia hours that the real system does not have (F-24).

**Not offered.** The number of half-hours with gas off, and the lower end of the
gas duration curve, as a prediction. Yearly gas energy still matches 2024 for
other reasons. The guard does not apply: these are dispatch figures, so the
limit is stated beside them.

### F-07. The £0 price is an artefact

**What it does not do.** The model sets the price to £0 while a part-loaded
plant that takes the price (nuclear, biomass, hydro, coal) is the last one used,
even when Britain is importing. It has no negative prices and no scarcity
prices. The record has 495 half-hours below zero and a top price of £605. The
model's top is £108.

**Which way it pushes.** The £0 is the only source of price spread below the gas
cost, so it makes the whole modelled wind capture discount. It pulls the 2024
mean from £79.16 to £74.54.

**Not offered.** Any price for a file that is not on the list. For the 2024
reference file, prices are checked for their monthly average level only. Price
shape and tails are not offered.

### F-08. The price checks cannot fail for the alternatives that matter

**What it does not do.** A constant price of £79.16 passes the median-price
check. The monthly check sits 0.0005 above a one-line sum from the gas price.
Like for like, the wind capture check misses by 0.066 against a tolerance of
0.05.

**Which way it pushes.** The 2024 cannibalisation of wind is understated by about
£5 a megawatt hour.

**Not offered.** A capture price for any file not on the list. For the 2024
file, a capture price is a result of this model's own conventions and not a
checked figure.

### F-09. Wind-sweep prices belong to the conventions

**What it does not do.** The sweep holds imports at their 2024 values and
leaves storage idle. At 60 GW of wind it gives a mean price of £37.14 with 54%
of hours at exactly £0. The two capture bases differ by 25% (0.535 and 0.670).

**Which way it pushes.** Any wind-wedge figure beyond the calibrated point is
not a forecast. It cannot be read as a direction either.

**Not offered.** A price from the sweep away from the scenario's own wind
capacity. The sweep gives hours with gas off, which is a dispatch quantity, at
every capacity. The zonal sweep, whose every column is a price, is refused for
any file not on the list.

### F-26. The cost stack

**What it does not do.** Unserved energy is not priced. Constraint costs, the
network, biomass fuel, imports and the plant serving 11% to 16% of pathway
demand (carbon capture gas, biomass with capture, hydrogen turbines) are left
out. The gas and carbon price paths and the battery depth of discharge and cycle
life are read and not used. The nuclear build cost is the 2016 estimate,
£5,820 per kW, against £11,875 per kW observed on the same file. Every cost
stack prints these.

**Which way it pushes.** Costs are too low for plant left out, and the nuclear
cost is low. No cost per MWh from this model can be compared across pathways.

**Not offered.** A cost stack, a decomposition or a cost per MWh for any file not
on the list. The library entry points need proof that the file is listed.
Pinned pathway costs remain as checks of the arithmetic only.

### F-18. The B6 boundary is not predicted

**What it does not do.** The B6 validation is given NESO's observed 2024 limit
as an input. Flow correlation with outturn is 0.711 with that limit and 0.748
with a flat 4.1 GW. The model flows north in 25.6% of half-hours against 8.2%
observed.

**Which way it pushes.** The model cannot say what B6 will do in another year,
because the limit must be known in advance. Its flows are probably too northward.

**Not offered.** A forecast of boundary flows or of how often a boundary binds
for any year but 2024. The B4 result is a known failure of the same kind.

### F-20. The neighbours are fitted to 2024

**What it does not do.** Each neighbouring zone is balanced with a constant
demand adjustment that includes the observed 2024 flow to Britain. Take that
term out and Britain's net imports are 26.6 TWh against 33.3 TWh. Flows follow a
fixed order of plant, not price.

**Which way it pushes.** Yearly imports are put in by the fit. For another year
or another fleet, imports are not a result.

**Not offered.** Imports and exports from the multi-zone model as a prediction
for any other year or fleet.

### F-21. Constraint volume and cost

**What it does not do.** The model reproduces 0.08 to 2.7 TWh of constrained
wind in 2024 against 8.3 to 10.5 TWh of wind curtailed in published secondary
figures. The 11.0 TWh and £1.48bn of NESO's constraint record are for every
plant and not wind alone, so they are not set beside it. The constraint cost line is
a named zero.

**Which way it pushes.** Wind thrown away by the network is too small, and
constraint costs are left out.

**Not offered.** Any statement about constraint payments, or the cost of
constraints.

### F-24. Hours of low inertia

**What it does not do.** The low-inertia tail is mostly the F-06 gas-at-zero
effect. The only check is a median ratio within 25%. Plausible changes to the
settings move the hours below 102 GVA·s from 7.5 to 2,381 and still pass it.
Demand's share of the inertia is 30% to 39%, against 20% in the source file.

**Which way it pushes.** Hours of low inertia are too many, but by how much is
not known.

**Not offered.** Counts of hours below NESO's inertia floors. The stability
output gives the largest survivable loss at three frequency floors (48.8, 49.2
and 49.5 Hz). It also says, for every row, whether the rate-of-change limit of
1 Hz a second binds. It binds in no row of the committed pathway files: the loss
that would hit that limit is always larger than the largest loss survived at
48.8 Hz.

### F-29. Small wind farms inside the demand record

**What it does not do.** "Underlying demand" carries a term from NESO's estimate
of embedded wind. Across eight years demand falls by 0.38 to 0.67 GW for each
GW of estimated embedded wind, where a fall of 1 is expected.

**Which way it pushes.** The effect cancels in 2024 and contaminates years drawn
from other weather. It is why 23 January is the most common peak date.

**Not offered.** Peak dates, and peaks of demand, read from the tiled years as
findings about the weather.

## The measure "at the GB standard, counting unit breakdowns"

These are the limits of the hours-short measure with breakdowns
(`openspec/changes/reliability-with-breakdowns`, independently reviewed). Each is
given one way round: whether the model's count of hours short is too low or too
high, and so whether its fleet at the standard is too small or too large.

- **No reserve.** Count too low, fleet too small. With 1.8 GW of reserve the
  central figure is 88 GW against 86 GW.
- **Winter factors and no planned maintenance.** Count too low, fleet too small.
- **Breakdowns independent.** No common causes (a cold snap, a shared fuel
  supply). For a fleet with carbon capture, the shared carbon dioxide network is
  the case to name. Count too low, fleet too small.
- **Today's gas factor for plant not yet built.** Probably count too low, fleet
  probably too small.
- **Two states only.** A unit is all there or all gone. Real units are often
  partly there. Count too high, fleet too large.
- **Flexible demand does not respond to a breakdown.** Count too high, fleet too
  large.
- **Fuel is unlimited.** Count too low, fleet too small.
- **The legal loss of load starts before a power cut.**
  The Electricity Capacity Regulations 2014 (regulation 6) count emergency
  actions by the operator. The model counts energy not served. Count too low, fleet too small.
- **Imports in the "every advantage" case are firm and never break down.** Count
  too low, fleet too small. It matters most for the 67 GW figure.
- **Unit sizes are partly assumed.** Larger units need more plant.
- **The one-gigawatt step.** The requirement is found with the one-gigawatt step, so it is only as fine as 1 GW.
- **Nuclear's minimum output is held at its average.** It matters only in
  half-hours of surplus, through how much the stores can charge.
- **The store treatment.** A breakdown is held through the whole run. On two
  made-up systems, one under each store rule, this was shown to err towards a
  count that is too high, by 0.04 to 0.8 hours an event. It is not shown on the
  real fleets.

## Limits recorded in the other fixes of this round

- **Digests measured on one platform.** The pinned digests are measured on Apple
  silicon under macOS. That they are equal on another platform is not proven. A
  build with no Git says its engine version is unknown, and its result cannot
  be cited.
- **Demand scatter is 2024's.** The day-to-day scatter of demand around the
  temperature fit is 2024's own, used in every year.
- **A 2050 fleet is drawn at today's eighteen wind sites.** Solar has no
  panel-tilt model.
- **Planned wires carry 2024's outages.** The new Scottish wires are given the
  same outages, in proportion, as today's.
- **The single-year store figure is misleading either way.** A year taken alone
  can be far below the forty-year store figure or above it. On the lean Royal
  Society fleet the worst single year (2010, 56,224 GWh) is above the
  forty-year figure (42,944 GWh), and 39 of the forty years are below it. No
  single year stands in for the record.
- **The two-store check is a scan and not a proof.** A file with two stores is
  scanned at a stated number of sizes. Passing the scan does not prove that more
  unserved energy never appears between them. The perfect-foresight search is
  not scanned.
- **The frequency model follows an event for 120 seconds.** A loss counts as
  survived if frequency stays above the floor for that long. At high inertia the
  fall is slower, so the largest survivable loss is up to about 1% high.
- **Gas efficiency.** The 2024 gas station efficiency is 48.93%. The government
  has since revised it to 48.56%. It was not adopted, so gas emissions and the
  fuel part of the gas price are about 0.76% low. It is a known revision to take
  up after this release.
- **Coal efficiency has a range.** The published 2024 figure is 41.51%. In 2019
  to 2023 it ran from 32% to 36%. Coal adds 1.11 Mt at the published figure and
  would add 1.33 Mt at 2023's 34.64%.
- **Two pins count differently.** The pin `ccc2050_40y.heated.half_hours_short`
  counts any half-hour with a shortfall above zero, 993.5 hours a year, about
  117 of them rounding dust. The reliability measure counts a shortfall above
  1 kW. Do not compare the two.
- **The physical wind traces read about 5 to 9% low against what the fleet
  would have made.** Against recorded wind plus the curtailed wind published
  for each year, the traces are 7.6% low in 2022, 9.2% low in 2023 and 5.0% to
  7.2% low in 2024. All are inside the 10% mark, but 2023 is close to it. The
  curtailed volumes are published secondary figures and not a wind-only record,
  and a fixed end-of-year fleet is used. A wind-only record from Elexon is
  still to be built.

## Earlier limits

The smaller limits from earlier rounds are in `docs/notes/limitations.md`.
