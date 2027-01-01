# A reader's guide to the scenarios

## At a glance

Grouped by who authored the underlying picture of the grid. That distinction
matters: a defect in someone else's published pathway is a finding about their
pathway, whereas a defect in one of ours is a finding about this model.

### The Climate Change Committee

*Transcribed from the Committee's published Seventh Carbon Budget workbooks. The
fleet is theirs; the conventions around it are ours.*

| Scenario | What it is |
|---|---|
| **`ccc-cb7-bp-2035`** | The Committee's Balanced Pathway at 2035: 443 TWh of demand on 70 GW of offshore wind, 70 GW of solar and 30 GW of gas. Asks whether the Committee's mid-point fleet survives a real weather year. |
| **`ccc-cb7-bp-2050`** | The same pathway at its endpoint: 692 TWh, 125 GW of offshore wind, no unabated gas, and 38 GW of unexplained "low-carbon dispatchable" plant that is 68 per cent of all firm capacity. The most consequential file in the set. |
| **`ccc-cb7-bp-2050-40y`** | The 2050 fleet run against forty weather years instead of one (1985–2024), to ask whether 2024 was a lucky year. Demand does not follow the weather here, so it is the favourable half of the test — kept as the comparison against the heated file below. |
| **`ccc-cb7-bp-2050-40y-heated`** | The same forty years with home heating responding to each year's cold, sized to draw exactly the Committee's own published heat electricity. **The file the Montford question is asked of.** Every year still falls short, and 2010 goes from fifth-worst to worst. |

### NESO

*Transcribed from NESO's published Future Energy Scenarios 2025 data tables — the
"Electric Engagement" pathway, the most electrified of the four.*

| Scenario | What it is |
|---|---|
| **`fes2025-ee-2035`** | NESO's pathway at 2035: 450 TWh on a more varied firm fleet than the CCC's, including gas with carbon capture. The companion piece for setting two published visions of the same decade side by side. |
| **`fes2025-ee-2050`** | The same pathway at 2050: 785 TWh, backed by 27.5 GW of hydrogen turbines and 26.6 GW of gas with carbon capture — together 106 TWh a year of free, unpriced, unlimited generation in the pinned run. |

### The government (DESNZ)

*The generation fleet in the Clean Power 2030 Action Plan, with NESO's "Further
Flex and Renewables" pathway filling gaps. Same fleet in all three; what differs
is the transmission network, and that is the whole point.*

| Scenario | What it is |
|---|---|
| **`cp2030-3zone-2024wire`** | The plan's fleet, forty weather years, and the transmission network as it actually was in 2024. The constrained case. |
| **`cp2030-3zone-plannedwire`** | Identical, but with the Scottish boundaries raised to their post-reinforcement planned capability. The wire we are buying. |
| **`cp2030-gb-copperplate`** | Identical again, with internal geography removed entirely. The wire money cannot buy; the gap to the other two measures what the network costs the system. |

### The Royal Society — in style only

*A deliberately austere experiment in the manner of the Society's 2023 report on
large-scale storage: wind, solar and hydrogen, nothing else. The Society's method
and its published results are the reference point, but **the capacities and the
570 TWh demand level are ours, not theirs** — they are not in the Society's report
and are flagged for refinement.*

| Scenario | What it is |
|---|---|
| **`royal-society-37y-lean`** | Supply at 1.35 times demand — the only one of the three genuinely matching the Society's own supply sizing, so the only one properly comparable. Needs a 58.4 TWh store. |
| **`royal-society-37y-mid`** | The same experiment at 1.64 times demand. Needs 28.3 TWh. |
| **`royal-society-37y`** | The same at 1.92 times demand — about 40 per cent beyond the Society's range. Needs 23.9 TWh. The three together show how violently store size explodes as overbuild falls. |
| **`royal-society-37y-heated`** | The austere experiment with electrified heating modelled properly against real temperatures. The only scenario in the entire set where a cold year raises demand — and it has no feasible solution at the store rating the others use. |

### Ours

*Britain as it actually was in 2024, assembled here from published sources
(Elexon, DUKES, RenewableUK, ENTSO-E) and calibrated against recorded output.
These are not anyone's pathway; they exist so the engine can be checked against
reality before anyone believes what it says about 2050. The last one is a straw
man built on purpose.*

| Scenario | What it is |
|---|---|
| **`gb-2024-reference`** | Britain's actual 2024 fleet and 261.8 TWh of actual demand, every capacity cited and cross-checked against what Elexon recorded. The calibration anchor for everything else. |
| **`gb-2024-2zone`** | 2024 with Scotland split from England and Wales at the Anglo-Scottish boundary, validated against observed flows and the official export outturn. Sees one boundary, so its constraint figures are a lower bound. |
| **`gb-2024-3zone`** | 2024 with Scotland split in two, adding the tighter intra-Scottish boundary that cost four times as much in 2024. Honest about direction and frequency; its magnitude is a budget, not a measurement. |
| **`gb-2024-5zone`** | 2024 with Britain as one zone but five real external markets, so imports respond to scarcity instead of being replayed from the record. |
| **`gb-2024-8zone`** | The three British zones joined to the five external ones. Built to ask whether the large-export finding survives once northern wind has to cross the Scottish constraints to reach the interconnectors. |
| **`gb-2024-benign-battery`** | A deliberate straw man: an invented near-term fleet, no imports, no outages, run against one benign year, where a 36 GWh battery clears every shortfall. Reproduces the "a few days of storage is enough" claim on its home turf, so it can be set against the forty-year runs. |

---

This note describes the seventeen system descriptions the simulator can be
pointed at, in plain terms, for someone who knows the energy system but not
this codebase. For each one: who built the underlying picture of the grid and
when, where the numbers came from, what the system actually contains, the
question it was built to answer, and what is wrong with it.

