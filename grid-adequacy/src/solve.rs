//! `min_storage_for_zero_unserved` — bisection over one store's energy
//! capacity (ADR-10: bisection for monotone 1-D problems).
//!
//! # Parameterisation (documented decision)
//!
//! The solver scales the **energy capacity (GWh) of one designated
//! store** — chosen by index into the zone's storage portfolio — and
//! holds everything else fixed: the store's power rating, its
//! round-trip efficiency, its `initial_soc` *fraction* (so the initial
//! energy scales with the capacity), every other store, the fleet and
//! the traces. This matches the headline research question ("how much
//! storage energy does this fleet need?", docs/07 M4/Q1) and keeps the
//! search one-dimensional per ADR-10; power-versus-energy trade-offs
//! are Stage 4 sweep territory.
//!
//! **Monotonicity assumption (stated):** total unserved energy is
//! treated as non-increasing in the designated store's energy capacity
//! under the rule-based policy. For a single store this holds (more
//! headroom never absorbs less surplus and never holds less SoC). With
//! two or more stores it can fail: a larger store of one kind can take
//! charge that a store behind it needed, and unserved energy then rises
//! as the store grows (F-28; on the lean Royal Society fleet with a
//! battery behind the hydrogen store, 2010 weather alone, 5,000 GWh of
//! hydrogen leaves more unserved than 2,000 GWh does). So a file with
//! more than one store is scanned across the search range first, at a
//! stated number of sizes, and refused if unserved energy rises anywhere
//! as the store grows ([`StoreScan`]). A scan is a check at those sizes,
//! not a proof for every size in between; the output says so. A single
//! store is not scanned, and its solve is unchanged. The bisection trace
//! is still reported in full.
//!
//! # Feasibility and tolerance
//!
//! A candidate capacity is *feasible* when the run's total unserved
//! energy is within [`STORE_SEARCH_UNSERVED`] (exact zero up to f64 dust; see `thresholds`). Bisection starts
//! from a doubling search for a feasible upper bound (capped, the cap
//! itself being the last size tested — infeasible caps are a structured [`GridError::SolveInfeasible`],
//! CLI exit 1) and narrows until `hi − lo` is within the configured
//! tolerance; the reported requirement is the smallest *known-feasible*
//! capacity (`hi`), never an untested interpolation.
//!
//! # The store must refill
//!
//! A store that serves the record by using up its starting charge is not
//! sufficient: it would fail the next time round. So a size is accepted only
//! if the record can be repeated. The run is made twice, the second starting
//! from the charge the first ended with, and the second must serve everything
//! and end as full as it began (`minor-method-notes`, M-11). One repeat is
//! enough: either the store fills at some point in it, and from there repeats
//! exactly, or it never fills, and loses the same energy every time.
//!
//! Comparing the first run's end with its full start would instead test
//! whether 31 December happened to be a full day.
//!
//! # The D4 initial-SoC guard
//!
//! Stores start full by default, which can quietly subsidise the first
//! winter: if the found requirement's minimum SoC (for the designated
//! store) occurs within the **first weather year** of the horizon, the
//! result is flagged initial-condition-sensitive and the solve is
//! re-run with a one-year burn-in — unserved energy in year 1 is
//! excluded from the feasibility test (the SoC still evolves through
//! it) — and **both figures are reported**. For single-year horizons
//! the burn-in re-run is meaningless (it would exclude the whole
//! horizon) and is skipped with the flag still reported.

use grid_core::GridError;
use grid_core::scenario::{Scenario, StorageSpec, ZoneSpec};
use grid_core::time::UtcInstant;
use grid_core::units::{Duration, Energy, PerUnit, Power};

use crate::dispatch::run;
use crate::flow::FLOW_MERIT_ORDER;
use crate::inputs::{MultiZoneInputs, RunInputs, single_zone};
use crate::lp::run_multi_lp_split_undetermined;
use crate::multizone::{MultiZoneRunResult, ZoneRunResult, run_multi};
use crate::result::RunResult;
use crate::thresholds::STORE_SEARCH_UNSERVED;

/// Solver options; [`SolveOptions::default`] gives the documented
/// defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolveOptions {
    /// Upper cap for the doubling search (default 10⁶ GWh = 1000 TWh —
    /// an order of magnitude above any plausible GB requirement).
    pub max_energy: Energy,
    /// Absolute convergence tolerance on the capacity (default 0.1 GWh).
    pub absolute_tolerance: Energy,
    /// Relative convergence tolerance (default 10⁻³ of the upper
    /// bracket); the effective tolerance is the larger of the two.
    pub relative_tolerance: f64,
    /// Accept a size only if the record can be repeated from the charge it
    /// ends with (default true; module docs). The year-by-year batch
    /// uses it too.
    pub must_refill: bool,
}

impl Default for SolveOptions {
    fn default() -> Self {
        Self {
            max_energy: Energy::gigawatt_hours(1e6),
            absolute_tolerance: Energy::gigawatt_hours(0.1),
            relative_tolerance: 1e-3,
            must_refill: true,
        }
    }
}

/// One bisection evaluation, reported in full (ADR-10: keep the whole
/// response, not just the optimum).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BisectionIterate {
    /// Candidate energy capacity of the designated store.
    pub energy: Energy,
    /// Unserved energy at that capacity (post-burn-in total in the
    /// burn-in phase), in the worse of the two passes.
    pub unserved: Energy,
    /// Charge the store loses each time the record repeats.
    pub drained: Energy,
    /// Whether the candidate serves everything and refills.
    pub feasible: bool,
}

