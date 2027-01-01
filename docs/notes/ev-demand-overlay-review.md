# Review — `ev-demand-overlay`

**Adversarial review of a proposal I wrote myself, 2026-07-27.** Written to the
standard the register demands: `openspec validate --strict` passing says the
document is well-formed and nothing else. All twelve of its predecessors
passed and all twelve failed review.

**Verdict: DO NOT BUILD AS WRITTEN.** The finding underneath it is real and
important — EV load is the largest unmodelled driver of peak, and it peaks when
everything else does. Three of the objections below are procedural and one is
substantive enough to change the answer. The change should be reduced to a
measurement first.

---

## 1. It jumps the queue the project set for itself

The register's promotion rule is explicit:

> A caveat becomes work **only** if the bookend runs show the answer is
> marginal — that is, if granting the pathway 2050 turbines and its own demand
> flexibility brings any weather year close to coping.

**Those runs have not happened.** They are task 6 on the current list and they
are still pending. The proposal argues its way around this by reframing the
test as "peak-side change to a peak-side question", which is rhetorically neat
and procedurally invalid. The rule does not have a peak-side exemption.

The reframing is also weaker than it looks. The register's underlying
measurement — 51.1 TWh of extra renewable output moved unserved energy by
1.2 TWh — is about *supply*, and says nothing about whether a *demand*-side
change moves the answer. The proposal borrows the register's authority for a
conclusion the register does not support.

**Consequence:** build the bookends first. If the pathway still fails when
handed 2050 turbines and its own flexibility, this change may never need to be
built at all — which is the register's entire point.

## 2. It does not apply the one lesson the register actually teaches

`demand-flexibility-rationing` is PARKED, and the reason on its front page is
this:

> Its headline deliverable was obtained by measurement in a fifty-line
> diagnostic without building any of it.

That is precisely the situation here, and the proposal does not mention it.
Everything the Montford question needs from EVs — does temperature-driven
vehicle load close the peak gap, and by roughly how much — can be measured the
way the non-residential heat bracket was measured a few hours ago: construct
the variants in memory in a diagnostic example, apply a crude derating, run,
report the spread. No schema version. No engine module. No migration of every
committed scenario. No re-verification of every pinned digest.

If that diagnostic shows EV response moves the 2010 peak by 3 GW, the change is
dead and an afternoon was spent instead of a week. If it shows 30 GW, the
change is justified and now has a measured magnitude to justify it with —
which the proposal currently lacks entirely.

**This is the strongest objection and it is fatal to the proposal as written.**

## 3. Its central input is a TODO

Design §3 gates the whole change on the road-EV share of the CCC's 162.839 TWh
of surface transport, and leaves it unresolved. The proposal is honest about
this — it refuses to estimate, and names withdrawal as an outcome — which is
better than the eleven demoted changes managed. But it means the change cannot
be sized, scheduled, or its magnitude argued.

And the gate is *small*: it is a filter on one CB7 sheet, of the same kind that
produced the residential heating split in an afternoon. **It should have been
resolved before the proposal was written, not deferred into task 1.1.** A
proposal whose load-bearing quantity is unknown is a research question wearing
a proposal's clothes.

## 4. The adverse bias may swamp the effect being measured — substantive

The proposal defers V2G and declares it "the change's most serious adverse
bias". It understates the problem.

As specified, EVs enter the model as **pure additional inflexible load with no
flexibility of any kind**, beyond `smart` charging within a window. Meanwhile
the CCC's own 32.55 GW of demand flexibility at peak — about a quarter of peak
demand — is *also* excluded from our scenarios, and is also still pending as
task 6. A very large share of that flexibility is, in the CCC's pathway,
vehicles.

So the change would add the CCC's vehicle load while withholding the CCC's
vehicle flexibility. That is not a small conservative bias sitting alongside
the result; it is plausibly the largest single term in it, and it points
against the pathway. A hostile reviewer would find it in one reading, and they
would be right to. **Any peak figure produced this way is not defensible
without the flexibility side modelled too** — and if the flexibility side is
modelled, that is a much larger change than this one.

**Consequence:** EV load and EV flexibility are one piece of work, not two. The
proposal's package boundary is drawn in the wrong place, and drawn there for
convenience — because flexibility touches ADR-8 and this change wanted to avoid
proposing an amendment.

## 5. The smart-charging theorem is asserted, not established

Design §5 states as a theorem that `smart`'s maximum post-EV residual load
never exceeds `dumb`'s, "because the water-fill allocator is the feasible-set
max-minimiser and the dumb allocation lies inside that feasible set".

That containment is a **precondition, not a given**. If the smart charging
window is narrower than the spread of the dumb arrival distribution, the dumb
allocation is *not* inside the smart feasible set, and the ordering can invert:
water-filling into a narrow overnight window can produce a sharper aggregate
peak than unmanaged charging spread across a wider evening.

The phrase "machine-checked containment preconditions" is carried over from the
D10 note without anyone verifying that the preconditions hold for the parameters
we would actually use. Asserting it red-first as a theorem, as task 3.5 does,
means the test fails and the cause is a false theorem rather than a bug —
wasted work at best, a silently weakened assertion at worst.

**Consequence:** demote it to a measured direction with inversion reported at
full prominence, exactly as the adequacy ordering already is.

## 6. Smaller defects

- **The Impact section is already false.** It states "no published number
  currently quotes the forty-year scenarios". Several were quoted this
  afternoon and are pinned in `acceptance_montford_2010.rs`. Written in the
  same session as the numbers it fails to notice.
- **The conservation tolerance is unstated.** The spec requires flat remainder
  + heating + EV to equal the grossed target "to a stated tolerance" and never
  states one. It cannot be exact: the tiled trace's forty-year total is not
  forty times its annual total, because of leap years.
- **The two-package collapse does not contain its own risk.** Task 1.2 carries
  a licence gate with a fallback to "a cited academic study" of unknown
  availability. An open-ended research task sitting inside the package boundary
  means the boundary contains nothing.
- **The v9 claim is asserted at the wrong altitude.** Design §1 says "this
  change claims v9" and tells siblings to renegotiate. Three changes contend
  for it. A proposal cannot allocate a shared resource by declaring that it
  has; that is a decision for whoever sequences the changes.

## 7. What I would do instead

1. **Run the bookends first** (2050 turbines, CCC demand flexibility). The
   register requires it and the answer may make everything below moot.
2. **Measure the EV effect in a diagnostic**, with a crude derating and a
   bracketed road share, in an afternoon. Get a magnitude.
3. **Resolve the road-share gate** from the CB7 workbook while doing so — it is
   an hour's work and it is the change's central unknown.
4. **Only then** decide whether to build, and if so, scope EV load and EV
   flexibility together rather than apart.

The proposal is not wrong about the physics or about the direction. It is wrong
about the order, and it is wrong to have been written before the number that
would justify it was known.