The last section is the important one. It collects the defects that run across
several scenarios at once, because those are the ones that will bite an
argument built on any single run.

## What all of these have in common

Each scenario is a complete description of a power system: how much electricity
is wanted in every half hour of the year, what plant exists to supply it, how
much storage there is, and what the wires between regions can carry. The
simulator walks through the year half hour by half hour, meets demand from the
cheapest available plant first, charges storage when there is a surplus and
discharges it when there is a deficit, throws away ("curtails") any renewable
output it cannot use or store, and records any demand it cannot meet at all
("unserved energy"). Nothing is optimised with hindsight; the rules are fixed in
advance and applied in order.

Two things follow that a reader should hold onto. First, unserved energy is the
headline output — it is the model saying "in this hour, the lights went out".
Second, every scenario is a set of declared conventions as much as a set of
numbers, and the conventions are frequently more consequential than the numbers.

The scenarios fall into two families. The **future-fleet** scenarios describe
systems that do not exist and cannot be validated against anything; they are
arguments about what a proposed grid would do. The **2024 family** describes the
year that actually happened, and exists so that the engine's answers can be
checked against reality before anyone believes what it says about 2050.

Where this note quotes a figure for what a scenario *produces* rather than what
it *contains*, the figure comes from the pinned acceptance tests
(`grid-adequacy/tests/acceptance_stage7_pathways.rs`), which fix expected output
to the last decimal place so that no result can drift unnoticed.

---

# A. The future-fleet scenarios

## A1. The Climate Change Committee's Seventh Carbon Budget

Two scenarios, for 2035 and 2050, encoding the electricity system in the CCC's
"Balanced Pathway" — the central route the Committee published in February 2025
as its advice on the Seventh Carbon Budget. The numbers were transcribed from
the Committee's own published data workbooks and report tables in July 2026,
under the Open Government Licence, and every capacity is tied back to a named
sheet and row in a committed reference file
(`data/reference/pathways-published.toml`).

### CCC 2035

*Source file: `scenarios/ccc-cb7-bp-2035.toml`*

The system serves 443.5 TWh a year — about 1.7 times what Britain used in 2024
— from 70 GW of offshore wind (roughly five times the 14.7 GW operating at the
end of 2024), 28.9 GW of onshore wind, and 70 GW of solar, close to four times
today's fleet. Behind that sit 6.1 GW of nuclear, 29.7 GW of unabated gas, 8.5 GW
of what the Committee calls "low-carbon dispatchable" plant, 1.3 GW of biomass
with carbon capture, and 7.6 GW of assorted other generation. Storage is 21 GW
of batteries holding 54 GWh — under three hours at full output — plus 5.7 GW of
medium-duration storage holding 312 GWh, which is about 55 hours and is really a
planning volume rather than a description of any actual plant.

The question is simply whether that fleet keeps the lights on through a real
weather year, and how much wind and solar it has to throw away doing so.

Its known weaknesses are unusually well documented in the file itself. The
Committee publishes UK-wide figures; the model covers Great Britain only, and
the file carries the UK numbers unadjusted rather than inventing a Northern
Ireland deduction — so absolute quantities are overstated by about 3 per cent,
though the balance between supply and demand is roughly preserved. The
Committee's headline demand excludes 29 TWh of hydrogen electrolysis that is
meant to soak up surplus power, so the fleet is under-loaded by about 6.5 per
cent and any shortfall the model finds is, if anything, understated. The
Committee publishes no peak demand figure at all, so the peak here (about
80.5 GW) is a construction of the model, not CCC data. And the Committee does
not say how its 29.7 GW of gas divides between combined-cycle and open-cycle
plant, so the file borrows the ratio from NESO's contemporaneous 2035 estimate —
which does not affect whether the lights stay on, but does move the cost per
megawatt hour, because the two plant types burn gas at different efficiencies.

### CCC 2050

*Source file: `scenarios/ccc-cb7-bp-2050.toml`*

The same pathway at its endpoint: 692 TWh of demand, 2.6 times 2024, met by
125 GW of offshore wind — about eight and a half times the 2024 fleet — 37.4 GW
of onshore wind and 106 GW of solar. Unabated gas is gone entirely. What remains
firm is 11 GW of nuclear, 1.3 GW of biomass with carbon capture, 5.5 GW of other
generation, and 38.3 GW of "low-carbon dispatchable" plant, which is 68 per cent
of all the firm capacity in the system. Storage is 35 GW of batteries holding
139 GWh and 6.9 GW of medium-duration storage holding 433 GWh.

That 38.3 GW bucket is the single most important number in the file, and the
Committee never says what it is. Its own label is "gas CCS and hydrogen", and it
never publishes the split. In this model it runs as firm plant with no fuel
chain, no fuel cost and no supply limit — see cross-cutting defect 1 below,
which is where most of the trouble in this scenario lives.

Everything declared for 2035 applies here too, with the electrolysis wedge
larger: the Committee's 692 TWh headline excludes 89 TWh of surplus-driven
electrolysis, so the fleet is under-loaded by about 13 per cent and up to 89 TWh
of what the model reports as wasted curtailment is, on the Committee's own
account, intended feedstock rather than waste.

One comparison worth carrying: the headline demands of the CCC and NESO 2050
pathways look 93 TWh apart (692 against 785), but that is almost entirely a
definitional difference over electrolysis. Measured on the same basis they are
about 781 and 785 TWh — near-identical.

### CCC 2050 against forty weather years

*Source file: `scenarios/ccc-cb7-bp-2050-40y.toml`*

Mechanically derived from the 2050 scenario: identical fleet, identical storage,
identical annual demand. The only change is that instead of running against 2024
alone it runs against every year from 1985 to 2024 — 701,280 half-hours of
weather. This exists to answer the question a single-year run cannot: is 2024 a
representative year, and how much worse does the same system do in the record's
bad ones?