/// One bisection's outcome: the requirement and its full trace.
#[derive(Debug, Clone, PartialEq)]
pub struct BisectionOutcome {
    /// The smallest known-feasible energy capacity.
    pub requirement: Energy,
    /// Every evaluation, in execution order.
    pub iterations: Vec<BisectionIterate>,
}

/// The full solve result, including the D4 initial-SoC guard outputs.
#[derive(Debug, Clone, PartialEq)]
pub struct SolveResult {
    /// Output label of the designated store.
    pub store_label: String,
    /// The naive (whole-horizon) solve.
    pub naive: BisectionOutcome,
    /// Minimum SoC of the designated store at the naive requirement…
    pub min_soc: Energy,
    /// …and when it (first) occurs.
    pub min_soc_at: UtcInstant,
    /// SoC the designated store opens the horizon with, at the naive
    /// requirement (equal to [`Self::final_soc`] under the LP leg's
    /// cyclic boundary).
    pub initial_soc: Energy,
    /// SoC the designated store closes the horizon with, at the naive
    /// requirement. Below [`Self::initial_soc`] the record ends on a day
    /// when the store is not full; that it refills is checked by repeating
    /// the record (module docs).
    pub final_soc: Energy,
    /// D4 guard: the minimum SoC falls within the first weather year,
    /// so the naive figure leans on the initial condition.
    pub initial_condition_sensitive: bool,
    /// The one-year burn-in re-run (only when flagged and the horizon
    /// extends beyond year 1).
    pub burn_in: Option<BisectionOutcome>,
    /// Why the burn-in re-run was skipped despite the flag (single-year
    /// horizon), if it was.
    pub burn_in_skipped: Option<String>,
    /// The check that unserved energy does not rise as the store grows
    /// (F-28): present when the file has more than one store, and passed.
    pub scan: Option<StoreScan>,
}

/// A passed scan of unserved energy against store size (F-28).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreScan {
    /// How many store sizes were run, from zero to the search cap.
    pub sizes_tested: usize,
}

impl StoreScan {
    /// What to print and write beside the result: what was checked, and
    /// that it is not a proof.
    #[must_use]
    pub fn statement(&self) -> String {
        format!(
            "this file has more than one store, so unserved energy was checked against the size \
             of the designated store by a scan at {} sizes (zero, then 1 GWh doubling to the \
             search cap): no rise was found at those sizes. It is a scan, not a proof for every \
             size in between",
            self.sizes_tested
        )
    }
}

impl SolveResult {
    /// Starting charge used up and never put back over the horizon
    /// (zero when the store ends at least as full as it began).
    ///
    /// With [`SolveOptions::must_refill`] off, a fleet that cannot refill its
    /// store "passes" by draining it, and this is how that shows.
    #[must_use]
    pub fn net_drawdown(&self) -> Energy {
        let drawdown = self.initial_soc - self.final_soc;
        if drawdown > Energy::gigawatt_hours(0.0) {
            drawdown
        } else {
            Energy::gigawatt_hours(0.0)
        }
    }
}

/// Zero-unserved criterion: total unserved no more than
/// [`STORE_SEARCH_UNSERVED`] (module docs).
fn is_feasible(unserved: Energy) -> bool {
    unserved <= STORE_SEARCH_UNSERVED
}

/// Charge lost per repeat that counts as refilled: 1 MWh, rounding.
const REFILLED: Energy = Energy::gigawatt_hours(1e-3);

/// One candidate size, run and judged.
struct Candidate<R> {
    unserved: Energy,
    drained: Energy,
    /// The first pass, from the declared starting charge.
    result: R,
}

/// The engine's output label for a store: its kind, with the dispatch order
/// when the zone has several of that kind.
fn store_label_of(zone: &ZoneSpec, store: &StorageSpec) -> String {
    if zone.storage.iter().filter(|s| s.kind == store.kind).count() > 1 {
        format!("{}_{}", store.kind, store.dispatch_order)
    } else {
        store.kind.as_str().to_owned()
    }
}

/// Start every store of `zone` at the charge it ended `result` with.
fn start_where_it_ended(zone: &mut ZoneSpec, result: &RunResult) {
    let labels: Vec<String> = zone
        .storage
        .iter()
        .map(|s| store_label_of(zone, s))
        .collect();
    for (store, label) in zone.storage.iter_mut().zip(labels) {
        let end = result
            .stores
            .iter()
            .find(|s| s.label == label)
            .and_then(|s| s.soc.last());
        if let Some(end) = end
            && store.energy_gwh > Energy::gigawatt_hours(0.0)
        {
            let share = end.as_gigawatt_hours() / store.energy_gwh.as_gigawatt_hours();
            store.initial_soc = Some(PerUnit::new(share.clamp(0.0, 1.0)));
        }
    }
}

/// Charge of the store labelled `label` at the end of a run.
fn charge_at_end(result: &RunResult, label: &str) -> Energy {
    result
        .stores
        .iter()
        .find(|s| s.label == label)
        .and_then(|s| s.soc.last().copied())
        .unwrap_or(Energy::gigawatt_hours(0.0))
}

/// `a − b`, or zero.
fn lost(a: Energy, b: Energy) -> Energy {
    if a > b {
        a - b
    } else {
        Energy::gigawatt_hours(0.0)
    }
}

fn larger(a: Energy, b: Energy) -> Energy {
    if a > b { a } else { b }
}

