# Claims, and the challenges they face

<!-- Made by `cargo test --release -p grid-adequacy --test claims_page -- --ignored regenerate_claims_page` from `claims/claims.toml`, `claims/challenges.toml` and the pins. A test fails when this page is out of step. Do not edit it by hand. -->

## What this page is

Every sentence this project publishes that carries a number or a direction is a claim, and the claims are listed in `claims/claims.toml`. Every other defensible way of making a choice that the four hostile reviews attacked is a challenge, listed in `claims/challenges.toml`. This page puts each claim beside the challenges that bear on it and the results.

There are three kinds of claim. A **direction** says which way something goes, and it holds only if it holds in every case run; it either passes or fails. A **central figure** says what the model gives on the assumptions its sentence states: it has no pass mark and no bounds, and its page entry shows what moves it. A **recorded figure** is about the recorded past or an input, and no challenge bears on it.

There are no ranges. A range drawn at the edge of the runs is broken by the next choice nobody had tried, however often it is widened. A central figure says what the model gives, on stated assumptions, and shows what moves it, and claims no more.

Each claim is run in its own case, then with each challenge set to each of its other settings, one challenge at a time. Then it is run at two corners: every challenge at the setting that gave the highest result, and every challenge at the setting that gave the lowest. **Nothing else is run: no combinations beyond the two corners and the named combinations a reviewer found.** A combination a reviewer finds joins the list under its own name and is run for the claims it names, on its own, like any other case. For a central figure the two corners are shown as the highest and lowest case run, and they are cases that were run, not bounds. A corner is not always the extreme: where two settings of a challenge tie, the as-built one is taken, and a share, which is a ratio of differences, is not bounded by its corners at all.

A direction passes only if it holds in every one of those runs. A direction that fails is a result, not a fault: the claim is reworded or withdrawn, and the pass mark and the challenges do not move. A claim marked draft that fails is shown as failing here and does not fail the test suite. A claim marked published that fails does. A central figure fails the suite only if its own case does not reproduce its pin, or a figure printed in its sentence is not its pin rounded to the digits printed. A figure that is a reviewer's and not ours is named as the reviewer's in its sentence and is held against the figure recorded as the reviewer's.

A setting that could not be made without new arithmetic, or that the model cannot yet be set to, or that the design record forbids for that figure, is not improvised. It is listed under "Not run" with the way it would push the figure.

A corner whose every setting is as built is the own case: the page says so, and nothing further was run for it. A claim whose figure does not move one challenge at a time is also judged at the two corners of another claim, named on its entry; those are runs.

Zone order is run only under the joint rule, which settles every border at once and is order-free by construction. A network with a loop under the border-by-border rule is refused flows (see `docs/10-limits.md`), so order is not run there.

**Count.** 13 claims. Directions: 1, of which holding in every case run: 1 and failing: 0. Central figures: 11. Recorded figures: 1. Claims with at least one setting not run: 9.

## The claims at a glance

| Claim | Kind | Central figure | Lowest case run | Highest case run | Standing |
|---|---|---|---|---|---|
| ccc2050-published-fleet-short | central figure | 40 years short, out of 40 | 35 | 40 | central figure, no pass mark |
| ccc2050-backup-exceeds-published | direction | 103 and 86 GW | 61 | 177 | holds in every case run |
| ccc2050-backup-no-shortfall | central figure | 103 GW | 68 | 177 | central figure, no pass mark |
| ccc2050-backup-at-standard | central figure | 86 GW | 61 | 154 | central figure, no pass mark |
| ccc2050-unserved-on-published-fleet | central figure | 6.009 TWh a year | 1.002 | 104.437 | central figure, no pass mark |
| ccc2050-record-peak | central figure | 230.886 GW | 187.544 | 286.501 | central figure, no pass mark |
| cp2030-wind-thrown-away-2024-wires | central figure | 53.297 TWh a year | 41.333 | 95.209 | central figure, no pass mark |
| cp2030-wind-thrown-away-planned-wires | central figure | 40.99 TWh a year | 17.902 | 91.907 | central figure, no pass mark |
| cp2030-wind-thrown-away-no-internal-limits | central figure | 26.709 TWh a year | 12.923 | 82.373 | central figure, no pass mark |
| cp2030-planned-wires-recover-part | central figure | 0.463 share recovered, 0 to 1 | 0.221 | 0.93 | central figure, no pass mark |
| rs-store-size | central figure | 42.912 TWh | 19.168 | no size | central figure, no pass mark |
| gb2024-emissions | recorded figure | 28.509 Mt of CO2 | 28.509 | 28.509 | recorded figure |
| gb2050-largest-loss | central figure | 1296.997 MW | 763.55 | 1925.659 | central figure, no pass mark |

## ccc2050-published-fleet-short

> With the 38 GW of backup it publishes, the Committee's 2050 system falls short of demand in every one of the forty weather years in the central case.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: years short, out of 40.

Central figure: **40** years short, out of 40.

Figures in the sentence, and where each comes from:

- 38 GW: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 2050: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: ours, pin `claims.ccc2050-published-fleet-short.own_case` = 40

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the central case) | 40 | 0 |
| store-rule | How stores are run: top_up | 40 | 0 |
| store-rule | How stores are run: cycling | 40 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 40 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 40 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 40 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 40 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 40 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the central case) | 40 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 40 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 40 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 40 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 40 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the central case) | 40 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 40 | 0 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 40 | 0 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the central case) | 40 | 0 |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the central case) | 40 | 0 |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 40 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the central case) | 40 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 40 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 40 | 0 |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the central case) | 40 | 0 |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 40 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the central case) | 40 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 40 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the central case) | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 40 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 40 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the central case) | 40 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 40 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 40 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the central case) | 40 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 40 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 40 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the central case) | 40 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 40 | 0 |

Highest case run: every setting is as built, so this is the central case and nothing further was run. The figure is **40** years short, out of 40.

Lowest case run: every setting is as built, so this is the central case and nothing further was run. The figure is **40** years short, out of 40.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Also judged at the corners of ccc2050-unserved-on-published-fleet, because this figure does not move one challenge at a time. These are runs of this claim's own measure at those two cases.

Highest case run of that claim's corners: **40** years short, out of 40, with store-rule = cycling; nuclear-minimum = 0.0; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = a 24-hour window; commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone. Change from the central figure: 0.

Lowest case run of that claim's corners: **35** years short, out of 40, with store-rule = top_up; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = a 96-hour window; commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built). Change from the central figure: -5.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).

- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **39** years short, out of 40.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## ccc2050-backup-exceeds-published