Its stated and serious limitation is that the demand shape does not follow the
weather. The 2024 demand profile is laid onto each of the forty years by calendar
date, so the model sees each year's wind and sun but not its cold. In a system
where most heating is electric, that is exactly backwards: the cold, still,
dark spells are both the hours when supply collapses and the hours when demand
should spike, and here only half of that is modelled. The file says so plainly.
It is the favourable half of the test, and the heated variant below is what
closes it.

One housekeeping fault remains: the file's own one-line description was copied
from the 2050 file and still says "under 2024 weather", which is now wrong.

### CCC 2050 against forty weather years, with cold

*Source file: `scenarios/ccc-cb7-bp-2050-40y-heated.toml`*

The same file again, with one change: home heating now responds to the
temperature of the year being run.

How it works. The Climate Change Committee publishes, separately, how much
electricity homes will use for heating in 2050 — 140.091 TWh of the 692.025 TWh
total. That amount is taken out of the flat demand figure, leaving 551.934 TWh
which is still the 2024 shape stretched as before. The heating is put back as a
load computed half-hour by half-hour from a forty-year record of British
temperatures, with heat-pump efficiency falling as it gets colder, exactly as
real heat pumps do.

The one number we are not given is how much *heat* those homes need — the
Committee publishes the electricity but never the heat, and never an efficiency
for any technology at any temperature. So rather than invent one, the heat
figure is solved for: it is whatever quantity draws exactly the Committee's own
140.091 TWh in an average year. The answer is 305.827 TWh of delivered heat,
which implies an average system efficiency of 2.18.

That figure is then checked against the Committee's own published energy flows.
Its diagram puts the total heat lifted from the air and ground by every heat
pump in the entire 2050 economy at 176.76 TWh, which caps the possible
residential efficiency at 2.26. Our 2.18 sits just inside. This check is not
decoration: an all-heat-pump reading of the Committee's portfolio implies 2.65
and fails it. What brings it inside the bracket is the Committee's own 13% share
of direct electric heating — plain resistance heaters — which had to be added to
the simulator as a heating technology before this scenario could be written at
all.

The portfolio is the Committee's, with two declared constructions: its
technology split is published for 2040 only and as shares of *systems
installed*, so those shares are carried to 2050 and read as shares of heat. Its
low-carbon heat networks are modelled as large air-source heat pumps rather than
as the simulator's deep-geothermal option, which assumes an efficiency of 15 and
would have handed the pathway a ninth of its heat almost free.

What is still weather-blind, and which way each one biases the answer, is set
out in the file's own header: non-residential heat (commercial and public
buildings, at least 20 TWh, favourable to the pathway), network losses (still
excluded, favourable), the warmed 2050 climate the Committee assumes (slightly
unfavourable), and the absence of any morning/evening occupancy shaping within
the day (favourable — the daily peak is a lower bound).

**Vehicles too, since 27 July.** The same treatment is now applied to road
transport: 149.26 TWh of it, transcribed from the Committee's own subsector
split, taken out of the flat total and put back as charging demand that rises
in the cold. The cold-weather consumption curve is a peer-reviewed, Britain-
specific one (Wu & Zhu 2025) rather than anything of ours. Heavy goods are
included, because the Committee's own figures show its lorry fleet drawing no
hydrogen at all in 2050; rail is excluded, because electrified track is not a
battery. Over half of the 2050 demand basis now responds to weather.

**The result.** Modelling cold moves 2010 from third-worst of the forty years
to worst. Its shortfall goes from 18,815 GWh to 79,434 GWh, its hours short
from 1,005 to 2,110, and its deepest half-hour from 58.1 GW to 142.6 GW. Peak
demand in 2010 goes from 139.3 GW to 217.8 GW; the worst year on record reaches
245.3 GW. Across the whole record the shortfall rises from 470 TWh to 1,751
TWh, and every one of the forty years still falls short — including after the
Committee is handed both better turbines and its own demand flexibility.

**The one number that moves a lot on an assumption:** granting that flexibility
(32.55 GW, moved within a day, across all demand) drops the 2010 peak from 217.8
to 185.3 GW. That is the Committee's flexibility, **not managed charging**: with
every vehicle on the overnight profile the 2010 peak is 211.8 GW, and with
charging spread flat it is 165.4 GW. Any peak figure from this file is quoted as a
range with the charging and flexibility assumptions named, never as a point. Pinned in
`grid-adequacy/tests/acceptance_montford_2010.rs`.

## A2. NESO's Future Energy Scenarios 2025, "Electric Engagement"

Two scenarios, 2035 and 2050, encoding the most electrified of the four pathways
NESO published in its 2025 Future Energy Scenarios. Sourced from NESO's own
published data tables — a specific, checksummed edition of the electricity
supply table, fetched July 2026 under NESO's open data licence, which permits
redistribution with attribution.

### FES 2035

*Source file: `scenarios/fes2025-ee-2035.toml`*

Demand of 450.1 TWh, met by 67.5 GW of offshore wind, 38.6 GW of onshore wind
and 62.1 GW of solar. The firm fleet is more varied than the CCC's: 5.5 GW of
nuclear, 12.9 GW of unabated combined-cycle gas, 7.2 GW of gas with carbon
capture, 7.1 GW of open-cycle gas and engines, 4.2 GW of biomass with carbon
capture, 1.2 GW of unabated biomass, 3.7 GW of waste, 2.0 GW of hydro and 1.0 GW
of hydrogen turbines. Storage is 32.6 GW of batteries holding 45.9 GWh and
8.6 GW of longer-duration storage holding 89.4 GWh.

The question is the same as the CCC's: how does this fleet fare under a real
weather year. Two files, one pathway, so the two published visions of the same
decade can be set side by side.

