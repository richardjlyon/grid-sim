# Work order — CP2030 constraint time series (40 weather years, three wires)

> **AUTHORIZATION.** Commissioned by Richard, 2026-07-10 (cowork session,
> notebook-post programme — the constraint study brainstorm). Scope agreed:
> simplest plan-anchored constraint demonstration, volumes only, no £.
> Standing reviewer gate applies before any commit.

**Deliverable:** a gridsim.co.uk notebook investigation in the geothermal-
continuum mould — `investigations/cp2030-constraint-40y/` package + pinned
numbers for the site post. The headline figure: *the Plan's fleet, forty
years of weather, three grids — the wire we have, the wire we're buying,
and the wire money can't buy.*

---

Task: implement the CP2030 constraint time series (grid-sim engine + data).

You are an implementer in `/Users/rjl/Code/research-grid-sim` under the repo
contract (`CLAUDE.md` — read first, every session; TDD red-green; reviewer
gate before commit). If anything in this note contradicts the code or the
committed conventions, STOP and report — do not implement around a defect.

**Hard rule, repeated verbatim: Private communications never enter the repo**
(policy: Richard, 2026-07-07). No correspondent names in private-communication
context, no email addresses, no message quotes, no unpublished business facts —
in ANY committed file or commit message. Refer to people as "an industry
correspondent (identity on file)"; attribute private-communication data with
anonymous citation keys until written consent to name.

## Question

Take the Clean Power 2030 endpoint fleet, place it zonally on the 3-zone GB
family (NSCO → B4 → SSCO → B6 → RGB), and run it against all 40 weather years
(1985–2024) under three network variants:

1. **2024 wire** — today's committed B4/B6 capabilities (the D13 caveat-(k)
   values, unchanged).
2. **Planned wire** — the post-reinforcement B4/B6 capabilities the Plan
   assumes (pin from the committed ETYS pack / ASTI-linked boundary
   capability publications; cite, checksum).
3. **Copper plate** — the same fleet aggregated to single-zone GB: the
   de-bottlenecked limit. Use the D13 copper-plate comparator discipline
   (same fleet, deconfounded aggregation — do not invent a new convention).

Report, per weather year and variant: constrained-off (curtailed) wind
energy TWh, split trapped-behind-boundary vs system-absorption where the
conventions allow; boundary-binding hours for variants 1–2.

## What exists (wrap, do not reimplement)

- 3-zone family: `scenarios/gb-2024-3zone.toml`, B4 + B6 links; docs/03
  scenario-family note (conventions + quote duty).
- Zonal CF traces, ALL 40 years: `data/packs/cf-gb2/` (nsco/ssco/rgb ×
  onshore/offshore/solar, 1985–2024; `cf-gb3-1985-2024.sha256`).
- 40-year demand tiling: `data/packs/demand-tiled/` + the committed D9
  tiling convention.
- Boundary capability data: `data/packs/etys/`.
- CP2030-adjacent fleet data: `data/packs/fes2025/` (check before fetching
  anything new).
- Copper-plate comparator + deconfounding: D13 (docs/08 D13 row;
  `docs/notes/d13-run-report.md` — quote per its R7 banner).

## What is new

1. **Data package — the CP2030 endpoint fleet, zonally allocated.** Pin the
   2030 capacities from the NESO Clean Power 2030 Action Plan (do NOT trust
   this note's memory of the numbers — pin from the source; licence-check,
   checksum). Zonal wind allocation: ONE citable convention (e.g. the
   published Scottish/rest split of the 2030 pipeline; TEC-register-derived
   shares acceptable if cited). The allocation is a stated convention, not a
   claim — carry it as a caveat on every quote.
2. **40-year multi-zone run capability.** The 3-zone family currently runs
   2024 only. Extend per the committed conventions: per-zone demand = the
   2024 zonal shape tiled (the demand-tiled/D9 convention applied per zone);
   external interconnectors = the observed 2024 net-import traces TILED
   across years (matching the demand convention) — if tiling is judged
   unsound, fall back to autarkic and STATE it; either way the convention is
   a named caveat. If this extension fights the code, STOP and report scope.
3. **Acceptance tests (failing first), every published number pinned:**
   - determinism (ADR-5) on one variant/year;
   - copper-plate ≤ planned-wire ≤ 2024-wire constrained energy, every year
     (the ordering property);
   - the 40 × 3 annual series pinned (the publication rule — the site quotes
     only pinned numbers);
   - committed pins UNMOVED: `regression_3zone`, D13 deviation-shape pins,
     and the full suite green. A moved pin is a STOP-and-report, never a
     silent re-pin.

## Quote duty (carry on every number)

- Volumes in TWh only — **no constraint-£ anywhere** (ADR-12's constraint-
  cost approximation stays out of this study by design).
- D13's rule-based quote duty: direction + pinned totals under stated
  conventions; NO clean per-boundary ("B4 effect proper") decomposition.
  If a per-boundary split is wanted, that is LP-band work — flag, don't
  improvise.
- Placement, tiling, and interconnector conventions stated wherever a
  number appears.
- Weather-year variance is a finding, not noise — report the spread
  (min/median/max years named).

## Deliverable

`investigations/cp2030-constraint-40y/` in the committed pattern (README,
grid-config via `grid-cli describe`, `expected/*.csv` full-precision +
SHA256SUMS): the 40-year × 3-variant annual constrained-energy series, the
binding-hours series, and a short run-report note in `docs/notes/`. The site
post is a separate step (cowork/site session) and quotes only the pins.

Before done: `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings`,
`cargo test --workspace` (release) all green; reviewer gate before any commit.