/// Total unserved energy of a run, counting periods from `from_index`.
fn unserved_from(unserved: &[Power], from_index: usize) -> Energy {
    unserved
        .iter()
        .skip(from_index)
        .map(|&p| p * Duration::half_hour())
        .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e)
}

/// Find the minimum energy capacity of the store at `store_index` (into
/// the zone's storage list, scenario order) for zero unserved energy
/// over the horizon. See the module docs for the parameterisation, the
/// tolerance semantics and the initial-SoC guard.
pub fn min_storage_for_zero_unserved(
    scenario: &Scenario,
    inputs: &RunInputs,
    store_index: usize,
    options: &SolveOptions,
) -> Result<SolveResult, GridError> {
    scenario.validate()?;
    crate::shortfall::refuse_cycling(scenario, "a storage requirement")?;
    let zone = single_zone(scenario)?;
    let Some(designated) = zone.storage.get(store_index) else {
        return Err(GridError::InvalidScenario {
            reason: format!(
                "solve designates store index {store_index}, but zone {} has {} stores",
                zone.id,
                zone.storage.len()
            ),
        });
    };
    let store_label = store_label_of(zone, designated);

    // One run per candidate: clone the scenario, swap the designated
    // store's energy. Pure and deterministic (ADR-5).
    let evaluate = |energy: Energy, from_index: usize| -> Result<Candidate<RunResult>, GridError> {
        let mut candidate = scenario.clone();
        candidate.zones[0].storage[store_index].energy_gwh = energy;
        let result = run(&candidate, inputs)?;
        let mut unserved = unserved_from(&result.unserved, from_index);
        let mut drained = Energy::gigawatt_hours(0.0);
        if options.must_refill && is_feasible(unserved) {
            start_where_it_ended(&mut candidate.zones[0], &result);
            let repeat = run(&candidate, inputs)?;
            unserved = larger(unserved, unserved_from(&repeat.unserved, from_index));
            drained = lost(
                charge_at_end(&result, &store_label),
                charge_at_end(&repeat, &store_label),
            );
        }
        Ok(Candidate {
            unserved,
            drained,
            result,
        })
    };

    let scan = if zone.storage.len() > 1 {
        Some(scan_for_rise(&evaluate, options, &store_label)?)
    } else {
        None
    };
    let naive = bisect(&evaluate, 0, options, &store_label)?;

    // The D4 initial-SoC guard: min SoC of the designated store at the
    // naive requirement, and whether it falls in the first weather year.
    let at_requirement = evaluate(naive.requirement, 0)?.result;
    let series = at_requirement
        .stores
        .iter()
        .find(|s| s.label == store_label)
        .ok_or_else(|| GridError::InvalidScenario {
            reason: format!("designated store {store_label} produced no output series"),
        })?;
    let (min_index, min_soc) = series.min_soc().ok_or_else(|| GridError::InvalidScenario {
        reason: "solve over an empty horizon".to_owned(),
    })?;
    let min_soc_at = at_requirement.timestamp_at(min_index);
    let initial_soc = naive.requirement * designated.initial_soc.unwrap_or(PerUnit::new(1.0));
    let final_soc = series.soc.last().copied().unwrap_or(initial_soc);
    let start = scenario.horizon.start_instant()?;
    let (start_year, _, _) = start.civil_date();
    let (min_year, _, _) = min_soc_at.civil_date();
    let initial_condition_sensitive = min_year == start_year;

    let mut burn_in = None;
    let mut burn_in_skipped = None;
    if initial_condition_sensitive {
        // First period of the second weather year.
        let periods = scenario.horizon.period_count()?;
        let year2 = UtcInstant::parse(&format!("{:04}-01-01T00:00:00Z", start_year + 1))?;
        let burn_in_periods = start.periods_until_inclusive(year2)? - 1;
        if burn_in_periods >= periods {
            burn_in_skipped = Some(format!(
                "the horizon does not extend beyond the first weather year ({start_year}); a \
                 one-year burn-in would exclude every period — the naive figure stands, \
                 flagged initial-condition-sensitive"
            ));
        } else {
            burn_in = Some(bisect(&evaluate, burn_in_periods, options, &store_label)?);
        }
    }

    Ok(SolveResult {
        store_label,
        naive,
        min_soc,
        min_soc_at,
        initial_soc,
        final_soc,
        initial_condition_sensitive,
        burn_in,
        burn_in_skipped,
        scan,
    })
}

/// Total unserved energy of a multi-zone run, summed over every zone,
/// counting periods from `from_index` (the LP oracle's feasibility
/// quantity: a feasible zero-unserved dispatch exists iff this is ~0).
fn total_unserved_multi(result: &MultiZoneRunResult, from_index: usize) -> Energy {
    result
        .zones
        .iter()
        .map(|z| unserved_from(&z.result.unserved, from_index))
        .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e)
}