Its declared limitations are worth reading in full, because the 2035 file is
where the whole future-fleet convention set is written down once and then cited
by the others. The interconnectors — 20.6 GW of them — are described in the file
but switched off, because assuming firm imports at nameplate is precisely the
assumption that fails when a blocking high becalms Britain and the near
Continent together. That is deliberately pessimistic, and every shortfall
finding carries it. Every piece of firm plant runs at nameplate all year with no
outage modelling, which is deliberately optimistic. Tidal (1.7 GW) and
geothermal are excluded because no output profile exists for them. Demand-side
response and vehicle-to-grid are excluded because NESO publishes no
power-and-energy pair for them. Gas with carbon capture carries no fuel cost,
because no citable cost chain for it exists. And the hydrogen turbines run on
unlimited free fuel — a small problem at 1 GW, a large one in 2050.

### FES 2050

*Source file: `scenarios/fes2025-ee-2050.toml`*

Demand of 784.7 TWh, three times 2024, met by 96.4 GW of offshore wind, 50.7 GW
of onshore and 100.9 GW of solar. Nuclear rises to 21.6 GW, of which 12.7 GW is
small modular reactors. Gas with carbon capture reaches 26.6 GW, and hydrogen
turbines 27.5 GW — this pathway's deep backup. Storage is 40.4 GW of batteries
holding 60.3 GWh, plus 16.6 GW of longer-duration storage holding 223 GWh.

Unlike the CCC, NESO counts its 81.9 TWh of grid-connected electrolysis as firm
demand that must be served. That makes NESO's headline demand look far larger
than the CCC's when it is not; it also makes this scenario harder on itself than
the CCC one, since electrolysis that could in reality be interrupted here has to
be met.

The defect that matters here is that 27.5 GW of hydrogen turbines and 26.6 GW of
gas with carbon capture between them are the backbone of the firm fleet, and
neither has a fuel chain, a fuel cost or a supply constraint in the model. In the
pinned run they generate 18.2 TWh and 87.9 TWh respectively. That is 106 TWh of
free, unconstrained, unpriced generation propping up the pathway.

## A3. The Royal-Society-style storage scenarios

Four scenarios, all running against the full 1985–2024 weather record. These are
not an encoding of anyone's published fleet. They are a deliberately austere
experiment in the style of the Royal Society's 2023 report *Large-scale
electricity storage*: wind, solar and hydrogen storage, and nothing else. No
thermal plant, no imports, no other supply of any kind. Every unit of electricity
comes from wind or sun directly, or out of the hydrogen store, or is not
delivered. The simulator's solver then finds the smallest hydrogen store that
gets through all forty years without a single unserved half-hour.

Demand is about 570 TWh a year, the electrified-future level the Royal Society
worked with. The store is rated at 100 GW in each direction, deliberately
generous so that the store's *size in energy terms* is what binds rather than
its power rating, with a round-trip efficiency of 0.40 — roughly 74 per cent
electrolysis multiplied by 54 per cent reconversion.

The three unheated files differ only in how much wind and solar is built:

| File | Offshore / onshore / solar | Supply as a multiple of demand | Minimum store |
|---|---|---|---|
| `royal-society-37y-lean.toml` | 168 / 56 / 140 GW | ~1.35× | 58.4 TWh |
| `royal-society-37y-mid.toml` | 204 / 68 / 170 GW | ~1.64× | 28.3 TWh |
| `royal-society-37y.toml` | 240 / 80 / 200 GW | ~1.92× | 23.9 TWh |

and a fourth point, at 0.60 times the headline fleet, is infeasible at any store
size: annual supply no longer covers annual demand once conversion losses are
paid. That cliff, and the violence of the curve above it — infinite, then
58 TWh, then 24 TWh, across a narrow band of overbuild — is the finding. No
single point on it means much.

The Royal Society sized its own supply at 1.23 to 1.40 times demand, so the
**lean** file is the genuinely comparable one, and the headline file overbuilds
about 40 per cent beyond the Society's range. Anyone quoting these against the
Society's published 60–100 TWh headline must convert units first: theirs is
measured on the hydrogen side under asymmetric per-leg efficiencies, ours on a
symmetric convention, and the two differ by 15 to 20 per cent. On a like-for-like
delivered-electricity basis the lean point (about 37 TWh) sits inside the
Society's band (33–55 TWh).

The **heated** variant (`royal-society-37y-heated.toml`) is the same system with
electrified heating added properly: 410.5 TWh of delivered heat a year, half of
it electrified, split 70 per cent air-source heat pumps, 20 per cent
ground-source and 10 per cent district geothermal, with efficiencies that vary
with a real population-weighted temperature series. This is the only scenario in
the entire set where a cold year raises demand. It exists for the heating-mix
analysis, and it carries a blunt warning: the 100 GW store rating that was
"generously" sized for the unheated files is *not* enough here. Heated peak
residual demand reaches 113 GW, so the solver cannot find any feasible store at
100 GW. Analysis runs therefore use a declared 200 GW rating on both ends of
every comparison, and the infeasibility at 100 GW is reported as a finding rather
than quietly patched.

Standing caveats on all four: there is no within-day behavioural heating profile,
so portfolio comparisons are lower bounds; the non-heat part of demand is still
2024's shape tiled across the record; and the building stock is assumed
identical in every weather year.

## A4. The government's Clean Power 2030 plan

Three scenarios, all against the full forty-year weather record, encoding the
generation fleet in the Clean Power 2030 Action Plan — DESNZ's published capacity
ranges where a range exists (midpoints are taken), NESO's "Further Flex and
Renewables" pathway where only NESO publishes a number. Assembled July 2026.

The fleet is the same in all three: 46.5 GW of offshore wind (about three times
2024), 28 GW of onshore, 46 GW of solar, 35 GW of unabated gas, 3.5 GW of
nuclear, 4.0 GW of biomass, 1.9 GW of hydro, 25 GW of batteries holding 48.9 GWh,
and 2.8 GW of pumped hydro holding 23.9 GWh. Demand is 287 TWh, only about
10 per cent above 2024.