> However the contested choices are made, the Committee's 2050 system needs more backup than the 38 GW it publishes: both for no shortfall in forty weather years and, counting unit breakdowns, at the GB standard of three expected hours short a year.

The standard here is the one counting unit breakdowns.

Status: published. This claim is a direction, which holds if the result above 38 on both measures. Measured in: GW.

### Measure: backup needed for no energy not served in forty years

Own case: **103** GW.

| Challenge | What was set | Result | Holds or covers |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the own case) | 103 | yes |
| store-rule | How stores are run: top_up | 103 | yes |
| store-rule | How stores are run: cycling | not run | not run |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 103 | yes |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 103 | yes |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the own case) | 103 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 122 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 113 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the own case) | 103 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 97 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the own case) | 103 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 105 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 108 | yes |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the own case) | 103 | yes |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 88 | yes |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 115 | yes |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the own case) | 103 | yes |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the own case) | 103 | yes |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 123 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the own case) | 103 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 111 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 94 | yes |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the own case) | 103 | yes |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 100 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the own case) | 103 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 102 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 101 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the own case) | 103 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 103 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 103 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 103 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 103 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 103 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the own case) | 103 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 93 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 95 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the own case) | 103 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 98 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 94 | yes |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the own case) | 103 | yes |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 108 | yes |

Highest corner: **177** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = 48 hours from the first half-hour of the record (as built); commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone. Result yes.

Lowest corner: **68** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = 48 hours from the first half-hour of the record (as built); commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built). Result yes.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and judged with the rest (a challenge not named takes its as-built setting).

- **committee-low-corner-top-up** (fourth review, section 3.2 (its "low corner (unserved)")): cables = 0.8063; heat-pump-performance = 0.75; store-rule = top_up; vehicle-charging = 1.0. The page's low corner as the reviewer ran it, with the stores on the top-up rule. The corner rule gives a tie to the as-built setting, and the two store rules tied one at a time, so the page's own corner kept the as-built rule. Together with the other low settings the two rules do not tie. Result **89** GW. Result yes.
- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **82** GW. Result yes.

Not run:

- store-rule, cycling. The design record's rule (ADR-6 amendment of 20 December 2026) is that no capacity figure is quoted under the cycling rule, so the engine refuses a capacity requirement under it and the setting is not run on this measure. Which way it would push: Up: a store emptied on a small deficit is not there for the shortage (third review C2). The fourth review's figures, the reviewer's and not ours: with the engine's refusal lifted in its own copy, the backup for no shortfall is 149 GW in the own case, 211 GW at the page's highest corner and 91 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it.

### Measure: backup needed at the GB standard, counting unit breakdowns, of three expected hours short a year

Own case: **86** GW.

| Challenge | What was set | Result | Holds or covers |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the own case) | 86 | yes |
| store-rule | How stores are run: top_up | 83 | yes |
| store-rule | How stores are run: cycling | not run | not run |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 86 | yes |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 86 | yes |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the own case) | 86 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 105 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 96 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the own case) | 86 | yes |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 80 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the own case) | 86 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 88 | yes |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 92 | yes |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the own case) | 86 | yes |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 80 | yes |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 99 | yes |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the own case) | 86 | yes |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the own case) | 86 | yes |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 102 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the own case) | 86 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 93 | yes |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 79 | yes |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the own case) | 86 | yes |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 84 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the own case) | 86 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 85 | yes |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 84 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the own case) | 86 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 86 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 86 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 86 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 87 | yes |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 85 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the own case) | 86 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 83 | yes |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 84 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the own case) | 86 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 84 | yes |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 82 | yes |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the own case) | 86 | yes |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 88 | yes |
| reserve | Reserve held for the largest loss, in the measure counting unit breakdowns: 0 GW, none (as built) (the own case) | 86 | yes |
| reserve | Reserve held for the largest loss, in the measure counting unit breakdowns: 1.8 GW | 88 | yes |

Highest corner: **154** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = a 24-hour window; commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone; reserve = 1.8 GW. Result yes.

Lowest corner: **61** GW, with store-rule = top_up; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = a 96-hour window; commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built); reserve = 0 GW, none (as built). Result yes.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and judged with the rest (a challenge not named takes its as-built setting).

- **committee-low-corner-top-up** (fourth review, section 3.2 (its "low corner (unserved)")): cables = 0.8063; heat-pump-performance = 0.75; store-rule = top_up; vehicle-charging = 1.0. The page's low corner as the reviewer ran it, with the stores on the top-up rule. The corner rule gives a tie to the as-built setting, and the two store rules tied one at a time, so the page's own corner kept the as-built rule. Together with the other low settings the two rules do not tie. Result **79** GW. Result yes.
- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **73** GW. Result yes.

Not run:

- store-rule, cycling. The design record's rule (ADR-6 amendment of 20 December 2026) is that no capacity figure is quoted under the cycling rule, so the engine refuses a capacity requirement under it and the setting is not run on this measure. Which way it would push: Up: a store emptied on a small deficit is not there for the shortage (third review C2). The fourth review's figures, the reviewer's and not ours: with the engine's refusal lifted in its own copy, the fleet at the standard is 111 GW in the own case, 174 GW at the page's highest corner and 83 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it.

**Verdict: passes.** Every result met the pass mark.

## ccc2050-backup-no-shortfall

> For no shortfall in any of the forty weather years, the Committee's 2050 system needs 103 GW of backup in the central case, against the 38 GW it publishes. In the central case stores are kept for shortages. With stores discharging ahead of fuel-burning plant instead, an independent reviewer's run of this model gave 149 GW; the model does not size backup under that rule, because a store emptied on a small deficit is not there for the shortage.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: GW.

Central figure: **103** GW.

Figures in the sentence, and where each comes from:

- 2050: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 103 GW: ours, pin `claims.ccc2050-backup-no-shortfall.own_case` = 103
- 38 GW: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 149 GW: the reviewer's, as recorded for store-rule.2 under "Not run"

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the central case) | 103 | 0 |
| store-rule | How stores are run: top_up | 103 | 0 |
| store-rule | How stores are run: cycling | not run | not run |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 103 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 103 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 103 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 122 | +19 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 113 | +10 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the central case) | 103 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 97 | -6 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 103 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 105 | +2 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 108 | +5 |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the central case) | 103 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 88 | -15 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 115 | +12 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the central case) | 103 | 0 |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the central case) | 103 | 0 |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 123 | +20 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the central case) | 103 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 111 | +8 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 94 | -9 |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the central case) | 103 | 0 |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 100 | -3 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the central case) | 103 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 102 | -1 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 101 | -2 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the central case) | 103 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 103 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 103 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 103 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 103 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 103 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the central case) | 103 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 93 | -10 |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 95 | -8 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the central case) | 103 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 98 | -5 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 94 | -9 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the central case) | 103 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 108 | +5 |