/// Find the minimum energy capacity of the store at `store_index` in
/// zone `zone_index` (both into scenario order) for zero TOTAL unserved
/// energy under the **perfect-foresight LP** — the D12 package-2b
/// bisection FEASIBILITY ORACLE (`docs/notes/d12-perfect-foresight-lp.md`
/// rule 2). It mirrors [`min_storage_for_zero_unserved`] — same
/// doubling-search-then-interval-halving [`bisect`], same
/// [`is_feasible`] criterion (total unserved within `STORE_SEARCH_UNSERVED`), same
/// [`SolveResult`] shape — but takes [`MultiZoneInputs`] and uses
/// [`run_multi_lp`] as the inner feasibility test instead of the
/// rule-based dispatch. UNLIKE the rule-based solver it has NO year-1
/// burn-in guard: the LP's storage boundary is CYCLIC (openspec
/// `solver-parity` D1 — SoC(end) == SoC(start), start free to the
/// optimiser), so no initial condition exists to be sensitive to and
/// the feasibility question is zero unserved over the WHOLE horizon;
/// `initial_condition_sensitive` is always `false` and `burn_in` always
/// `None` on this path.
///
/// # Store designation (documented convention)
///
/// The scaled store is picked by `(zone_index, store_index)`: the index
/// of the zone in scenario `[[zones]]` order, then the index of the
/// store in that zone's `storage` list. Everything else is held fixed —
/// the store's power rating, its round-trip efficiency, its `initial_soc`
/// *fraction* (so its initial energy scales with the capacity), every
/// other store, the fleet and the traces — exactly as the single-zone
/// rule-based solver does.
///
/// Under the rule-2 oracle framing the LP measures the SAME quantity the
/// rule-based bisection does (minimum store for zero unserved), so `LP
/// requirement ≤ RuleBased requirement` holds on identical fleets and the
/// same √η convention (rule 4) — the sanity invariant, non-strict in
/// general and strict where foresight/wheeling genuinely helps.
pub fn min_storage_for_zero_unserved_lp(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    zone_index: usize,
    store_index: usize,
    options: &SolveOptions,
) -> Result<SolveResult, GridError> {
    min_storage_multi(
        scenario,
        inputs,
        zone_index,
        store_index,
        options,
        // F-16: the full answer, because the search reads the designated
        // store's charge (lowest, opening and closing) to apply the refill
        // rule and report its state of charge. It reads nothing else of
        // the split, which this run does not determine.
        &run_multi_lp_split_undetermined,
        BurnInGuard::Retired,
    )
}

/// Whether the D4 initial-SoC guard (year-1 sensitivity flag + burn-in
/// re-run) applies to a leg of the multi-zone bisection.
///
/// The RULE-BASED leg keeps it: that dispatch starts from the declared
/// (default full) initial store with no foresight, so the first weather
/// year can lean on the initial condition and the flag + burn-in re-run
/// remain the declared mitigation. The LP leg RETIRES it (openspec
/// `solver-parity` D1): the cyclic boundary removes the initial
/// condition structurally, so there is nothing to be sensitive to and
/// the burn-in exclusion — whose accept/reject could diverge from
/// "does a zero-unserved dispatch exist?" when the total-minimising
/// optimum parked unserved after the window — asks the wrong question.
/// The shared plumbing (`unserved_from`'s `from_index`, the guard block
/// below) is KEPT because the rule-based leg still uses it; only the
/// LP leg's use is retired (the change's open question, decided with
/// the code in view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BurnInGuard {
    /// Run the D4 guard: flag first-year min-SoC sensitivity and re-run
    /// with a one-year burn-in when flagged (rule-based leg).
    RuleBased,
    /// No guard: one whole-horizon question (cyclic-boundary LP leg).
    Retired,
}