What differs between the three is the transmission network, and that is the
entire point of the exercise: the plan's fleet, forty years of weather, and
three different grids — the wire we have, the wire we are buying, and the wire
money cannot buy.

- **`cp2030-3zone-2024wire.toml`** splits Britain into North Scotland, South
  Scotland and England-and-Wales, and constrains flows across the two
  bottlenecks — the intra-Scottish B4 boundary and the Anglo-Scottish B6 — at
  today's actual, observed 2024 day-ahead limits, repeated across all forty
  years. This is the constrained case.
- **`cp2030-3zone-plannedwire.toml`** is identical but raises those two limits to
  the post-reinforcement capabilities the plan assumes: 7,313 MW at B4 and
  15,354 MW at B6, taken from NESO's 2025 Electricity Ten Year Statement. These
  are static planning ceilings, not a claim that flows would ever reach them.
- **`cp2030-gb-copperplate.toml`** removes the internal geography entirely — one
  national zone, no bottleneck of any kind. This is the de-bottlenecked
  comparator, and the difference between it and the other two is the measure of
  what the wires cost the system in energy terms.

The declared limitations are substantial. Pumped hydro is frozen at today's
fleet, because the plan publishes long-duration storage only as an unsplittable
4–6 GW aggregate of four different technologies — which understates 2030 storage
and therefore overstates constrained and curtailed energy, conservative for a
"the wires are too small" headline but a real thumb on the scale. Where a
generator is sited is inferred, for everything except wind, by scaling today's
regional pattern up to the plan's national totals — a stated assumption of siting
inertia, not evidence. The demand figure of 287 TWh is the plan's narrower
"consumer electricity demand" boundary; NESO's own workbook has a broader figure
of 315 TWh, and the gap is a definitional wedge, not an error in either. And the
files explicitly forbid one tempting analysis: because flows across the two
boundaries clear in a single pass and the boundaries share a hub, the model
cannot cleanly attribute an effect to B4 as against B6. Direction and totals are
quotable; a decomposition is not.

---

# B. The 2024 validation family

Six scenarios describing the year that actually happened. Their purpose is not
prediction but calibration: they exist so that the engine's answers can be
checked against Elexon's published output, and so that the conventions used in
the future-fleet scenarios are conventions that have been shown to reproduce
reality when reality is available.

## The single-zone reference

*Source file: `scenarios/gb-2024-reference.toml`*

Britain's actual 2024 fleet: 30 GW of combined-cycle gas and 1 GW of open-cycle,
5.9 GW of nuclear, 3.5 GW of biomass, 2 GW of coal, 1.9 GW of hydro, 14.7 GW of
offshore wind, 14.4 GW of onshore and 18.7 GW of solar, with 2.8 GW of pumped
hydro and 4.7 GW of batteries, and all ten interconnectors at nameplate (Greenlink
was still commissioning through 2024 and is carried at zero availability).
Demand is 261.8 TWh. Every capacity carries a citation — RenewableUK's wind
database, DUKES, the World Nuclear Association's UK profile, Modo Energy's
battery buildout report — and each is cross-checked against the maximum
half-hourly output Elexon actually recorded.

Rather than assume availability, the file calibrates it against what plant
actually produced: nuclear carries a month-by-month profile reflecting the 2024
outage pattern, biomass a flat 61 per cent, hydro 21 per cent. Coal is windowed
to zero from October, because Ratcliffe-on-Soar closed on 30 September 2024 and
the file format has no way to express a mid-year closure.

Four "wedges" close the gap between the published ledgers and the physical
system, and the file is careful about all four: about 5.9 TWh a year of station
transformer load that sits on the supply side of the official ledger but must
still be generated; 0.6 TWh of pumped-storage round-trip loss; the coal closure;
and 3.35 TWh of miscellaneous small generation with no fleet entry, carried as a
must-take supply trace. That last one is load-bearing — without it the annual
gas figure misses its validation gate.

Two declared frailties. The scenario carries pumped storage twice — once as the
observed 2024 flows and once as an active store — which is harmless here (the
store never moves) but is a trap for anyone deriving a future scenario from this
file or running it under a perfect-foresight optimiser. And the file notes that
its availability figures are calibrations to observed output, not engineering
data: they reproduce 2024 but should not be read as statements about how often
plant is actually available.

## The zonal variants

Four scenarios progressively add geography, each one built to answer a specific
objection to the one before.

**Two zones** (`gb-2024-2zone.toml`) splits Scotland from England and Wales, with
the Anglo-Scottish boundary as the single constrained link. Rather than assume a
capacity, it uses the observed half-hourly day-ahead limit that NESO actually
published in 2024, and it validates against three independent anchors: the
observed boundary flows, the 17 TWh of Scottish exports in the official Energy
Trends outturn, and how often the boundary was at its limit (23.6 per cent of
half-hours). Demand is split flat, Scotland 10.1 per cent, from Energy Trends
consumption shares. The file states its own ceiling: this geometry sees only one
boundary, so anything it says about Scottish constraint is a lower bound.

**Three zones** (`gb-2024-3zone.toml`) is the answer to that. It splits Scotland
in two and adds the intra-Scottish boundary — the tighter, more often binding
upstream gate that throttles roughly 7 GW of northern wind, and the one that cost
four times as much as the Anglo-Scottish boundary in 2024. Generators are placed
by grid reference from the renewable planning database; Peterhead's gas station
goes north, Torness nuclear south. The file carries six binding obligations,
written to stop the model being tuned into unfalsifiability: the demand split and
the wind partition are fixed before any run and never adjusted to reproduce the
observed flows, because unlike the Anglo-Scottish boundary the intra-Scottish one
has no independent annual outturn to check against. The consequence is stated
frankly — the intra-Scottish boundary is honest for direction and for how often
it binds, but its magnitude is a wedge budget, not a measurement.

