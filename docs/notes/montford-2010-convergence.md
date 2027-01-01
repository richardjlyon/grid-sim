# The convergence account — our replication against Montford's claim

**Written 2026-07-27, rewritten the same day once vehicle demand was
modelled.** Every figure is pinned in
`grid-adequacy/tests/acceptance_montford_2010.rs`. The claim under test is
transcribed in `docs/notes/montford-2010-claim.md`.

---

## 1. The verdict

**The finding replicates, and we now exceed his number.**

He ran one weather year through his own dispatch model and found the Climate
Change Committee's 2050 electricity system fails. We ran forty through ours
and found it fails in **every one of them** — and it still fails in every one
of them after the pathway is handed both of the major advantages our encoding
withholds from it.

On his headline figure of a 2010 peak "over 200 GW", we reach **217.8 GW**.
The worst year in the record reaches 245.3 GW. His figure sits inside our
range and below our central case.

**But the range is wide, and it is wide for one reason.** Grant the Committee
its own demand flexibility and the 2010 peak falls to 185.3 GW. Withhold it and
the peak is 217.8 GW. How people charge cars matters as much: with the same
vehicles and no other flexibility, charging overnight gives 211.8 GW and charging
spread flat gives 165.4 GW. **Neither model states its assumption.**
(Corrected December 2026: this paragraph had put the 185.3 GW down to charging.)

## 2. The adequacy result

CCC CB7 Balanced Pathway 2050 fleet, 1985–2024 half-hourly, continuous. The
two files differ only in whether demand responds to weather.

| | record shortfall | 2010 | 2010 rank | years short |
|---|---|---|---|---|
| wind and sun only | 470 TWh | 18,815 GWh | 3rd of 40 | 40/40 |
| **+ cold, losses, vehicles** | **1,751 TWh** | **79,434 GWh** | **1st of 40** | **40/40** |

2010's shortfall more than quadruples, its hours short go from 1,005 to 2,110,
and its deepest half-hour from 58.1 to 142.6 GW. **It becomes the worst year in
the forty-year record.** Montford picked the right year, and for the right
reason: it was cold *and* still, and a model that sees only the stillness sees
half the problem.

The runner-up is 1987 at 72,031 GWh. A critic arguing 2010 was cherry-picked
must also explain 1987, 1985 and 1991.

## 3. The pathway granted its own advantages

The two largest corrections available to it, run as bookends rather than built
(`openspec/changes/REGISTER.md` promotion rule).

| | record shortfall | 2010 | 2010 peak | years short |
|---|---|---|---|---|
| as encoded | 1,751 TWh | 79,434 GWh | 217.8 GW | 40/40 |
| + demand flexibility, 8 h window | 1,473 | 71,699 | 188.2 | 40/40 |
| + demand flexibility, 24 h | 1,044 | 58,324 | 185.3 | 40/40 |
| + demand flexibility, 48 h | 1,026 | 57,670 | 185.3 | 40/40 |
| **both: 2050 turbines + flexibility** | **559** | **35,312** | **185.3** | **40/40** |
| full firm interconnection, 27.9 GW | 495 | 27,106 | — | **40/40** |

**Every year still fails.** That is what makes the conclusion robust, and it is
why the remaining corrections in `openspec/changes/` stay caveats rather than
becoming work.

Two findings inside that table matter more than the totals.

**Flexibility helps more than it used to, and still nowhere near enough.**
Before vehicles were modelled, 32.55 GW of flexibility removed under 6% of the
shortfall — the holes were longer than the window had trough to give. With
vehicles in it removes about 40%, because charging is genuinely shiftable in a
way heating is not. It is the strongest single card the pathway holds, and the
system still fails in all forty years with it played.

**The turbine shape matters more than the turbine improvement.** At identical
annual energy, a tail-weighted uplift removes far more shortfall than a flat
one. Any single "better turbines will fix it" number is an artefact of an
unstated shape assumption.

## 4. The peak, and what flexibility is worth

| | 2010 peak |
|---|---|
| wind and sun only | 139.3 GW |
| + cold | 152.0 |
| + network losses | 168.7 |
| **+ vehicles, unmanaged charging** | **217.8** |
| + vehicles, with the Committee's flexibility | 185.3 |
| Montford | "over 200 GW" |
| our record peak, 1987 | 245.3 |