Highest case run: **177** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = 48 hours from the first half-hour of the record (as built); commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone. Change from the central figure: +74.

Lowest case run: **68** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = 48 hours from the first half-hour of the record (as built); commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built). Change from the central figure: -35.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).

- **committee-low-corner-top-up** (fourth review, section 3.2 (its "low corner (unserved)")): cables = 0.8063; heat-pump-performance = 0.75; store-rule = top_up; vehicle-charging = 1.0. The page's low corner as the reviewer ran it, with the stores on the top-up rule. The corner rule gives a tie to the as-built setting, and the two store rules tied one at a time, so the page's own corner kept the as-built rule. Together with the other low settings the two rules do not tie. Result **89** GW.
- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **82** GW.

Not run:

- store-rule, cycling. The design record's rule (ADR-6 amendment of 20 December 2026) is that no capacity figure is quoted under the cycling rule, so the engine refuses a capacity requirement under it and the setting is not run on this measure. Which way it would push: Up: a store emptied on a small deficit is not there for the shortage (third review C2). The fourth review's figures, the reviewer's and not ours: with the engine's refusal lifted in its own copy, the backup for no shortfall is 149 GW in the own case, 211 GW at the page's highest corner and 91 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## ccc2050-backup-at-standard

> At the GB standard of three expected hours short a year, counting unit breakdowns, the Committee's 2050 system needs 86 GW of backup in the central case, against the 38 GW it publishes. With stores discharging ahead of fuel-burning plant, an independent reviewer's run of this model gave 111 GW.

The standard here is the one counting unit breakdowns.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: GW.

Central figure: **86** GW.

Figures in the sentence, and where each comes from:

- three: an input, from `docs/03-domain-model.md`
- 2050: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 86 GW: ours, pin `claims.ccc2050-backup-at-standard.own_case` = 86
- 38 GW: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 111 GW: the reviewer's, as recorded for store-rule.2 under "Not run"

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the central case) | 86 | 0 |
| store-rule | How stores are run: top_up | 83 | -3 |
| store-rule | How stores are run: cycling | not run | not run |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 86 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 86 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 86 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 105 | +19 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 96 | +10 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the central case) | 86 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 80 | -6 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 86 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 88 | +2 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 92 | +6 |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the central case) | 86 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 80 | -6 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 99 | +13 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the central case) | 86 | 0 |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the central case) | 86 | 0 |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 102 | +16 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the central case) | 86 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 93 | +7 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 79 | -7 |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the central case) | 86 | 0 |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 84 | -2 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the central case) | 86 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 85 | -1 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 84 | -2 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the central case) | 86 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 86 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 86 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 86 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 87 | +1 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 85 | -1 |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the central case) | 86 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 83 | -3 |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 84 | -2 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the central case) | 86 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 84 | -2 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 82 | -4 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the central case) | 86 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 88 | +2 |
| reserve | Reserve held for the largest loss, in the measure counting unit breakdowns: 0 GW, none (as built) (the central case) | 86 | 0 |
| reserve | Reserve held for the largest loss, in the measure counting unit breakdowns: 1.8 GW | 88 | +2 |

Highest case run: **154** GW, with store-rule = rule_based; nuclear-minimum = 0.96; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = a 24-hour window; commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone; reserve = 1.8 GW. Change from the central figure: +68.

Lowest case run: **61** GW, with store-rule = top_up; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = a 96-hour window; commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built); reserve = 0 GW, none (as built). Change from the central figure: -25.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).

- **committee-low-corner-top-up** (fourth review, section 3.2 (its "low corner (unserved)")): cables = 0.8063; heat-pump-performance = 0.75; store-rule = top_up; vehicle-charging = 1.0. The page's low corner as the reviewer ran it, with the stores on the top-up rule. The corner rule gives a tie to the as-built setting, and the two store rules tied one at a time, so the page's own corner kept the as-built rule. Together with the other low settings the two rules do not tie. Result **79** GW.
- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **73** GW.

Not run:

- store-rule, cycling. The design record's rule (ADR-6 amendment of 20 December 2026) is that no capacity figure is quoted under the cycling rule, so the engine refuses a capacity requirement under it and the setting is not run on this measure. Which way it would push: Up: a store emptied on a small deficit is not there for the shortage (third review C2). The fourth review's figures, the reviewer's and not ours: with the engine's refusal lifted in its own copy, the fleet at the standard is 111 GW in the own case, 174 GW at the page's highest corner and 83 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## ccc2050-unserved-on-published-fleet

> On the published 38 GW fleet, 6.0 TWh a year of demand goes unserved in the central case. Under the model's other two ways of running the stores it is 5.2 and 8.9 TWh a year.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: TWh a year.

Central figure: **6.009** TWh a year.

Figures in the sentence, and where each comes from:

- 38 GW: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 6.0 TWh: ours, pin `claims.ccc2050-unserved-on-published-fleet.own_case` = 6.009
- two: an input, from `claims/challenges.toml`
- 5.2: ours, pin `claims.ccc2050-unserved-on-published-fleet.store-rule.1` = 5.186
- 8.9: ours, pin `claims.ccc2050-unserved-on-published-fleet.store-rule.2` = 8.861

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based (as built, the central case) | 6.009 | 0 |
| store-rule | How stores are run: top_up | 5.186 | -0.823 |
| store-rule | How stores are run: cycling | 8.861 | +2.852 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 6.2 | +0.191 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 6.099 | +0.09 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 6.009 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.0 | 17.724 | +11.714 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.2814 | 11.15 | +5.141 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.6159 (as built, the central case) | 6.009 | 0 |
| cables | What the cables to the neighbours deliver in a shortage, as a share of their rating: 0.8063 | 4.022 | -1.987 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 6.009 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 7.625 | +1.615 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 10.615 | +4.606 |
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the central case) | 6.009 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 Note: On the Committee's central case the managed share is set on top of the publisher's own 32.55 GW of flexible demand, which very likely already includes managed charging; the 1.0 setting can therefore count some of the same flexibility twice. That favours the pathway, so it tests the claims harder than its words alone say, and the page says so. | 4.97 | -1.039 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 13.007 | +6.997 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the central case) | 6.009 | 0 |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the central case) | 6.009 | 0 |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 12.136 | +6.127 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the central case) | 6.009 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 7.825 | +1.815 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 4.29 | -1.72 |
| backup-availability | The availability of the Committee's backup plant: 0.9048: NESO's factor for a combined-cycle gas turbine (as built) (the central case) | 6.009 | 0 |
| backup-availability | The availability of the Committee's backup plant: 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine | 5.607 | -0.402 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.7566: NESO's 2030-31 factor (as built) (the central case) | 6.009 | 0 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.85 | 5.555 | -0.454 |
| nuclear-availability-2050 | The availability of the 2050 nuclear fleet: 0.9 | 5.326 | -0.683 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours from the first half-hour of the record (as built) (the central case) | 6.009 | 0 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 12 hours later | 5.995 | -0.015 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 24 hours later | 6.065 | +0.056 |
| flexibility-window | The window flexible demand moves in, and where the windows start: 48 hours, the first block starting 36 hours later | 5.989 | -0.02 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 24-hour window | 6.183 | +0.173 |
| flexibility-window | The window flexible demand moves in, and where the windows start: a 96-hour window | 5.814 | -0.195 |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the central case) | 6.009 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 5.618 | -0.392 |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 5.748 | -0.261 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the central case) | 6.009 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 5.516 | -0.493 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 5.068 | -0.941 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the central case) | 6.009 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 6.409 | +0.4 |