**Five zones** (`gb-2024-5zone.toml`) leaves Britain as one zone but models five
external markets — France, a combined Germany-Belgium-Netherlands region,
southern Norway, western Denmark and the all-island Irish market — so that
imports respond to scarcity instead of being replayed from the record. External
demand comes from ENTSO-E's published actual load; external plant availability is
calibrated against ENTSO-E's published generation; each zone's unmodelled
generation and non-British trade is closed with a single annual constant. The
declared weaknesses are specific and honest: France's offshore wind capacity in
the official register is stale, so the real end-2024 fleet is used instead;
Ireland's onshore wind register is stale in the same way; Ireland has no solar
entry at all because no anchor exists for it; and Norway's hydro is modelled as a
single budgeted plant on weekly energy allowances derived from observed output,
which ignores pumping.

**Eight zones** (`gb-2024-8zone.toml`) joins the three British zones to the five
external ones. It exists to answer one question: does the finding that Britain
could export large volumes at times of surplus survive when northern wind has to
cross the measured Scottish constraints to reach the interconnector landing
points? The geography is load-bearing — the Norwegian link lands at Blyth, south
of the Anglo-Scottish boundary, so Norwegian trade cannot relieve that boundary
at all; the Moyle link to Ireland is southern Scotland's only external outlet.
Its stated bias is that borders clear in a single pass with no second sweep, so
exports drain England and Wales after the Scottish boundaries have cleared, which
under-wheels northern surplus and therefore *overstates* the constraint effect.
And it repeats the pumped-storage double-count warning in strong terms: harmless
under the current dispatch rule, and asserted to be so by test, but a
perfect-foresight run would wake both copies of the same physical assets.

## The benign-year battery scenario

*Source file: `scenarios/gb-2024-benign-battery.toml`*

The odd one out: a synthetic fleet, not a description of anything real, built
deliberately as a straw man. A plausible near-term Britain — 30 GW of gas, 6 GW
of nuclear, and wind and solar at roughly double the end-2024 fleet (40 GW
offshore, 25 GW onshore, 35 GW solar) — with no imports, no outage derating and
every simplification chosen to be generous. Run against the single, benign 2024
weather year, that fleet falls short in just three spells totalling 33 half-hours
and 19.1 GWh, the deepest of them 2.5 GW. A 3 GW battery with twelve hours of
storage — 36 GWh, about seventy minutes of average British demand — clears all of
it.

The point is to reproduce, faithfully and on its home turf, the claim that a few
days of storage is enough; and then to set it against the forty-year
Royal-Society-style runs, where the same reasoning collapses. The fleet is the
implementer's own construction and is declared as such: only the gas and nuclear
figures are sourced, the renewables are simply doubled, and no part of it is a
published pathway.

---

# C. Cross-cutting deficiencies

These are the faults that run across scenarios. They matter more than anything in
the sections above, because they are the ones that survive when a reader stops
looking at any single file.

## 1. The deep backup fleet has no fuel cost and no fuel limit

Both 2050 pathways lean on a large fleet of low-carbon dispatchable plant — gas
with carbon capture, or hydrogen turbines, or some unpublished mixture. In the
CCC's 2050 system that fleet is 38.28 GW, which is 68 per cent of all firm
capacity in the scenario. In NESO's it is 27.5 GW of hydrogen turbines plus
26.6 GW of gas with carbon capture.

In this model that plant has a capacity and nothing else. No fuel chain, no fuel
cost, no supply constraint. It runs whenever it is called, indefinitely.

The consequence is measurable. In the pinned CCC 2050 run that fleet generates
**79.1 TWh a year**, a load factor of 27 per cent. (Before the wind-data repair
described in defect 3, it generated 92.0 TWh.) The CCC's own figure for the same
plant is **47.65 TWh**, a load factor of 14 per cent — and when the Committee
costs it, it assumes 20 per cent "for illustrative purposes". So the model leans
on that plant considerably harder than its author does, and pays nothing for it.

Three further points make this worse than a simple over-run:

- **The benefit is taken twice.** If the fuel is hydrogen, it is made from the
  89 TWh of surplus electricity that the scenario has already removed from firm
  demand on the grounds that it is interruptible. The model frees the generation
  that would have served that load, and then burns the resulting fuel for free.
- **It contradicts the scenario's own isolation.** The scenario declares Britain
  self-sufficient in electricity, with every interconnector switched off. At
  79 TWh the fuel required is a large fraction of — and at the earlier 92 TWh
  exceeded — the UK's entire projected 2050 low-carbon hydrogen production of
  101 TWh, which must also serve industry, shipping and heat. Either way the fuel
  is imported. The model declares electrical autarky while relying on an
  unlimited imported fuel chain, and says so nowhere.
- **The constraint that matters is published and unused.** The CCC publishes
  5–9 TWh of hydrogen storage, and says the range exists precisely *because* the
  gas-CCS/hydrogen split is unresolved. A store that size, after conversion
  losses, is a few days of full output — against a longest continuous
  residual-demand period in the Committee's own stress test of around eighteen
  days.

There is an open change proposal to give this plant a declared, windowed fuel
budget; it has not been implemented. Note that 47.65 TWh is a *benchmark*, not a
cap: it is the output of the CCC's own co-optimisation in an average weather
year, and capping there would forbid the plant to do in a cold year what the
Committee's own model would let it do.

## 2. Demand does not respond to temperature

**Fixed for the CCC 2050 forty-year run** — see
`scenarios/ccc-cb7-bp-2050-40y-heated.toml` above, which is now the file the
Montford question is asked of. It remains true of everything else below, and
of the unheated forty-year file kept alongside it as the comparison.

