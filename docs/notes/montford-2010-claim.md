# The claim under replication — Montford, 24 July 2026

The public statement this branch exists to test, transcribed so that
every later comparison is made against a fixed target rather than a
remembered one.

**Source.** Andrew Montford (@aDissentient), X thread beginning
`https://x.com/aDissentient/status/2080577872675176801`, 8:56 on
24 July 2026. Public post; quotable. Read 27 July 2026.

## 1. What he says, in his words

Numbered for reference. Each is a direct transcription of one post in
the thread.

> **M1.** "I just put the Climate Change Committee's 2050
> generation/storage fleet into my dispatch model and told it to apply
> 2010 weather conditions (at times, very cold, and with very low
> wind)…"

> **M2.** "With temperatures down to minus 7 in winter, heat pump and EV
> demand soar. But for long periods, there is no wind and no solar
> generation, and only a little storage. Result? The lights go out. We
> would not even be close to safety."

> **M3.** "You'd need a massive fleet of gas turbines on standby, which
> would sit idle for most of the time. Result? Electricity wholesale
> prices at over £1000/MWh."

> **M4.** "The important point to understand here is that the total
> electricity demand over the year is not very different in my model and
> theirs. It's just I consider the effect of temperature on demand and
> they don't."

> **M5.** "They haven't considered peak demand properly. Here's their
> fleet. In a Dunkelflaute, renewables deliver nothing, and after a few
> hours neither does storage."

> **M6.** "You are left with only 75GW or so of firm generation (and
> after NESO cut off the interconnectors last month, their status as
> 'firm' is highly debatable)."

> **M7.** "But this is only 50% higher than current peak demand. There is
> simply no way we are going to electrify society and only increase peak
> demand by 50%."

> **M8.** "In my model, the 2010 peak is over 200GW."

A reader asks whether the model will be released publicly so others can
run it. No answer is in the thread as read.

## 2. The testable quantities

| Ref | Quantity | Value |
|---|---|---|
| M2 | Winter minimum temperature | −7 °C |
| M6 | Firm generation in the CCC 2050 fleet | "75 GW or so" |
| M7 | That firm total, against today's peak | "only 50% higher" |
| M8 | **Peak demand, 2010 weather** | **"over 200 GW"** |
| M3 | Wholesale price consequence | "over £1000/MWh" |
| M2 | Adequacy verdict | "the lights go out… not even close to safety" |

**M8 is the load-bearing number** and the only one stated precisely
enough to converge on or diverge from.

## 3. What his method appears to be, and where ours differs

M4 is the methodological heart of it, and it describes exactly what this
project built on 27 July 2026: hold the annual demand total at the
Committee's own figure, and let temperature drive its shape. On that we
are doing the same thing, arriving independently.

Four differences are known, and every one of them puts our peak BELOW
his:

1. **Electric vehicles.** M2 names "heat pump **and EV** demand". Our
   model has no EV response to temperature at all — EV load sits inside
   the flat 2024 shape. The overlay design exists
   (`docs/notes/d10-ev-overlay.md`, adopted 2026-07-06) but no code was
   ever written. This is the single largest known difference.
2. **Non-residential heat.** Commercial and public buildings stay on the
   flat 2024 shape in ours, because the Committee publishes no separate
   figure for them. At least 20 TWh, plausibly 40–60.
3. **Network losses.** The Committee's 692.025 TWh is consumption-side
   and our scenario transcribes it as such, so the fleet is excused
   roughly 9.9% of its work — about 15 GW at peak.
4. **Within-day shaping.** Our heat overlay is degree-hour driven with a
   flat hot-water baseload and no morning/evening occupancy profile, so
   our daily peak is a lower bound.

One difference runs the OTHER way, and it matters for fairness:

5. **Firm capacity.** M6 puts the Committee's firm generation at "75 GW
   or so". We measure **56.05 GW** — nuclear 10.98 + BECCS 1.29 +
   other generation 5.50 + low-carbon dispatchable 38.28. His figure is
   the more generous of the two; he is probably counting interconnectors
   or storage discharge, which ours deliberately excludes. **On this
   point his account is kinder to the Committee than ours is.**

A sixth difference is structural rather than directional:

6. **Run construction.** M1 describes applying 2010 conditions to the
   fleet — a single year. Our 2010 figure comes from a continuous
   1985–2024 run, so storage enters 2010 carrying whatever the preceding
   twenty-five years left in it. The two are not the same experiment and
   the difference has not yet been measured.

## 4. Where we stood when this note was written

Our first heated forty-year run (27 July 2026, pinned in
`grid-adequacy/tests/acceptance_montford_2010.rs`):

| | Montford | Ours |
|---|---|---|
| 2010 peak demand | "over 200 GW" | 152.00 GW |
| Firm generation | "75 GW or so" | 56.05 GW |
| Adequacy verdict | lights go out | 32,357 GWh unserved in 2010, 1,311 hours short, 82.5 GW deepest |

We corroborate the mechanism and the verdict. We do not reach his peak,
and the 48 GW gap is accounted for by differences 1–4 above, all of
which run one way.

**The target of the work that follows is a defensible number, not his
number.** Each correction is made on its own merits and the result is
reported where it lands. If the honest answer stays below 200 GW, that
is the finding.