Highest case run: **104.437** TWh a year, with store-rule = cycling; nuclear-minimum = 0.0; cables = 0.0; wind-lift = not lifted: today's output per GW; vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; backup-availability = 0.9048: NESO's factor for a combined-cycle gas turbine (as built); nuclear-availability-2050 = 0.7566: NESO's 2030-31 factor (as built); flexibility-window = a 24-hour window; commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone. Change from the central figure: +98.428.

Lowest case run: **1.002** TWh a year, with store-rule = top_up; nuclear-minimum = 0.96; cables = 0.8063; wind-lift = wind speed lifted at every site (as built); vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; nuclear-availability-2050 = 0.9; flexibility-window = a 96-hour window; commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built). Change from the central figure: -5.008.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).

- **committee-low-corner-top-up** (fourth review, section 3.2 (its "low corner (unserved)")): cables = 0.8063; heat-pump-performance = 0.75; store-rule = top_up; vehicle-charging = 1.0. The page's low corner as the reviewer ran it, with the stores on the top-up rule. The corner rule gives a tie to the as-built setting, and the two store rules tied one at a time, so the page's own corner kept the as-built rule. Together with the other low settings the two rules do not tie. Result **3.905** TWh a year.
- **committee-every-advantage** (fourth review, section 3.10 (its "every advantage" case)): backup-availability = 0.9297: NESO's factor for an open-cycle turbine, the repo's own factor for a hydrogen turbine; cables = 0.8063; demand-growth-shape = all of the growth flat; heat-pump-performance = 0.75; nuclear-availability-2050 = 0.9; store-rule = top_up; vehicle-charging = 1.0. The reviewer's case with every setting it could make in the pathway's favour at once, as far as those settings are now on the list. The reviewer also set the cables to 0.918, a figure with no source in this repository (see the refused list), so here the cables are at 0.8063, the highest figure the derating file gives. Result **2.632** TWh a year.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## ccc2050-record-peak

> Peak demand in the Committee's 2050 system, over forty weather years, reaches 231 GW in the central case, with no charging managed and before any demand is shifted.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: GW.

Central figure: **230.886** GW.

Figures in the sentence, and where each comes from:

- 2050: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- forty: an input, from `scenarios/ccc-cb7-bp-2050-40y-heated-central.toml`
- 231 GW: ours, pin `claims.ccc2050-record-peak.own_case` = 230.886

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| vehicle-charging | The share of vehicle charging that is managed: 0.0 (as built, the central case) | 230.886 | 0 |
| vehicle-charging | The share of vehicle charging that is managed: 1.0 | 193.451 | -37.436 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: firm | 242.151 | +11.265 |
| electrolysis | Whether electrolysers are firm load or run on surplus only: surplus only (as built, the central case) | 230.886 | 0 |
| peak-demand-method | How high demand goes on the coldest days: 2024 shape scaled, with heat and vehicles added (as built) (the central case) | 230.886 | 0 |
| peak-demand-method | How high demand goes on the coldest days: every half-hour raised by 9% | 251.666 | +20.78 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.85 (as built, the central case) | 230.886 | 0 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 0.75 | 240.755 | +9.869 |
| heat-pump-performance | How well heat pumps perform in the field, as a multiplier on the measured curve: 1.0 | 219.784 | -11.102 |
| commercial-vehicle-charging | When vans, lorries and buses charge: on the 2017 home-charging profile, as cars (as built) (the central case) | 230.886 | 0 |
| commercial-vehicle-charging | When vans, lorries and buses charge: flat round the clock (41.1% of vehicle energy) | 214.61 | -16.276 |
| commercial-vehicle-charging | When vans, lorries and buses charge: lorries and buses flat (22.5% of vehicle energy) | 221.8 | -9.087 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: 2024's daily and seasonal shape (as built) (the central case) | 230.886 | 0 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: half of the growth flat | 226.306 | -4.58 |
| demand-growth-shape | The shape of the growth in non-heat, non-vehicle demand over 2024: all of the growth flat | 221.726 | -9.16 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0.5, the gas industry's rule (as built) (the central case) | 230.886 | 0 |
| heat-temperature-memory | The weight on yesterday in each day's heat need: 0, each day's heat follows that day alone | 241.528 | +10.642 |

Highest case run: **286.501** GW, with vehicle-charging = 0.0; electrolysis = firm; peak-demand-method = every half-hour raised by 9%; heat-pump-performance = 0.75; commercial-vehicle-charging = on the 2017 home-charging profile, as cars (as built); demand-growth-shape = 2024's daily and seasonal shape (as built); heat-temperature-memory = 0, each day's heat follows that day alone. Change from the central figure: +55.615.

Lowest case run: **187.544** GW, with vehicle-charging = 1.0; electrolysis = surplus only; peak-demand-method = 2024 shape scaled, with heat and vehicles added (as built); heat-pump-performance = 1.0; commercial-vehicle-charging = flat round the clock (41.1% of vehicle energy); demand-growth-shape = all of the growth flat; heat-temperature-memory = 0.5, the gas industry's rule (as built). Change from the central figure: -43.342.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## cp2030-wind-thrown-away-2024-wires

> On 2024's wires, Clean Power 2030's fleet throws away 53.3 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: TWh a year.

Central figure: **53.297** TWh a year.

Figures in the sentence, and where each comes from:

- 2024: an input, from `scenarios/cp2030-3zone-2024wire.toml`
- 2030: an input, from `scenarios/cp2030-3zone-2024wire.toml`
- 53.3 TWh: ours, pin `claims.cp2030-wind-thrown-away-2024-wires.own_case` = 53.297
- 3.65 GW: an input, from `scenarios/cp2030-gb-copperplate.toml`

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based | 57.866 | +4.569 |
| store-rule | How stores are run: top_up | 57.866 | +4.569 |
| store-rule | How stores are run: cycling (as built, the central case) | 53.297 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 49.731 | -3.566 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 51.366 | -1.93 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 53.297 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take it whenever there is any (as built, the central case) | 53.297 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: frozen at the fitted series | 53.008 | -0.289 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take none | 82.611 | +29.315 |
| flow-rule | How flows across borders are settled: joint (as built, the central case) | 53.297 | 0 |
| flow-rule | How flows across borders are settled: scarcity | 55.216 | +1.919 |
| zone-order | The order zones are listed in a file: as written (as built, the central case) | 53.297 | 0 |
| zone-order | The order zones are listed in a file: reversed | 53.297 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 53.297 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 56.483 | +3.186 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 44.44 | -8.857 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: NESO's rates for 2030-31 (as built) (the central case) | 53.297 | 0 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: the rates the 2024 fleet recorded | 53.213 | -0.084 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: left out (as built) (the central case) | 53.297 | 0 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, all in England and Wales | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, sited by share of demand | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, wherever the surplus is | not run | not run |

Highest case run: **95.209** TWh a year, with store-rule = top_up; nuclear-minimum = 0.96; trade-in-surplus = take none; flow-rule = scarcity; zone-order = as written; wind-lift = output scaled to the same yearly energy (the method before the second review); plant-availability-2030 = NESO's rates for 2030-31 (as built); electrolysis-2030 = left out (as built). Change from the central figure: +41.912.

Lowest case run: **41.333** TWh a year, with store-rule = cycling; nuclear-minimum = 0.0; trade-in-surplus = frozen at the fitted series; flow-rule = joint; zone-order = as written; wind-lift = not lifted: today's output per GW; plant-availability-2030 = the rates the 2024 fleet recorded; electrolysis-2030 = left out (as built). Change from the central figure: -11.964.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Not run:

- electrolysis-2030, in, all in England and Wales. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: 2024 wires, all in England and Wales: 51.816 TWh a year in the own case (53.297 without) and 40.895 at the page's old lowest corner (41.333 without).
- electrolysis-2030, in, sited by share of demand. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: 2024 wires, sited by share of demand: 50.389 TWh a year in the own case (53.297 without) and 39.684 at the page's old lowest corner (41.333 without).
- electrolysis-2030, in, wherever the surplus is. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: 2024 wires, wherever the surplus is (an upper bound on the electrolysers' effect): 38.397 TWh a year in the own case (53.297 without) and 26.445 at the page's old lowest corner (41.333 without).

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## cp2030-wind-thrown-away-planned-wires

> On the planned wires, Clean Power 2030's fleet throws away 41.0 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: TWh a year.

Central figure: **40.99** TWh a year.

Figures in the sentence, and where each comes from:

- 2030: an input, from `scenarios/cp2030-3zone-plannedwire.toml`
- 41.0 TWh: ours, pin `claims.cp2030-wind-thrown-away-planned-wires.own_case` = 40.99
- 3.65 GW: an input, from `scenarios/cp2030-gb-copperplate.toml`

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based | 46.326 | +5.337 |
| store-rule | How stores are run: top_up | 46.326 | +5.337 |
| store-rule | How stores are run: cycling (as built, the central case) | 40.99 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 36.781 | -4.208 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 38.758 | -2.232 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 40.99 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take it whenever there is any (as built, the central case) | 40.99 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: frozen at the fitted series | 40.592 | -0.398 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take none | 76.774 | +35.784 |
| wire-outages | Outages on the planned wires: 2024's outages (as built) (the central case) | 40.99 | 0 |
| wire-outages | Outages on the planned wires: none | 30.917 | -10.073 |
| wire-outages | Outages on the planned wires: every wire at 80% of its rating | 34.069 | -6.921 |
| flow-rule | How flows across borders are settled: joint (as built, the central case) | 40.99 | 0 |
| flow-rule | How flows across borders are settled: scarcity | 47.291 | +6.302 |
| zone-order | The order zones are listed in a file: as written (as built, the central case) | 40.99 | 0 |
| zone-order | The order zones are listed in a file: reversed | 40.99 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 40.99 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 45.78 | +4.79 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 32.16 | -8.83 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: NESO's rates for 2030-31 (as built) (the central case) | 40.99 | 0 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: the rates the 2024 fleet recorded | 40.81 | -0.18 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: left out (as built) (the central case) | 40.99 | 0 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, all in England and Wales | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, sited by share of demand | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, wherever the surplus is | not run | not run |

Highest case run: **91.907** TWh a year, with store-rule = top_up; nuclear-minimum = 0.96; trade-in-surplus = take none; wire-outages = 2024's outages (as built); flow-rule = scarcity; zone-order = as written; wind-lift = output scaled to the same yearly energy (the method before the second review); plant-availability-2030 = NESO's rates for 2030-31 (as built); electrolysis-2030 = left out (as built). Change from the central figure: +50.917.

Lowest case run: **17.902** TWh a year, with store-rule = cycling; nuclear-minimum = 0.0; trade-in-surplus = frozen at the fitted series; wire-outages = none; flow-rule = joint; zone-order = as written; wind-lift = not lifted: today's output per GW; plant-availability-2030 = the rates the 2024 fleet recorded; electrolysis-2030 = left out (as built). Change from the central figure: -23.087.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Not run:

- electrolysis-2030, in, all in England and Wales. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: planned wires, all in England and Wales: 37.712 TWh a year in the own case (40.990 without) and 15.535 at the page's old lowest corner (17.902 without).
- electrolysis-2030, in, sited by share of demand. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: planned wires, sited by share of demand: 36.954 TWh a year in the own case (40.990 without) and 15.227 at the page's old lowest corner (17.902 without).
- electrolysis-2030, in, wherever the surplus is. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: planned wires, wherever the surplus is (an upper bound on the electrolysers' effect): 26.164 TWh a year in the own case (40.990 without) and 9.489 at the page's old lowest corner (17.902 without).

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## cp2030-wind-thrown-away-no-internal-limits

> With no limits inside Britain, Clean Power 2030's fleet throws away 26.7 TWh a year of surplus power in the central case, most of it wind and solar. The figure is all surplus, so it also counts nuclear plant that cannot turn down. It leaves out the 3.65 GW of electrolysers NESO plans, which would run on surplus and lower it: to 19.6 TWh a year in an independent reviewer's run of this model.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: TWh a year.

Central figure: **26.709** TWh a year.

Figures in the sentence, and where each comes from:

- 2030: an input, from `scenarios/cp2030-gb-copperplate.toml`
- 26.7 TWh: ours, pin `claims.cp2030-wind-thrown-away-no-internal-limits.own_case` = 26.709
- 3.65 GW: an input, from `scenarios/cp2030-gb-copperplate.toml`
- 19.6 TWh: the reviewer's, as recorded for electrolysis-2030.1 under "Not run"

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based | 31.398 | +4.69 |
| store-rule | How stores are run: top_up | 31.398 | +4.69 |
| store-rule | How stores are run: cycling (as built, the central case) | 26.709 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 20.188 | -6.52 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 23.441 | -3.268 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 26.709 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take it whenever there is any (as built, the central case) | 26.709 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: frozen at the fitted series | 25.281 | -1.428 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take none | 70.079 | +43.37 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 26.709 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 32.16 | +5.451 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 18.848 | -7.861 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: NESO's rates for 2030-31 (as built) (the central case) | 26.709 | 0 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: the rates the 2024 fleet recorded | 26.458 | -0.25 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: left out (as built) (the central case) | 26.709 | 0 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, all in England and Wales | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, sited by share of demand | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, wherever the surplus is | not run | not run |

Highest case run: **82.373** TWh a year, with store-rule = rule_based; nuclear-minimum = 0.96; trade-in-surplus = take none; wind-lift = output scaled to the same yearly energy (the method before the second review); plant-availability-2030 = NESO's rates for 2030-31 (as built); electrolysis-2030 = left out (as built). Change from the central figure: +55.664.

Lowest case run: **12.923** TWh a year, with store-rule = cycling; nuclear-minimum = 0.0; trade-in-surplus = frozen at the fitted series; wind-lift = not lifted: today's output per GW; plant-availability-2030 = the rates the 2024 fleet recorded; electrolysis-2030 = left out (as built). Change from the central figure: -13.786.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Not run:

- electrolysis-2030, in, all in England and Wales. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: no limits inside Britain, one zone so siting does not arise: 19.553 TWh a year in the own case (26.709 without) and 9.171 at the page's old lowest corner (12.923 without).
- electrolysis-2030, in, sited by share of demand. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: no limits inside Britain, one zone so siting does not arise: 19.553 TWh a year in the own case (26.709 without) and 9.171 at the page's old lowest corner (12.923 without).
- electrolysis-2030, in, wherever the surplus is. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: no limits inside Britain, one zone so siting does not arise: 19.553 TWh a year in the own case (26.709 without) and 9.171 at the page's old lowest corner (12.923 without).

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## cp2030-planned-wires-recover-part

> In the central case the planned wires recover 46% of the surplus power that Britain's internal limits cause to be thrown away. The share moves a long way with how flows and trade are modelled; the cases run are on the claims page.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: share recovered, 0 to 1.

Central figure: **0.463** share recovered, 0 to 1.

Figures in the sentence, and where each comes from:

- 46%: ours, pin `claims.cp2030-planned-wires-recover-part.own_case` = 0.463

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-rule | How stores are run: rule_based | 0.436 | -0.027 |
| store-rule | How stores are run: top_up | 0.436 | -0.027 |
| store-rule | How stores are run: cycling (as built, the central case) | 0.463 | 0 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.0 | 0.438 | -0.025 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.5 | 0.452 | -0.011 |
| nuclear-minimum | The least output nuclear plant can drop to, as a share of its usual output: 0.96 (as built, the central case) | 0.463 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take it whenever there is any (as built, the central case) | 0.463 | 0 |
| trade-in-surplus | What the neighbours do when Britain has surplus: frozen at the fitted series | 0.448 | -0.015 |
| trade-in-surplus | What the neighbours do when Britain has surplus: take none | 0.466 | +0.003 |
| wire-outages | Outages on the planned wires: 2024's outages (as built) (the central case) | 0.463 | 0 |
| wire-outages | Outages on the planned wires: none | 0.842 | +0.379 |
| wire-outages | Outages on the planned wires: every wire at 80% of its rating | 0.723 | +0.26 |
| flow-rule | How flows across borders are settled: joint (as built, the central case) | 0.463 | 0 |
| flow-rule | How flows across borders are settled: scarcity | 0.278 | -0.185 |
| zone-order | The order zones are listed in a file: as written (as built, the central case) | 0.463 | 0 |
| zone-order | The order zones are listed in a file: reversed | 0.463 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) (the central case) | 0.463 | 0 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | 0.44 | -0.023 |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW | 0.48 | +0.017 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: NESO's rates for 2030-31 (as built) (the central case) | 0.463 | 0 |
| plant-availability-2030 | The breakdown rates of nuclear and biomass plant in the Clean Power 2030 files: the rates the 2024 fleet recorded | 0.464 | +0.001 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: left out (as built) (the central case) | 0.463 | 0 |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, all in England and Wales | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, sited by share of demand | not run | not run |
| electrolysis-2030 | Whether NESO's 2030 electrolysers (3.65 GW, 14.9 TWh a year) take surplus: in, wherever the surplus is | not run | not run |

Highest case run: **0.897** share recovered, 0 to 1, with store-rule = cycling; nuclear-minimum = 0.96; trade-in-surplus = take none; wire-outages = none; flow-rule = joint; zone-order = as written; wind-lift = not lifted: today's output per GW; plant-availability-2030 = the rates the 2024 fleet recorded; electrolysis-2030 = left out (as built). Change from the central figure: +0.434.

Lowest case run: **0.272** share recovered, 0 to 1, with store-rule = top_up; nuclear-minimum = 0.0; trade-in-surplus = frozen at the fitted series; wire-outages = 2024's outages (as built); flow-rule = scarcity; zone-order = as written; wind-lift = output scaled to the same yearly energy (the method before the second review); plant-availability-2030 = NESO's rates for 2030-31 (as built); electrolysis-2030 = left out (as built). Change from the central figure: -0.191.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

### Combinations a reviewer found

Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).

- **clean-power-share-lowest** (fourth review, section 3.7 (its row s2 n2 t2 w2 f1 o0)): flow-rule = scarcity; trade-in-surplus = take none; wind-lift = not lifted: today's output per GW. The lowest share recovered over the reviewer's 486 combinations of listed settings: stores cycling, nuclear at its minimum of 0.96, neighbours take none in surplus, wind not lifted, flow rule scarcity, 2024's outages. Three settings differ from the own case. Result **0.221** share recovered, 0 to 1.
- **clean-power-share-highest** (fourth review, section 3.7 (its row s0 n2 t2 w2 f0 o1)): store-rule = rule_based; trade-in-surplus = take none; wind-lift = not lifted: today's output per GW; wire-outages = none. The highest share recovered over the reviewer's 486 combinations of listed settings: stores on the rule-based setting, nuclear at 0.96, neighbours take none in surplus, wind not lifted, the joint flow rule, no wire outages. Result **0.93** share recovered, 0 to 1.