**This is the most important thing in this note.** The 2050 peak has two
answers about 33 GW apart, and the difference is whether the Committee's 32.55 GW
of demand flexibility is granted, moved within a day across all demand. Vehicles
charge on arrival home in both. (Corrected December 2026: this had been described
as the effect of managed charging, which the model puts at 211.8 GW.) Montford's thread does not say which he assumed, and until it does the
two figures cannot be reconciled precisely — only bracketed.

The vehicle quantum itself is not in doubt. The Committee publishes surface
transport by subsector at 2050, and the road-vehicle share is transcribed, not
estimated: car 87.4279, van 27.7982, HGV 28.7561, bus 4.8461, motorcycle 0.4296
TWh. Heavy goods are included because the Committee's own data settles it —
they draw zero hydrogen in this pathway, so its heavy fleet is battery-electric.
Rail (10.7430) and other surface transport (2.8379) are excluded: electrified
track is not a battery.

The cold-weather consumption curve is the GB-specific response function of
Wu & Zhu (2025), *iScience* 28:113328, taken from the authors' own CC BY 4.0
deposit and averaged over the 233 published grid cells covering Britain.

## 5. Are the two experiments comparable?

Three checks, all measured.

**Run construction: yes.** His is a single year; ours reads 2010 out of a
continuous forty-year run. Run standalone, 2010's shortfall changes by −0.5%
and its deepest half-hour not at all.

**Firm capacity: he is more generous than we are.** He puts the Committee's
firm generation at "75 GW or so". We measure 56.05 GW. He is probably counting
interconnectors or storage discharge, which we deliberately exclude. **On this
point his account flatters the Committee relative to ours**, which cuts against
any charge that he stacked the deck.

**Method: we agree, independently.** His stated method — hold annual demand at
roughly the Committee's own figure and let temperature drive its shape — is
what this project built, arrived at from the Committee's published subsector
decomposition rather than from his description.

## 6. What still runs in the Committee's favour

All declared, all making the system look better than it should:

- **Non-residential building heat** stays weather-blind. The Committee
  publishes no separate figure.
- **No within-day occupancy profile** on heating, so daily peaks are lower
  bounds (`docs/notes/within-day-heat-shaping-decision.md`).
- **No outage or forced-availability model**: every plant is available unless a
  declared schedule says otherwise.
- **Interconnectors are switched off entirely** — 27.9 GW at zero
  availability. This runs the *other* way, hard, and it was the strongest
  attack available on this study. **It has now been measured, and the
  assumption is not load-bearing.** Hand the pathway the full published
  capacity as firm supply in every half-hour of forty years — no outage, no
  correlated European scarcity when the same anticyclone sits over both sides
  of the cable, no export obligation — and every weather year still falls
  short: 495 TWh unserved across the record, 27,106 GWh in 2010 over 744
  hours. That is a ceiling on what interconnection could contribute, not an
  estimate of what it would.

And two more against the pathway, which must travel with every quoted figure:

- **No vehicle-to-grid**, so the fleet cannot support the system in a lull.
- **A passenger-car derating curve applied to heavy goods**, which likely
  overstates their cold response.

## 7. The finding that is not about the model

Calibrating the heat load surfaced an inconsistency in the Committee's own
figures. Its energy-flow diagram puts the heat lifted from air and ground by
**every heat pump in the entire 2050 economy** at 176.76 TWh. At the efficiency
its own numbers imply, **residential heating alone requires 165.7 TWh**, and it
separately claims 53.83 TWh of industrial heat-pump output needing roughly 36
TWh more.

Three readings: its building-heat efficiency is lower than our curves give
(meaning more resistance heating, meaning a worse peak); or the 176.76 TWh
figure does not mean what it appears to; or the published figures do not
reconcile. Two of the three make its system look worse than we model it.

## 8. How to say it

> Montford's finding replicates. Run the Climate Change Committee's own 2050
> electricity system against the weather of 2010 — cold as well as still, with
> heating and vehicles both responding to temperature — and it fails badly. Run
> it against all forty years on record and it fails in every one of them. It
> still fails in every one of them after being handed both the better turbines
> its own pathway implies and the whole of its own demand flexibility.
>
> On peak demand we reach 218 GW in 2010 against his "over 200", and 245 GW in
> the worst year on record. But that figure falls to 185 GW if vehicle charging
> is assumed to be managed rather than unmanaged — a 33 GW swing on a
> behavioural assumption neither model states. That question is worth settling,
> and it is the first thing we would ask him.