In the CCC and NESO scenarios, and in the unheated forty-year CCC run, demand is
2024's half-hourly shape scaled up by a single constant. A cold year raises no
heating load. In a system where most heat is electric, this removes precisely the
correlation that makes such a system fragile: the coldest, stillest, darkest
spells are simultaneously when wind output collapses and when demand should
spike, and here only the first half is modelled.

The Royal Society "heated" scenario models this properly, with heat pump
efficiencies varying against a real temperature series, and the CCC 2050
forty-year heated scenario now does the same on the CCC's own published heat
electricity. Those two are the only scenarios in the set that do.

An independent audit of the CCC encoding found the effect is subtler than the
file headers claim. The aggregate peakiness of the borrowed 2024 shape is
actually about right — its peak-to-average ratio is 1.594, against 1.603 for
NESO's fully reprofiled, heat-and-EV-dominated 2050 year. What is wrong is the
*tail*: a 2024 shape carries almost no heat-pump temperature signature, so the
extreme hours are far too mild relative to the mean. Stating this as a general
"the peak is too low" caveat, as some headers do, misdirects. The error is
concentrated in exactly the hours the analysis is about.

## 3. The wind data fault, now half-corrected — and the two groups are no longer comparable

The 2024 wind and solar output series used throughout this project were scaled to
match what Britain actually delivered in 2024. What Britain actually delivered
already has curtailment subtracted. The simulator then curtails again. The same
energy is discarded twice.

That is the right thing to do when the object is to reproduce 2024. It is wrong
for a future system, where curtailment is the model's job to compute.

**The CCC pair and the forty-year CCC run have been moved onto corrected,
physical output data. The FES, Royal Society and Clean Power 2030 scenarios have
not.** Those two groups are therefore currently being compared on different
bases, and any chart placing a CCC result beside a FES or Clean Power 2030 result
is comparing unlike with unlike. This should be stated plainly wherever such a
comparison appears.

The size of the correction, by scenario:

| Scenario | Extra wind and solar energy | Applied? |
|---|---|---|
| CCC 2035 | +28.8 TWh/yr | yes |
| CCC 2050 | +51.1 TWh/yr | yes |
| FES 2035 | +26.2 TWh/yr | no |
| FES 2050 | +39.1 TWh/yr | no |
| Royal Society (headline and heated) | +96.9 TWh/yr | no |
| Royal Society mid | +82.4 TWh/yr | no |
| Royal Society lean | +67.8 TWh/yr | no |
| Clean Power 2030 (all three) | ≈ +18.3 TWh/yr | no |

At the CCC's 2050 capacities the correction breaks down as offshore wind
+44.3 TWh, solar +10.4 TWh, and onshore wind *down* 3.6 TWh — onshore moves the
other way because its calibration factor was above one. On the CCC 2050 run the
effect was a 22 per cent fall in unserved energy and a 13 TWh fall in how hard
the deep backup fleet had to work.

One honest caveat travels with the fix. The calibration factor being removed is
not purely curtailment: the project's own data note attributes it to curtailment
*and* to offshore capacity commissioned during 2024 being measured against a
year-end denominator *and*, for solar, to a missing panel-tilt model. No source
splits those three. So the whole factor is carried as an upper bound on
over-correction — up to 54.7 TWh a year at the CCC's 2050 capacities could be
spurious. That runs in the opposite direction to the defect being fixed, and is
smaller than it, but it is real.

## 4. Future systems are modelled with 2024 hardware

Even with the correction above, every wind and solar output series in every
scenario is derived from 2024 turbines, on 2024 sites, with a 2024 power curve. A
2050 offshore turbine is taller, better sited, and shaped for a different part of
the wind distribution. The Committee's own implied 2050 offshore load factor is
around 46.5 per cent; the corrected physical series gives materially less.

The residual gap is roughly **97 TWh a year** at the CCC's 2050 capacities. Its
direction is unambiguous: it makes the pathway look worse than it should. Closing
it requires modelling future turbine specifications, which is proposed and not
implemented.

This is the single largest reason a shortfall finding cannot yet be published
from these scenarios as they stand. There is a cheaper test available: run the
analysis with a declared bookend at the Committee's own implied load factors, and
if the system still falls short when granted that optimistic performance, the
turbine question is closed.

*A documentation inconsistency to be aware of:* the change proposal's task list
still states this gap as 102 TWh while its own design note corrects it to 97 TWh
(offshore 78.6 TWh plus the other technologies). The scenario headers say 97. The
102 figure is stale.

## 5. The CCC's own demand flexibility is excluded entirely

The Committee's 2050 pathway includes 32.55 GW of smart demand flexibility at
peak (22.0 GW at 2035). It is left out of the model completely, on the grounds
that it is published as a peak-power figure with no matching energy volume, and
inventing one would be worse than excluding it. The magnitude is named in the
file, and the exclusion is declared as unfavourable to the pathway.

That declaration does not survive inspection, for the reason set out under
defect 2. 32.55 GW is 26 per cent of the scenario's constructed peak of about
126 GW — more than nuclear, biomass-with-capture and other generation combined.
But the demand shape the model borrowed from 2024 is *already* about as flat as
NESO's fully modelled 2050 shape, and NESO's shape is flat *because* it assumes
exactly the kind of smart flexibility that has been deleted here. The model has
borrowed a flattened shape and then removed the mechanism that flattens it. The
two declared biases do not cancel; they are two halves of one inconsistency.

There is a further, unexamined question sitting underneath: the Committee never
publishes how much of that 32.55 GW is demand *shifted* to another hour and how
much is demand *shed*. In the weather that matters, the distinction is the
difference between flexibility and rationing.

## 6. Other material defects