Not run:

- electrolysis-2030, in, all in England and Wales. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: share recovered 0.4372 in the own case (0.4629 without), 0.2569 at the page's old lowest-share corner (0.2717 without) and 0.8781 at its highest-share corner (0.8966 without), all in England and Wales.
- electrolysis-2030, in, sited by share of demand. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: share recovered 0.4357 in the own case (0.4629 without), 0.2577 at the page's old lowest-share corner (0.2717 without) and 0.8835 at its highest-share corner (0.8966 without), sited by share of demand.
- electrolysis-2030, in, wherever the surplus is. The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run. Which way it would push: Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit. The fourth review's figures, the reviewer's and not ours: share recovered 0.6492 in the own case (0.4629 without), 0.3598 at the page's old lowest-share corner (0.2717 without) and 1.0839 at its highest-share corner (0.8966 without), wherever the surplus is: an upper bound, and more than all of it.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## rs-store-size

> A wind, solar and hydrogen system with 100 GW of electrolysers and turbines, supplying 1.47 times demand, needs a store of about 43 TWh over forty weather years, at today's wind output per GW. That is more supply than the Royal Society's own 1.23 to 1.40 times demand: at its central 1.30 times, the same model needs about 103 TWh. The store is counted in the model's own unit, which shares the round-trip loss equally between filling and emptying; counted as hydrogen it is larger.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: TWh.

Central figure: **42.912** TWh.

Figures in the sentence, and where each comes from:

- 100 GW: an input, from `scenarios/royal-society-37y-lean.toml`
- 1.47: an input, from `scenarios/royal-society-37y-lean.toml`
- 43 TWh: ours, pin `claims.rs-store-size.own_case` = 42.912
- forty: an input, from `scenarios/royal-society-37y-lean.toml`
- 1.23: an input, from `scenarios/royal-society-37y-lean.toml`
- 1.40: an input, from `scenarios/royal-society-37y-lean.toml`
- 1.30: an input, from `claims/challenges.toml`
- 103 TWh: ours, pin `claims.rs-store-size.supply-over-demand.2` = 102.976

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.35 | 47.68 | +4.768 |
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.4 (as built, the central case) | 42.912 | 0 |
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.45 | 38.88 | -4.032 |
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.34 | 48.768 | +5.856 |
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.32 | 54.272 | +11.36 |
| store-efficiency | Round-trip efficiency of the hydrogen store: 0.3 | 66.944 | +24.032 |
| store-power | Rating of the hydrogen store, charging and discharging: 100 GW each way (as built) (the central case) | 42.912 | 0 |
| store-power | Rating of the hydrogen store, charging and discharging: electrolysers 58 to 89 GW, turbines 100 GW | not run | not run |
| wind-lift | How a future wind fleet's higher output per GW is reached: wind speed lifted at every site (as built) Note: The Royal Society files carry today's output per GW (the third setting) and name no load factor to lift to; on them the first setting is run with the Committee's 2050 lifted traces as a stand-in, on the same turbines, and is printed as a stand-in. | 26.096 | -16.816 |
| wind-lift | How a future wind fleet's higher output per GW is reached: output scaled to the same yearly energy (the method before the second review) | not run | not run |
| wind-lift | How a future wind fleet's higher output per GW is reached: not lifted: today's output per GW (as built, the central case) | 42.912 | 0 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.47 (as built) (the central case) | 42.912 | 0 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.234 | no size | no size |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.3 | 102.976 | +60.064 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.33 | 85.376 | +42.464 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.4 | 48.576 | +5.664 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 1.79 | 27.984 | -14.928 |
| supply-over-demand | How much wind and solar the fleet has, as a multiple of demand: 2.1 | 23.664 | -19.248 |
| store-unit | The unit the store is sized in: the round trip split evenly, 0.632 each way (as built) (the central case) | 42.912 | 0 |
| store-unit | The unit the store is sized in: hydrogen: 0.74 in, 0.54 out | not run | not run |

Highest case run: **no size** TWh, with store-efficiency = 0.3; store-power = 100 GW each way (as built); wind-lift = not lifted: today's output per GW; supply-over-demand = 1.234; store-unit = the round trip split evenly, 0.632 each way (as built). Change from the central figure: no size.

Lowest case run: **19.168** TWh, with store-efficiency = 0.45; store-power = 100 GW each way (as built); wind-lift = wind speed lifted at every site (as built); supply-over-demand = 2.1; store-unit = the round trip split evenly, 0.632 each way (as built). Change from the central figure: -23.744.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Not run:

- store-power, electrolysers 58 to 89 GW, turbines 100 GW. The file format has one rating for charging and for discharging; separate ratings need a change to the scenario schema and the store code (the challenges file marks this one not built). Which way it would push: Up: with electrolysers below 100 GW and turbines at 100 GW the store has to be larger. The third review found no size that serves all demand at those ratings on the files of its day; the fourth review, re-running the store rule outside the engine on the current files, found a size at each rating from 89 down to 58 GW. We have not run it. The fourth review's figures, the reviewer's and not ours: 43.1 TWh at 89 GW of electrolysers, 43.3 at 80 GW, 43.8 at 70 GW and 45.4 at 58 GW, turbines at 100 GW, against 42.9 at 100 GW. They come from a re-run of the store rule outside the engine, which gave 42.907 against the engine's 42.912 in the own case.
- wind-lift, output scaled to the same yearly energy (the method before the second review). The Royal Society files name no yearly energy or load factor for the wind to be scaled to, so there is nothing to scale to: scaled to its own yearly energy, the file is the file. Which way it would push: None: it is the as-built case.
- store-unit, hydrogen: 0.74 in, 0.54 out. The engine splits the round trip evenly and has no separate legs; a store sized in hydrogen needs separate legs in the store code. Which way it would push: Up: the reviewer found the same store larger when counted in hydrogen. The fourth review's figures, the reviewer's and not ours: 50.2 TWh of hydrogen for the own case's 42.9 with 0.74 in and 0.54 out (49.1 TWh with 0.74 in and 0.55 out). They come from a re-run of the store rule outside the engine.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## gb2024-emissions

> The model's 2024 run emits 28.5 Mt of CO2 from gas and coal on the transmission system. This is a closure check on recorded inputs, not a forecast.

Status: published. This claim is a recorded figure. Measured in: Mt of CO2.