/// The shared multi-zone bisection: [`min_storage_for_zero_unserved_lp`]
/// with the inner dispatch function abstracted, so the SAME machinery
/// (same doubling-search-then-halving [`bisect`], same feasibility
/// criterion, same store designation) measures the requirement under
/// BOTH the perfect-foresight LP and the scenario's rule-based path —
/// the like-for-like precondition of the docs/04 Stage 7 gap report.
/// The D4 year-1 guard applies per [`BurnInGuard`].
fn min_storage_multi(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    zone_index: usize,
    store_index: usize,
    options: &SolveOptions,
    runner: &dyn Fn(&Scenario, &MultiZoneInputs) -> Result<MultiZoneRunResult, GridError>,
    guard: BurnInGuard,
) -> Result<SolveResult, GridError> {
    scenario.validate()?;
    let Some(zone) = scenario.zones.get(zone_index) else {
        return Err(GridError::InvalidScenario {
            reason: format!(
                "LP solve designates zone index {zone_index}, but the scenario has {} zones",
                scenario.zones.len()
            ),
        });
    };
    let Some(designated) = zone.storage.get(store_index) else {
        return Err(GridError::InvalidScenario {
            reason: format!(
                "LP solve designates store index {store_index}, but zone {} has {} stores",
                zone.id,
                zone.storage.len()
            ),
        });
    };
    let store_label = store_label_of(zone, designated);

    // One dispatch per candidate: clone the scenario, swap the
    // designated store's energy. Pure and deterministic (ADR-5).
    let evaluate = |energy: Energy,
                    from_index: usize|
     -> Result<Candidate<MultiZoneRunResult>, GridError> {
        let mut candidate = scenario.clone();
        candidate.zones[zone_index].storage[store_index].energy_gwh = energy;
        let result = runner(&candidate, inputs)?;
        let mut unserved = total_unserved_multi(&result, from_index);
        let mut drained = Energy::gigawatt_hours(0.0);
        // The LP leg is cyclic already: it ends where it began.
        if options.must_refill && guard == BurnInGuard::RuleBased && is_feasible(unserved) {
            for (zone, ended) in candidate.zones.iter_mut().zip(&result.zones) {
                start_where_it_ended(zone, &ended.result);
            }
            let repeat = runner(&candidate, inputs)?;
            unserved = larger(unserved, total_unserved_multi(&repeat, from_index));
            let end =
                |r: &MultiZoneRunResult| charge_at_end(&r.zones[zone_index].result, &store_label);
            drained = lost(end(&result), end(&repeat));
        }
        Ok(Candidate {
            unserved,
            drained,
            result,
        })
    };

    // The LP leg is not scanned: with foresight and a cyclic boundary a
    // larger store never leaves more unserved, so the rise cannot occur.
    let store_count: usize = scenario.zones.iter().map(|z| z.storage.len()).sum();
    let scan = if guard == BurnInGuard::RuleBased && store_count > 1 {
        Some(scan_for_rise(&evaluate, options, &store_label)?)
    } else {
        None
    };
    let naive = bisect(&evaluate, 0, options, &store_label)?;

    // The D4 initial-SoC guard: min SoC of the designated store at the
    // naive requirement, and whether it falls in the first weather year.
    let at_requirement = evaluate(naive.requirement, 0)?.result;
    let zone_result = &at_requirement.zones[zone_index].result;
    let series = zone_result
        .stores
        .iter()
        .find(|s| s.label == store_label)
        .ok_or_else(|| GridError::InvalidScenario {
            reason: format!("designated store {store_label} produced no output series"),
        })?;
    let (min_index, min_soc) = series.min_soc().ok_or_else(|| GridError::InvalidScenario {
        reason: "solve over an empty horizon".to_owned(),
    })?;
    let min_soc_at = zone_result.timestamp_at(min_index);
    let declared_soc = naive.requirement * designated.initial_soc.unwrap_or(PerUnit::new(1.0));
    let final_soc = series.soc.last().copied().unwrap_or(declared_soc);
    // Under the LP leg's cyclic boundary the store opens where it closes.
    let initial_soc = match guard {
        BurnInGuard::RuleBased => declared_soc,
        _ => final_soc,
    };
    let start = scenario.horizon.start_instant()?;
    let (start_year, _, _) = start.civil_date();
    let (min_year, _, _) = min_soc_at.civil_date();
    // Retired guard (LP leg): no initial condition exists under the
    // cyclic boundary, so the flag is structurally false and no burn-in
    // re-run happens — min SoC and its instant stay reported as plain
    // diagnostics.
    let initial_condition_sensitive = guard == BurnInGuard::RuleBased && min_year == start_year;

    let mut burn_in = None;
    let mut burn_in_skipped = None;
    if initial_condition_sensitive {
        // First period of the second weather year.
        let periods = scenario.horizon.period_count()?;
        let year2 = UtcInstant::parse(&format!("{:04}-01-01T00:00:00Z", start_year + 1))?;
        let burn_in_periods = start.periods_until_inclusive(year2)? - 1;
        if burn_in_periods >= periods {
            burn_in_skipped = Some(format!(
                "the horizon does not extend beyond the first weather year ({start_year}); a \
                 one-year burn-in would exclude every period — the naive figure stands, \
                 flagged initial-condition-sensitive"
            ));
        } else {
            burn_in = Some(bisect(&evaluate, burn_in_periods, options, &store_label)?);
        }
    }

    Ok(SolveResult {
        store_label,
        naive,
        min_soc,
        min_soc_at,
        initial_soc,
        final_soc,
        initial_condition_sensitive,
        burn_in,
        burn_in_skipped,
        scan,
    })
}

// =====================================================================
// The per-scenario LP-vs-rule-based storage GAP REPORT (docs/04 Stage 7
// acceptance: "LP storage requirement ≤ rule-based on every scenario
// (sanity invariant); gap reported per scenario").
//
// Both requirements are measured by the SAME bisection machinery on the
// SAME store designation and options — the like-for-like precondition
// of the D12 rule-4 invariant (identical fleet, same √η convention).
//
// TWIN ROUTING (solver-parity D2). On a SINGLE-ZONE scenario the
// rule-based leg dispatches through the single-zone `run` (thirteen-rung
// MERIT_ORDER), mirroring the LP leg's own single-zone ladder routing
// (lp.rs `build_zone_data`) — so every single-zone fleet the LP accepts
// has a rule-based twin, pathway fleets (beccs, low_carbon_dispatchable,
// …) included. Neutrality on committed reports is by a TESTED mechanism:
// `run ≡ run_multi` identity is pinned for the committed gap-report
// fleets, and the routing only alters fleets where `run_multi` errors.
// On a MULTIZONE scenario both legs stay on the frozen six-rung
// FLOW_MERIT_ORDER (`run_multi` / the LP's multizone ladder), and a
// fleet beyond it is REFUSED up front with the documented-boundary
// message — the flow rule's scarcity signal is ladder-index-based and
// inserting rungs moves every committed multizone digest (flow.rs), so
// that path is closed, not deferred by accident.
//
// The LP leg runs `run_multi_lp` (deliberately NOT a DispatchPolicy —
// the adopted D12 design supersedes docs/04's older "PerfectForesight
// policy" wording) under its CYCLIC storage boundary; the rule-based
// leg keeps its declared full-start convention, so the reported gap
// measures foresight AND boundary convention together (both declared on
// the report). The gap is a REPORTED FINDING (ADR-6), never tuned
// away; a measured LP > rule-based beyond the bisection slack is an
// engine defect and errors loudly instead of being reported.
// =====================================================================