**Network losses are missing, and the demand target is wrong.** The independent
audit found that the CCC's 2050 fleet must serve about 866.6 TWh on the
Committee's own energy balance, while the scenario asks it for 692.0 TWh. That is
a 25 per cent under-load, not the 13 per cent the file declares, and the losses
wedge alone is somewhere between 54 and 86 TWh depending on which loss rate is
used. Worse, two internally consistent CCC datasets disagree about it: one sheet
implies 85.55 TWh of 2050 network losses, another publishes 105.77 TWh in a
Sankey diagram that balances exactly. They also disagree on electrolysis (89
against 72.40 TWh) and on end-use demand (692.03 against 677.15 TWh). This is
unresolved and blocks several other corrections.

**Every interconnector in every future-fleet scenario is switched off.** The
capacity is recorded — 20.9 GW for the CCC at 2035, 27.9 GW at 2050; 20.6 and
24.4 GW for NESO — but nothing flows. The reasoning is sound (assuming firm
imports at nameplate is exactly the assumption that fails in a European-wide
blocking high) but it is a large, one-sided assumption, and unserved energy in
these runs includes energy that imports might in practice have served. There is
an open proposal to replace the on/off treatment with a duration-based rule.

**No plant ever breaks down.** Every firm generator in every future-fleet
scenario runs at nameplate for all 8,760 hours, with no outage model whatever.
The only exceptions are hydro, which carries a physical run-of-river energy
limit, and the 2024 validation scenarios, which calibrate availability against
observed output. This is strongly favourable to every pathway.

**The CCC's numbers are UK-wide and are run as if they were Great Britain.**
Northern Ireland — about 3 per cent of UK electricity demand, and on the Irish
synchronous system — cannot be separated from any published CCC table. The file
carries the UK figures unadjusted rather than inventing a deduction, so demand
and fleet are both overstated by roughly 3 per cent and the ratio between them is
roughly preserved.

**The two 2050 pathways define demand differently and their headlines are not
comparable.** The CCC excludes 89 TWh of surplus-driven electrolysis from its
692 TWh; NESO includes 81.9 TWh of electrolysis as firm load in its 785 TWh. The
apparent 93 TWh gap is almost entirely definitional; on the same basis the two
are about 781 and 785 TWh.

**Storage volumes carry the published rounding.** The CCC publishes its storage
as rounded integers — batteries "35 GW / 139 GWh", medium duration "7 GW /
433 GWh" — and no machine-readable series exists behind them. Those integers are
carried as published, so any storage-sensitive result inherits the rounding.

**Every store in every scenario starts full, and nobody chose that.** It is a
default. The storage diagnostics baseline also found that 21 individual store
instances across the committed scenarios never move at all during their runs — so
no claim about storage can rest on those runs. In the CCC 2050 run, storage meets
1.1, 3.4 and 2.3 per cent of residual demand across three duration bands, against
the Committee's own published 16.7, 18.9 and 14.4 per cent. Not a like-for-like
comparison, but not merely a difference of definition either.

**The forty-year runs repeat one calendar year's demand across all of them,** so
weekdays and weekends fall on the wrong dates in every year but 2024. A named,
standard caveat, but it is there in every multi-year scenario.

**The Clean Power 2030 storage assumption is deliberately conservative.** Pumped
hydro is frozen at today's fleet with no long-duration build-out, because the
plan publishes long-duration storage only as an unsplittable four-technology
aggregate. That understates 2030 storage and pushes constrained and curtailed
energy up — which happens to point the same way as the study's headline, and
should be declared whenever it is quoted.

**One scenario runs without prices.** The CCC 2050 scenario has no priced
technology anywhere in its stack (no gas remains in 2050), and the pricing layer
has nothing to bound the price of a half-hour with unserved energy. The
command-line tool writes its dispatch and records `[results.pricing] skipped`
with the reason. Until December 2026 it wrote nothing and exited with an error.

---

# D. Provenance that could not be established from the repository

These are findings in their own right.

1. **The Royal Society scenarios' three capacities and their 570 TWh demand
   level.** The capacities (240 / 80 / 200 GW and the two scaled variants) are
   described in the file itself as "an RS-comparable assumption... chosen by the
   implementer and flagged for refinement in review" — they are not the Society's
   published numbers. The 570 TWh demand level is described as "the RS study's
   electrified-future level", and the run report records that the Society used an
   AFRY 2050 electrified-heating profile, but no page citation for the 570 TWh
   figure exists anywhere in the repository. The run report states that page
   references live "in the project transcript", which is not committed. The
   Society's *results* (60–100 TWh of storage, 1.23–1.40× supply sizing, the
   1.234× feasibility threshold, the 2009–11 binding weather) are verified against
   the published report; the *inputs* used here are not traceable to it.

2. **The 6.7 GW Anglo-Scottish planning capability** used as the fallback when
   NESO posted no constraint. The file records that this is cited to a
   JavaScript-rendered NESO page that was never pinned to a fetchable artefact,
   and that the review condition requiring a citable source **remains open**. The
   sensitivity is small — it applies to 116 of 17,568 half-hours — but the
   citation does not exist.

3. **The gas-CCS / hydrogen split inside the CCC's low-carbon dispatchable
   bucket** is genuinely unpublished. So is the split of the CCC's 2035 unabated
   gas between combined-cycle and open-cycle plant, which is borrowed from NESO's
   contemporaneous estimate and labelled as a cross-pathway construction. And so
   is the split of the CCC's 32.55 GW of demand flexibility between load shifted
   and load shed.

4. **The benign-year battery fleet is invented,** and says so. Only its gas and
   nuclear capacities are sourced; the wind and solar figures are simply double
   the end-2024 fleet. It is a straw man by design, which is fine, but it is not a
   published pathway and should never be cited as one.

5. **The forty-year CCC scenario is not under version control** and its own
   one-line description is stale, still claiming it runs against 2024 weather.

6. **The residual turbine gap is stated inconsistently** across the repository —
   97 TWh in the scenario headers and the design note, 102 TWh in the change's
   task list. 97 is the corrected figure.