Own case: **28.509** Mt of CO2. A figure about the recorded past; no challenge bears on it.

**Verdict: a recorded figure.** It is a closure check on recorded inputs, not a forecast, and no pass mark applies.

## gb2050-largest-loss

> Held to the response services Britain bought in 2019, the 2050 grid does not ride through the loss of its largest single infeed, 1,800 MW, in the central case. Staying above 49.2 Hz, the limit the standard sets for a loss of that size, the largest loss it rides through is 1,297 MW. Judged against the first stage of load shedding, 48.8 Hz, it is 1,620 MW. The figure is set mainly by the response held, the limit it is judged against and how far demand falls with frequency.

Status: published. This claim is a central figure: what the model gives on the assumptions in its sentence, with no pass mark. Measured in: MW.

Central figure: **1296.997** MW.

Figures in the sentence, and where each comes from:

- 2019: an input, from `data/reference/stability-2019-event.toml`
- 2050: an input, from `data/reference/fes-pathway.toml`
- 1,800 MW: an input, from `data/reference/stability-2019-event.toml`
- 49.2 Hz: an input, from `data/reference/stability-2019-event.toml`
- 1,297 MW: ours, pin `claims.gb2050-largest-loss.own_case` = 1296.997
- 48.8 Hz: an input, from `data/reference/stability-2019-event.toml`
- 1,620 MW: ours, pin `claims.gb2050-largest-loss.frequency-floor.0` = 1620.483

### What moves it

| Challenge | What was set | Result | Change from the central figure |
|---|---|---|---|
| load-damping | How much demand falls as frequency falls: 0 %/Hz | 962.524 | -334.473 |
| load-damping | How much demand falls as frequency falls: 0.97 %/Hz | 1135.864 | -161.133 |
| load-damping | How much demand falls as frequency falls: 1.836 %/Hz (as built) (the central case) | 1296.997 | 0 |
| load-damping | How much demand falls as frequency falls: 2.18 %/Hz | 1362.915 | +65.918 |
| load-damping | How much demand falls as frequency falls: 2.5 %/Hz | 1425.171 | +128.174 |
| frequency-floor | The frequency the grid must stay above to count as having survived: 48.8 Hz (first stage of load shedding, as built) | 1620.483 | +323.486 |
| frequency-floor | The frequency the grid must stay above to count as having survived: 49.2 Hz (the standard for an infrequent loss, 1,800 MW) (as built, the central case) | 1296.997 | 0 |
| frequency-floor | The frequency the grid must stay above to count as having survived: 49.5 Hz (the standard for a normal loss, 1,320 MW) | 987.549 | -309.448 |
| rate-limit | The fastest fall in frequency allowed: 1.0 Hz/s (relay setting, as built) (the central case) | 1296.997 | 0 |
| rate-limit | The fastest fall in frequency allowed: 0.5 Hz/s (design limit) | 1296.997 | 0 |
| response-counted | Which response services are counted after a loss: all held (as built) (the central case) | 1296.997 | 0 |
| response-counted | Which response services are counted after a loss: Dynamic Containment only | not run | not run |
| system-condition | The hours the grid is tested in: the lowest-inertia hours of the year (as built) (the central case) | 1296.997 | 0 |
| system-condition | The hours the grid is tested in: the average hour | 1482.544 | +185.547 |

Highest case run: **1925.659** MW, with load-damping = 2.5 %/Hz; frequency-floor = 48.8 Hz (first stage of load shedding, as built); rate-limit = 1.0 Hz/s (relay setting, as built); response-counted = all held (as built); system-condition = the average hour. Change from the central figure: +628.662.

Lowest case run: **763.55** MW, with load-damping = 0 %/Hz; frequency-floor = 49.5 Hz (the standard for a normal loss, 1,320 MW); rate-limit = 1.0 Hz/s (relay setting, as built); response-counted = all held (as built); system-condition = the lowest-inertia hours of the year (as built). Change from the central figure: -533.447.

These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.

Not run:

- response-counted, Dynamic Containment only. The 2019 holdings (fast frequency response, primary and secondary response) contain no Dynamic Containment, so counting Dynamic Containment only counts nothing on them. Which way it would push: Down or none: counting nothing can only lower the loss survived. The fourth review's figures, the reviewer's and not ours: counting no response at all gives 638.4 MW at the as-built damping, 54.9 MW at none and 869.8 MW at 2.5 %/Hz, against 1,620.5 MW in the own case.

**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.

## Settings listed as refused

A setting a reviewer used that is not on the list of challenges, with the reason. None is run.

- cables, 0.918 (fourth review, section 3.10). The reviewer used 0.918 as NESO's high figure for country ranges with no technical adjustment. The derating file carries 0.2814, 0.6159 and 0.8063 and no 0.918, so no source for it is in the repository. Not run.
- demand-growth-shape, a quarter of the growth flat (fourth review, section 3.4). A point the reviewer ran between the as-built shape and half flat, to show the trend. It lies between two listed settings and carries no reason of its own.
- heat-pump-performance, 0.70 (fourth review, section 3.5 (peak probe)). A probe below the 0.75 already listed. No source for a field factor of 0.70 is in the repository.
- heat-temperature-memory, 0.75 (fourth review, section 3.5 (peak probe)). A probe above the gas industry's 0.5. The reviewer gave no source for 0.75, and it lowers the peak, so it is not one of the settings that favours the pathway.
- flexibility-window, flexible demand levels demand net of wind and solar (fourth review, section 3.4). The reviewer's own implementation gave negative demand at the low corner and it dropped the setting, reporting no figure. It would need new arithmetic in the flexibility code. Not run.
- rate-limit, 0.125 Hz/s and 0.2 Hz/s (fourth review, section 6). The legacy relay settings. Those relays have been replaced (the reference file records the 2022 deadline), and the reviewer did not offer them as defensible for 2050. The reviewer's figure for 0.125 Hz/s was 720.8 MW; it is the reviewer's, not ours.
- supply-over-demand, 1.6 (fourth review, section 3.8 (probe)). A point between two listed settings, run by the reviewer for the curve. No source of its own.
- store-efficiency, 0.50, and the unequal legs 0.74/0.55 and 0.70/0.50 (fourth review, section 3.8 (probes)). 0.50 is above the code's own 0.35 to 0.40, with no source. The unequal legs are the store-unit challenge, which is not run by us.
- response-counted, no response counted at all (fourth review, section 3.9). A bound, not a setting: counting nothing is not a way services are counted. The reviewer's figures, 638.4 MW at as-built damping and 54.9 MW at none, are the reviewer's. The listed second setting, Dynamic Containment only, is already not run for a stated reason.