/// The per-scenario gap artefact: both solves in full (ADR-10: keep the
/// whole response), the headline requirements, the gap, the invariant
/// slack it was checked under, and the publication stamps (quarantine →
/// refuse; the HiGHS cross-machine floating-point caveat travels with
/// every published LP number — the D12 2b review obligation).
#[derive(Debug, Clone, PartialEq)]
pub struct StorageGapReport {
    /// The scenario's name (per-scenario reporting).
    pub scenario_name: String,
    /// Output label of the designated store.
    pub store_label: String,
    /// The rule-based-path solve, in full.
    pub rule_based: SolveResult,
    /// The perfect-foresight LP solve, in full.
    pub lp: SolveResult,
    /// The rule-based leg's declared storage boundary convention
    /// (openspec `solver-parity`: every output header declares both
    /// legs' conventions — the reported gap measures foresight AND
    /// boundary convention together).
    pub rule_based_boundary_convention: String,
    /// The LP leg's declared storage boundary convention (cyclic).
    pub lp_boundary_convention: String,
    /// The rule-based (naive, whole-horizon) requirement. Burn-in
    /// figures, where the year-1 guard fired, travel inside the
    /// embedded [`SolveResult`]s.
    pub rule_based_requirement: Energy,
    /// The LP (naive, whole-horizon) requirement.
    pub lp_requirement: Energy,
    /// The reported gap: rule-based − LP (non-negative up to the
    /// bisection slack, by the invariant).
    pub gap: Energy,
    /// The slack the invariant was checked under: the sum of the two
    /// solves' effective bisection tolerances.
    pub invariant_slack: Energy,
    /// `false` iff the caller declared quarantined inputs.
    pub quotable: bool,
    /// Quarantined inputs the scenario consumed, as declared by the
    /// caller (the artefact layer knows what data fed the scenario).
    pub consumed_quarantined_inputs: Vec<String>,
    /// Publication caveats that travel with every quote of this report.
    pub caveats: Vec<String>,
}

impl StorageGapReport {
    /// The publish gate (docs/04 Stage 7 pin): refuse a report whose
    /// inputs were quarantined.
    pub fn ensure_publishable(&self) -> Result<(), GridError> {
        if self.consumed_quarantined_inputs.is_empty() {
            Ok(())
        } else {
            Err(GridError::NonQuotableResult {
                reason: format!(
                    "consumed quarantined inputs [{}]",
                    self.consumed_quarantined_inputs.join(", ")
                ),
            })
        }
    }
}

/// A store size as it should be shown: rounded **up** to the step the
/// search can resolve, so the figure shown is still a size that serves
/// everything. The step is the largest power of ten not above the
/// effective tolerance (0.1 GWh for a small store, 10 GWh for one near
/// 45,000 GWh). Show the tolerance beside it ([`effective_tolerance`]).
#[must_use]
pub fn round_to_search_tolerance(requirement: Energy, options: &SolveOptions) -> Energy {
    let tolerance = effective_tolerance(requirement, options).as_gigawatt_hours();
    if !(tolerance > 0.0 && tolerance.is_finite()) {
        return requirement;
    }
    let exponent = tolerance.log10().floor() as i32;
    let value = requirement.as_gigawatt_hours();
    // Count whole steps in units of the step, taking a value a hair above a
    // whole step (binary dust) as that whole step, then divide back by a
    // power of ten, which keeps 20.4 as 20.4 and not 20.400000000000002.
    let scaled = value / 10f64.powi(exponent);
    let steps = if (scaled - scaled.round()).abs() < 1e-9 {
        scaled.round()
    } else {
        scaled.ceil()
    };
    let rounded = if exponent < 0 {
        steps / 10f64.powi(-exponent)
    } else {
        steps * 10f64.powi(exponent)
    };
    Energy::gigawatt_hours(rounded)
}

/// The effective bisection tolerance at a converged requirement: the
/// larger of the absolute and relative tolerances (mirrors `bisect`'s
/// stopping rule).
pub fn effective_tolerance(requirement: Energy, options: &SolveOptions) -> Energy {
    let relative = requirement * options.relative_tolerance;
    if relative > options.absolute_tolerance {
        relative
    } else {
        options.absolute_tolerance
    }
}

/// The docs/04 Stage 7 sanity invariant, checked structurally: the LP
/// requirement may not exceed the rule-based requirement by more than
/// `slack` (both requirements are smallest-known-feasible bisection
/// outputs, each true only to its own tolerance). A violation is a
/// [`GridError::SanityInvariantViolated`] — an engine defect surfaced
/// loudly, never a reportable finding.
///
/// BOUNDARY-CONVENTION CAVEAT (solver-parity D1): the two legs now
/// carry different storage boundaries — the LP cyclic, the rule-based
/// full-start (but refilling, since December 2026). "Foresight never needs more storage" is a theorem only
/// on a shared boundary; where the rule-based leg's free initial fill
/// is load-bearing (exactly what its D4 first-year sensitivity flag
/// detects, reported in the artefact), a violation here can indicate
/// the convention composite rather than an engine defect — read the
/// flag before filing the defect. On horizons that do not lean on the
/// initial fill the invariant stands as stated.
pub fn check_storage_gap_invariant(
    rule_based: Energy,
    lp: Energy,
    slack: Energy,
) -> Result<(), GridError> {
    if lp > rule_based + slack {
        return Err(GridError::SanityInvariantViolated {
            reason: format!(
                "LP storage requirement {} GWh exceeds the rule-based requirement {} GWh \
                 beyond the bisection slack {} GWh — perfect foresight can never need MORE \
                 storage than the greedy policy on an identical fleet (D12 rule 4)",
                lp.as_gigawatt_hours(),
                rule_based.as_gigawatt_hours(),
                slack.as_gigawatt_hours()
            ),
        });
    }
    Ok(())
}

