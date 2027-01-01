# Decision — within-day shaping of the heating overlay

> **SUPERSEDED 19 December 2026** (`heat-profile-disclosure`). The condition
> under "When to revisit" is met: Watson, Lomas and Buswell published measured
> GB daily heat profiles under CC BY 4.0. Every heated scenario now uses them
> (`data/reference/heat-daily-profile.toml`). Kept as the record.

**Decided 2026-07-27. Do not build a within-day heating profile. Declare
the omission, and carry its direction and an order-of-magnitude bound.**

## What is missing

The heating overlay computes each half-hour's heat from that half-hour's
temperature (a degree-hour rule) plus a flat hot-water baseload. It has no
occupancy shaping: no morning rise as households get up, no evening rise as
they come home, no overnight setback. Within a given day, our heat demand
follows only the weather.

Real domestic heating does not. It has two pronounced daily humps, and in a
cold snap those humps land on top of an already elevated baseline.

## Direction

**Our daily peak is a LOWER BOUND.** Adding occupancy shaping can only
concentrate the same daily energy into fewer hours, which raises the peak and
leaves the daily total unchanged. There is no reading in which the omission
flatters our case: it runs in the pathway's favour, and against the finding.

## Why not build it

Because we have no source. The Committee publishes no heating profile, no
degree-day base, no peak heat assumption and nothing about occupancy. Any
profile we wrote would be ours, and it would manufacture peak in precisely
the hours the whole argument turns on. That is the defect that got eleven of
the twelve proposals in `openspec/changes/` demoted: a construction sitting
inside the one part of the calculation that is otherwise transcribed.

The rule this project already applies elsewhere holds here. Where the source
is silent, bracket or declare — never invent a point estimate and never
invent one that helps.

## How big could it be

Today's EV measurement gives the order of magnitude, and it is not small.
Holding the daily energy fixed and changing only the within-day shape moved
the 2010 peak from 168.1 GW (flat) to 214.5 GW (plug-on-arrival) on
120.5 TWh of load — **46 GW from shape alone**. Residential heat is a
comparable 140.1 TWh.

That does NOT mean heating shaping is worth 46 GW. Heat is far more
weather-bound than charging: a cold half-hour genuinely needs heat in that
half-hour, so the scope to concentrate it is much smaller than for a battery
that can be filled whenever it is plugged in. But it establishes that shape
assumptions can dominate quantum assumptions, and that an unshaped heat
profile is a materially soft lower bound rather than a rounding detail.

## What travels with every quoted figure

> The heating overlay carries no within-day occupancy profile. Daily peaks
> are therefore lower bounds. The omission is favourable to the pathway.

## When to revisit

If a published GB domestic heat profile with a stated licence becomes
available, this becomes a bounded, cited addition and should be made. Until
then the honest position is the declared bound.

Reviewed against the alternative of using the 2024 electricity shape's own
intraday signature as a proxy: rejected, because a 2024 shape carries almost
no heat-pump signature (heat pumps were a negligible share of the 2024
fleet), so it would import the occupancy pattern of lighting, appliances and
cooking and label it heat.