/// The rule-based leg of a SINGLE-ZONE gap report: the single-zone
/// `run` (thirteen-rung `MERIT_ORDER`), lifted to the multi-zone result
/// shape the shared bisection consumes. Mirrors the LP leg's own
/// single-zone ladder routing (lp.rs `build_zone_data`). The gap report
/// reads only the zone series (unserved totals, store SoC), and a
/// single-zone scenario's links are inert by definition, so no link
/// series are fabricated.
fn run_single_zone_as_multi(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
) -> Result<MultiZoneRunResult, GridError> {
    let [zone_inputs] = inputs.zones.as_slice() else {
        return Err(GridError::InvalidRunInputs {
            reason: format!(
                "{} zone inputs for a single-zone gap report",
                inputs.zones.len()
            ),
        });
    };
    let result = run(scenario, &zone_inputs.inputs)?;
    Ok(MultiZoneRunResult {
        zones: vec![ZoneRunResult {
            id: scenario.zones[0].id.clone(),
            result,
        }],
        links: vec![],
    })
}

/// The multizone gap report's ladder gate (solver-parity D2): a
/// multizone scenario naming a dispatchable technology beyond the
/// frozen six-rung `FLOW_MERIT_ORDER` is refused up front, identically
/// for both legs, with the boundary stated rather than discovered by
/// `UnknownThermalTechnology`.
fn check_multizone_gap_ladder(scenario: &Scenario) -> Result<(), GridError> {
    for zone in &scenario.zones {
        for entry in &zone.fleet {
            if entry.capacity_factor_trace.is_none()
                && !FLOW_MERIT_ORDER
                    .iter()
                    .any(|t| *t == entry.technology.as_str())
            {
                return Err(GridError::UnsupportedFeature {
                    feature: format!(
                        "a multizone gap report naming {} (zone {}): multizone gap \
                         reports dispatch the frozen six-rung flow merit ladder on both \
                         legs — a documented boundary, not a defect. The multizone flow \
                         rule's scarcity signal is ladder-index-based, so inserting \
                         rungs moves every committed multizone digest (flow.rs); \
                         single-zone gap reports carry the full thirteen-rung dispatch \
                         ladder",
                        entry.technology, zone.id
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Measure the rule-based and perfect-foresight-LP storage requirements
/// on one scenario with the same designation and options, assert the
/// sanity invariant, and return the gap artefact. See the section
/// comment above for the conventions and the twin routing;
/// `quarantined_inputs` is the caller's declaration of any quarantined
/// data the scenario consumed (the report is then stamped non-quotable
/// and the publish path refuses it).
pub fn storage_gap_report(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    zone_index: usize,
    store_index: usize,
    options: &SolveOptions,
    quarantined_inputs: &[String],
) -> Result<StorageGapReport, GridError> {
    // Twin routing (section comment above): single-zone rule leg runs
    // the thirteen-rung single-zone dispatch; multizone fleets beyond
    // the six-rung flow ladder are refused ahead of either leg.
    let single = scenario.zones.len() == 1;
    if !single {
        check_multizone_gap_ladder(scenario)?;
    }
    let rule_runner: &dyn Fn(&Scenario, &MultiZoneInputs) -> Result<MultiZoneRunResult, GridError> =
        if single {
            &run_single_zone_as_multi
        } else {
            &run_multi
        };
    let rule_based = min_storage_multi(
        scenario,
        inputs,
        zone_index,
        store_index,
        options,
        rule_runner,
        BurnInGuard::RuleBased,
    )?;
    let lp = min_storage_multi(
        scenario,
        inputs,
        zone_index,
        store_index,
        options,
        // F-16: the full answer, because the search reads the designated
        // store's charge (lowest, opening and closing) to apply the refill
        // rule and report its state of charge. It reads nothing else of
        // the split, which this run does not determine.
        &run_multi_lp_split_undetermined,
        BurnInGuard::Retired,
    )?;

    let rule_based_requirement = rule_based.naive.requirement;
    let lp_requirement = lp.naive.requirement;
    let invariant_slack = effective_tolerance(rule_based_requirement, options)
        + effective_tolerance(lp_requirement, options);
    check_storage_gap_invariant(rule_based_requirement, lp_requirement, invariant_slack)?;

    let store_label = rule_based.store_label.clone();
    Ok(StorageGapReport {
        scenario_name: scenario.name.clone(),
        store_label,
        rule_based_requirement,
        lp_requirement,
        gap: rule_based_requirement - lp_requirement,
        invariant_slack,
        rule_based,
        lp,
        rule_based_boundary_convention: "rule-based leg: initial store full (or declared \
             initial_soc), no foresight; the store must refill when the record repeats; \
             first-year sensitivity flagged with a one-year \
             burn-in re-run where it fires (D4 guard)"
            .to_owned(),
        lp_boundary_convention: "LP leg: cyclic storage boundary — SoC(end of horizon) == \
             SoC(start), start value free to the optimiser within capacity bounds \
             (solver-parity D1); the gap therefore measures foresight and boundary \
             convention together"
            .to_owned(),
        quotable: quarantined_inputs.is_empty(),
        consumed_quarantined_inputs: quarantined_inputs.to_vec(),
        caveats: vec![
            "HiGHS floating-point caveat: LP solutions are deterministic on one machine \
             but may differ across machines/architectures at floating-point level — state \
             this with any published LP number (D12 2b review obligation)"
                .to_owned(),
            "the rule-based-vs-LP gap is a reported finding (ADR-6 dual-policy discipline), \
             not an error to be tuned away; the LP is the perfect-foresight central-planner \
             floor and the rule-based figure the no-foresight envelope — reality sits \
             between"
                .to_owned(),
        ],
    })
}

/// Scan unserved energy against the designated store's size (F-28): zero,
/// then 1 GWh doubling, the last step landing on the search cap. Refuse
/// if any size leaves more unserved than the size before it (by more than
/// [`REFILLED`], the same rounding). Deterministic: the sizes depend on
/// the options alone.
fn scan_for_rise<R>(
    evaluate: &dyn Fn(Energy, usize) -> Result<Candidate<R>, GridError>,
    options: &SolveOptions,
    store_label: &str,
) -> Result<StoreScan, GridError> {
    let mut sizes = vec![Energy::gigawatt_hours(0.0)];
    let mut size = Energy::gigawatt_hours(1.0);
    while size < options.max_energy {
        sizes.push(size);
        size = size * 2.0;
    }
    sizes.push(options.max_energy);
    let mut previous: Option<(Energy, Energy)> = None;
    for &size in &sizes {
        let unserved = evaluate(size, 0)?.unserved;
        if let Some((smaller, before)) = previous
            && unserved > before + REFILLED
        {
            return Err(GridError::SolveInfeasible {
                reason: format!(
                    "store {store_label}: with more than one store, unserved energy rises as \
                     this store grows, between {} GWh and {} GWh ({} GWh unserved at the \
                     first, {} GWh at the second, counting the repeat of the record), so the search for a smallest size, which \
                     assumes it cannot rise, would not be sound. Scanned at {} sizes",
                    smaller.as_gigawatt_hours(),
                    size.as_gigawatt_hours(),
                    before.as_gigawatt_hours(),
                    unserved.as_gigawatt_hours(),
                    sizes.len()
                ),
            });
        }
        previous = Some((size, unserved));
    }
    Ok(StoreScan {
        sizes_tested: sizes.len(),
    })
}

/// The bisection itself: doubling search for a feasible upper bound,
/// then interval halving; requirement = smallest known-feasible
/// capacity.
///
/// Generic over the run-result type `R` the `evaluate` closure returns
/// (discarded here — only the unserved energy drives the search), so the
/// SAME machinery serves both the rule-based bisection (`R =
/// RunResult`) and the LP bisection (`R = MultiZoneRunResult`). For the
/// rule-based caller `R` is inferred as `RunResult`, so its generated
/// code and behaviour are byte-for-byte unchanged.
fn bisect<R>(
    evaluate: &dyn Fn(Energy, usize) -> Result<Candidate<R>, GridError>,
    from_index: usize,
    options: &SolveOptions,
    store_label: &str,
) -> Result<BisectionOutcome, GridError> {
    let mut iterations = Vec::new();
    let mut check = |energy: Energy| -> Result<BisectionIterate, GridError> {
        let Candidate {
            unserved, drained, ..
        } = evaluate(energy, from_index)?;
        let feasible = is_feasible(unserved) && drained <= REFILLED;
        let iterate = BisectionIterate {
            energy,
            unserved,
            drained,
            feasible,
        };
        iterations.push(iterate);
        Ok(iterate)
    };

    // Zero capacity feasible → the fleet needs no storage at all.
    if check(Energy::gigawatt_hours(0.0))?.feasible {
        return Ok(BisectionOutcome {
            requirement: Energy::gigawatt_hours(0.0),
            iterations,
        });
    }

    // Doubling search for a feasible upper bracket.
    let mut lo = Energy::gigawatt_hours(0.0);
    let capped = |energy: Energy| {
        if energy < options.max_energy {
            energy
        } else {
            options.max_energy
        }
    };
    let mut hi = capped(Energy::gigawatt_hours(1.0));
    loop {
        let tried = check(hi)?;
        if tried.feasible {
            break;
        }
        if hi >= options.max_energy && is_feasible(tried.unserved) {
            return Err(GridError::SolveInfeasible {
                reason: format!(
                    "store {store_label}: at the {} GWh search cap every half-hour is served, \
                     but only by using up the starting charge: the store loses {} GWh each \
                     time the record repeats, and no store size adds energy",
                    options.max_energy.as_gigawatt_hours(),
                    tried.drained.as_gigawatt_hours()
                ),
            });
        }
        if hi >= options.max_energy {
            return Err(GridError::SolveInfeasible {
                reason: format!(
                    "store {store_label}: unserved energy persists at the {} GWh search cap, \
                     the largest size tested — the fleet's firm capacity may be below peak \
                     residual demand, the store's power rating too small, or annual supply \
                     too low to refill it. This is a search limit: it does not by itself \
                     prove that no larger store would do",
                    options.max_energy.as_gigawatt_hours()
                ),
            });
        }
        lo = hi;
        // The last step lands on the cap itself, so the cap is tested.
        hi = capped(hi * 2.0);
    }

    // Interval halving to tolerance.
    let tolerance = |hi: Energy| -> Energy {
        let relative = hi * options.relative_tolerance;
        if relative > options.absolute_tolerance {
            relative
        } else {
            options.absolute_tolerance
        }
    };
    while (hi - lo) > tolerance(hi) {
        let mid = (lo + hi) / 2.0;
        if check(mid)?.feasible {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    Ok(BisectionOutcome {
        requirement: hi,
        iterations,
    })
}
