//! Acceptance pins for the PERFECT-FORESIGHT bookend on the CCC 2050
//! deep-backup capacity requirement.
//!
//! THE CLAIM BEING PINNED. `examples/solve_backup_capacity` measures the
//! smallest `low_carbon_dispatchable` fleet that serves every half-hour
//! of the 1985-2024 record under the engine's MYOPIC rule-based storage
//! policy: 160.8 GW. The obvious objection is that the myopic policy
//! wastes storage — it cannot husband a store into a forecast
//! dunkelflaute, and this fleet can discharge at 42.03 GW — so the
//! requirement might be an artefact of the dispatch rule rather than of
//! the weather. This file pins the answer: under perfect foresight the
//! requirement is **146.5 GW**, so foresight takes 14.3 GW (8.9%) off
//! it and the figure survives its own strongest objection.
//!
//! HOW FORESIGHT IS MODELLED. The receding-horizon LP
//! ([`run_multi_lp_rolling`]): each window is solved with full foresight
//! over its own span and the committed terminal state of charge carries
//! into the next. A whole-horizon LP over forty years is 8.4 M decision
//! variables against a 2.5 M cap and aborts HiGHS outright
//! (`docs/notes/d12-lp-tractability.md`), so windowing is not optional.
//!
//! WHY THE WINDOW IS NOT A COMPROMISE HERE, PINNED. The tractability
//! note sizes the look-ahead against the longest drawdown-and-recharge
//! episode, which for the Royal-Society lean case (a seasonal hydrogen
//! store) is 720 days. This fleet is the opposite case: 433 GWh of
//! pumped hydro at 6.92 GW and 139 GWh of batteries at 35.11 GW, so no
//! store can take more than about 63 hours to empty or to refill and no
//! episode it can be inside is longer than days. A look-ahead of weeks
//! is therefore many times the longest cycle this storage has, and
//! windowed foresight and true perfect foresight must give the same
//! answer. That is not left as an argument. The ladder was solved at
//! look-aheads of 7, 14, 28 and 56 days and all four returned the SAME
//! requirement with the SAME unserved energy at every bisection step, to
//! 0.1 GWh. `foresight_requirement_is_invariant_to_the_look_ahead` pins
//! the two ends of that ladder.
//!
//! WHAT IS UNCHANGED FROM THE RULE-BASED SOLVE, AND STILL GENEROUS. The
//! added plant inherits the scenario's encoding of the deep backup: no
//! fuel chain, no fuel cost, no supply constraint, available in every
//! period. Both figures are the smallest fleet that COULD work under
//! assumptions generous to the pathway, not construction estimates.
//!
//! Determinism basis (ADR-5): `results = f(scenario, data-pack
//! checksums, engine)`, and HiGHS runs single-threaded. These pins hold
//! bit-for-bit while `scenarios/ccc-cb7-bp-2050-40y-heated.toml`, the
//! per-year packs and the engine are unchanged. A deliberate change to
//! any of them is a knowing re-pin and is recorded, never quietly
//! absorbed.
//!
//! COST. Each test here runs one or two full 40-year foresight
//! dispatches (~45-90 s each). The bisection that FOUND 146.5 GW is
//! twelve such runs and is not repeated on every test run; what is
//! pinned instead is the bisection's defining property — that the
//! requirement sheds nothing and half a gigawatt less sheds something —
//! which is the same claim at a sixth of the cost.
//!
//! These tests need the fetched per-year packs (not committed). They
//! FAIL LOUDLY (no `#[ignore]`) if anything is missing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::PathBuf;

use grid_adequacy::{
    LP_TOLERANCE, MultiZoneInputs, RunInputs, capacity_requirement, load_multi_zone_inputs,
    load_run_inputs, run, run_multi_lp_rolling, run_multi_lp_rolling_at,
};
use grid_core::scenario::{
    AvailabilitySpec, DispatchPolicyKind, Scenario, TraceFiles, WeatherYears,
};
use grid_core::units::{Energy, PerUnit, Power};

const HEATED: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";

/// The technology carrying the pathway's deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

/// Half-hourly periods in a day.
const PERIODS_PER_DAY: usize = 48;

/// The requirements are pinned in WHOLE GIGAWATTS, ROUNDED UP. The inputs
/// cannot support a tenth of a gigawatt, and a requirement rounded to the
/// nearest value may not serve the record. Each pin is checked from both
/// sides: it serves the record, and one gigawatt less does not.
const STEP_GW: f64 = 1.0;

/// The Committee's published deep backup, GW.
const PUBLISHED_GW: f64 = 38.28;

/// The smallest whole-gigawatt fleet that serves the record, by bisection.
fn smallest(shed_at: &(impl Fn(f64) -> f64 + Sync)) -> f64 {
    let (mut lo, mut hi) = (0.0, 400.0);
    while hi - lo > STEP_GW {
        let mid = (0.5 * (lo + hi)).ceil();
        if shed_at(mid) <= ZERO_GWH {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// Check `key` from both sides.
#[track_caller]
fn check_requirement(key: &str, shed_at: &(impl Fn(f64) -> f64 + Sync)) -> f64 {
    let pinned = pins::value(key);
    let (at, below) = rayon::join(|| shed_at(pinned), || shed_at(pinned - STEP_GW));
    assert!(
        at <= ZERO_GWH,
        "PINNED {key}: {pinned} GW sheds {at:.1} GWh"
    );
    assert!(
        below > ZERO_GWH,
        "PINNED {key}: {} GW sheds only {below:.1} GWh, so the requirement has fallen \
         below {pinned} GW and must be re-solved, not nudged",
        pinned - STEP_GW
    );
    pinned
}

/// A requirement under a per-period storage rule, pinned at zero loss and
/// at three hours short a year with every plant at its average
/// availability (`outages-and-reliability-standard`; renamed by
/// `reliability-with-breakdowns`: the GB standard counts breakdowns, in
/// `reliability_with_breakdowns.rs`). Returns the zero-loss figure.
#[track_caller]
fn pin_requirement(name: &str, scenario: &Scenario, inputs: &RunInputs) -> f64 {
    let needed = capacity_requirement(scenario, inputs, BACKUP).expect("solvable");
    let zero_loss = needed.zero_loss.as_gigawatts();
    let at_standard = needed.at_three_hours_average_availability.as_gigawatts();
    assert!(at_standard <= zero_loss, "{name}");
    pins::num(&format!("ccc2050_backup.{name}_gw"), zero_loss, 0.0);
    pins::num(
        &format!("ccc2050_backup.{name}_three_hours_average_availability_gw"),
        at_standard,
        0.0,
    );
    zero_loss
}

/// A requirement under foresight. Each run takes up to a minute, so while
/// re-pinning the search starts from the rule-based answer, which foresight
/// can only lower, and tries four fleets at a time.
#[track_caller]
fn pin_foresight_requirement(
    key: &str,
    rule_shed_at: impl Fn(f64) -> f64 + Sync,
    shed_at: impl Fn(f64) -> f64 + Sync,
) -> f64 {
    use rayon::prelude::*;
    if !pins::measuring() {
        return check_requirement(key, &shed_at);
    }
    let (mut lo, mut hi) = (0.0, smallest(&rule_shed_at));
    // Foresight has never taken more than a third off: start there, and
    // fall back to the full range if that fleet already serves the record.
    let guess = (hi * 2.0 / 3.0).floor();
    if shed_at(guess) > ZERO_GWH {
        lo = guess;
    } else {
        hi = guess;
    }
    while hi - lo > STEP_GW {
        let step = (hi - lo) / 5.0;
        let mut tried: Vec<f64> = (1..=4).map(|k| (lo + f64::from(k) * step).ceil()).collect();
        tried.dedup();
        tried.retain(|gw| *gw < hi);
        let serves: Vec<bool> = tried
            .par_iter()
            .map(|gw| shed_at(*gw) <= ZERO_GWH)
            .collect();
        for (gw, ok) in tried.iter().zip(&serves) {
            if *ok {
                hi = hi.min(*gw);
            } else {
                lo = lo.max(*gw);
            }
        }
    }
    pins::num(key, hi, 0.0);
    hi
}

/// The oracle's zero-unserved tolerance, GWh across the record.
const ZERO_GWH: f64 = 0.5;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn heated() -> Scenario {
    Scenario::load(&root().join(HEATED)).expect("scenario loads")
}

/// `base` with the deep backup resized to `capacity_gw`.
fn with_backup(base: &Scenario, capacity_gw: f64) -> Scenario {
    let mut scenario = base.clone();
    for zone in &mut scenario.zones {
        for unit in &mut zone.fleet {
            if unit.technology.as_str() == BACKUP {
                unit.capacity_gw = Power::gigawatts(capacity_gw);
            }
        }
    }
    scenario
}

/// Total unserved across the record, GWh, at `capacity_gw` of backup
/// under a receding-horizon foresight LP of `window_days` committing
/// `commit_days`.
fn foresight_unserved(
    base: &Scenario,
    inputs: &MultiZoneInputs,
    capacity_gw: f64,
    window_days: usize,
    commit_days: usize,
) -> f64 {
    foresight_unserved_at(
        base,
        inputs,
        capacity_gw,
        window_days,
        commit_days,
        LP_TOLERANCE,
    )
}

fn foresight_unserved_at(
    base: &Scenario,
    inputs: &MultiZoneInputs,
    capacity_gw: f64,
    window_days: usize,
    commit_days: usize,
    tolerance: f64,
) -> f64 {
    let scenario = with_backup(base, capacity_gw);
    run_multi_lp_rolling_at(
        &scenario,
        inputs,
        window_days * PERIODS_PER_DAY,
        commit_days * PERIODS_PER_DAY,
        tolerance,
    )
    .expect("rolling LP completes")
    .zones
    .iter()
    .map(|z| z.total_unserved().as_gigawatt_hours())
    .sum()
}

/// Total unserved across the record, GWh, under the scenario's own
/// myopic rule-based policy.
fn myopic_unserved(base: &Scenario, capacity_gw: f64) -> f64 {
    let scenario = with_backup(base, capacity_gw);
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    run(&scenario, &inputs)
        .expect("run completes")
        .total_unserved()
        .as_gigawatt_hours()
}

/// THE HEADLINE PIN: the deep backup that serves every half-hour of the
/// record when the operator sees the weather coming.
#[test]
fn perfect_foresight_requirement_is_pinned() {
    let base = heated();
    let inputs = load_multi_zone_inputs(&base, &root()).expect("inputs load");
    pin_foresight_requirement(
        "ccc2050_backup.foresight_gw",
        |gw| myopic_unserved(&base, gw),
        |gw| foresight_unserved(&base, &inputs, gw, 56, 28),
    );
}

/// The requirement under the scenario's own storage rule. Foresight can
/// only lower it, since the LP may copy any rule-based dispatch; the point
/// is how little it lowers it.
#[test]
fn rule_based_requirement_is_pinned_and_foresight_does_not_dissolve_it() {
    let base = heated();
    let inputs = load_run_inputs(&base, &root()).expect("inputs load");
    let rule = pin_requirement("rule_based", &base, &inputs);
    if !pins::measuring() {
        let foresight = pins::value("ccc2050_backup.foresight_gw");
        assert!(
            foresight <= rule,
            "foresight {foresight} GW, rule {rule} GW"
        );
        assert!(
            foresight > 2.0 * PUBLISHED_GW,
            "foresight now brings the requirement to {foresight} GW, under twice the \
             published {PUBLISHED_GW} GW: restate the finding"
        );
    }
}

/// The same requirement when stores may also charge from spare plant
/// (`top_up`). No foresight, so it cannot beat the LP.
#[test]
fn top_up_requirement_is_pinned() {
    let mut base = heated();
    base.dispatch.policy = DispatchPolicyKind::TopUp;
    let inputs = load_run_inputs(&base, &root()).expect("inputs load");
    let needed = pin_requirement("top_up", &base, &inputs);
    if !pins::measuring() {
        assert!(needed <= pins::value("ccc2050_backup.rule_based_gw"));
        assert!(needed >= pins::value("ccc2050_backup.foresight_gw"));
    }
}

/// THE WINDOW IS NOT LOAD-BEARING: a 7-day look-ahead needs the same
/// capacity as the 28-day one. If a seasonal store ever broke this, the
/// windowed LP would no longer stand in for perfect foresight.
#[test]
fn foresight_requirement_is_invariant_to_the_look_ahead() {
    let base = heated();
    let inputs = load_multi_zone_inputs(&base, &root()).expect("inputs load");
    if pins::measuring() {
        return; // It checks another pin and has none of its own.
    }
    check_requirement("ccc2050_backup.foresight_gw", &|gw| {
        foresight_unserved(&base, &inputs, gw, 14, 7)
    });
}

/// m-05: nor is the solver's tolerance. A hundred times tighter, the answer is
/// the same.
#[test]
fn foresight_requirement_is_invariant_to_the_solver_tolerance() {
    let base = heated();
    let inputs = load_multi_zone_inputs(&base, &root()).expect("inputs load");
    if pins::measuring() {
        return; // It checks another pin and has none of its own.
    }
    check_requirement("ccc2050_backup.foresight_gw", &|gw| {
        foresight_unserved_at(&base, &inputs, gw, 14, 7, LP_TOLERANCE / 100.0)
    });
}

// ---------------------------------------------------------------------
// The other three bookends, and the composed row.
//
// Foresight above is one of four advantages the pathway is handed
// before the capacity requirement is quoted. The other three are input
// and scenario transforms (`grid_adequacy::bookends`) rather than a
// dispatch policy, so they are cheap: the whole block below costs two
// foresight runs and six rule-based ones.
//
// Solved by `examples/bookend_capacity_requirement`, which prints the
// bisection bracket beside every figure so the round-up is visible.
// ---------------------------------------------------------------------

/// The CCC's smart demand flexibility at peak, GW.
const FLEX_GW: f64 = 32.55;

/// The flexibility window, half-hourly periods (48 h — the most
/// generous of the three `examples/bookend_flexibility` reports).
const FLEX_WINDOW: usize = 96;

/// The published aggregate interconnection, GW, modelled at zero
/// availability in the committed scenario.
const INTERCONNECTION_GW: f64 = 27.938;

/// Perfectly managed charging: each day's vehicle energy in that day's
/// lowest residual demand (`grid_adequacy::managed_charging`).
#[test]
fn managed_charging_requirement_is_pinned() {
    let scenario = heated();
    let mut inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    assert!(
        grid_adequacy::managed_charging(&scenario.zones[0], &mut inputs).expect("managed"),
        "the scenario carries no vehicles"
    );
    pin_requirement("managed_charging", &scenario, &inputs);
}

/// How much of the vehicles' charging is managed, swept from none to all
/// in tenths, by the scenario's own `managed_share` (schema v11,
/// `vehicle-charging-sweep`). The managed part of each day's charging goes
/// into the day's hours of lowest demand net of wind and sun, around
/// everything else that is drawn, the unmanaged vehicles included; the
/// rest keeps the measured home shape.
///
/// "The two ends reproduce the pinned figures": none managed is the
/// rule-based requirement and all managed is the managed-charging one.
/// The points between were first measured on 20 December 2026 by moving
/// the load in the test, before the scenario field existed.
#[test]
fn managed_charging_share_sweep_is_pinned() {
    for tenth in 0..=10_u32 {
        let mut scenario = heated();
        scenario.zones[0]
            .demand
            .ev
            .as_mut()
            .expect("vehicles")
            .managed_share = Some(PerUnit::new(f64::from(tenth) / 10.0));
        let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
        let name = format!("managed_share_{}pc", tenth * 10);
        let needed = pin_requirement(&name, &scenario, &inputs);
        println!("managed share {:>3}%: backup {needed} GW", tenth * 10);
        if tenth == 0 {
            assert_eq!(needed, pins::value("ccc2050_backup.rule_based_gw"));
        }
        if tenth == 10 {
            assert_eq!(needed, pins::value("ccc2050_backup.managed_charging_gw"));
        }
    }
}

/// The Committee's own 32.55 GW of demand flexibility — the LARGEST
/// single bookend, worth 31.6 GW, and still leaving a fleet 3.4x the
/// published 38.28 GW. It SHIFTS load and never sheds it (the module
/// docs and the conservation property test in `src/bookends.rs`).
#[test]
fn the_ccc_s_own_flexibility_is_the_largest_single_bookend() {
    let scenario = heated();
    let mut inputs = load_multi_zone_inputs(&scenario, &root()).expect("inputs load");
    inputs.zones[0].inputs.demand = grid_adequacy::shift_load(
        &inputs.zones[0].inputs.demand,
        FLEX_WINDOW,
        Power::gigawatts(FLEX_GW),
    )
    .expect("flexibility shift");
    let single = inputs.zones[0].inputs.clone();
    pin_requirement("flexibility", &scenario, &single);
}

/// Full firm interconnection: 27.938 GW flowing in every half-hour of
/// forty years, with no outage, no correlated European scarcity and no
/// export obligation. A ceiling on what interconnection could
/// contribute, not an estimate of what it would.
#[test]
fn full_firm_interconnection_requirement_is_pinned() {
    let scenario = heated();
    let mut inputs = load_multi_zone_inputs(&scenario, &root()).expect("inputs load");
    grid_adequacy::firm_imports(
        &mut inputs.zones[0].inputs,
        Power::gigawatts(INTERCONNECTION_GW),
    )
    .expect("firm imports");
    let single = inputs.zones[0].inputs.clone();
    pin_requirement("interconnected", &scenario, &single);
}

/// The two assumptions the backup figure is quoted with, together
/// (Richard, 20 December 2026: the figure is published as a range with its
/// assumptions): the managed share of vehicle charging, in tenths, with
/// the cables always delivering their full rating in a shortage. Charging
/// is placed first, as in the every-advantage case, so it does not see
/// the imports.
///
/// With nothing managed this is the interconnected requirement.
#[test]
fn managed_charging_share_with_full_interconnection_is_pinned() {
    for tenth in 0..=10_u32 {
        let mut scenario = heated();
        scenario.zones[0]
            .demand
            .ev
            .as_mut()
            .expect("vehicles")
            .managed_share = Some(PerUnit::new(f64::from(tenth) / 10.0));
        let mut inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
        grid_adequacy::firm_imports(&mut inputs, Power::gigawatts(INTERCONNECTION_GW))
            .expect("firm imports");
        let name = format!("interconnected_managed_share_{}pc", tenth * 10);
        let needed = pin_requirement(&name, &scenario, &inputs);
        println!(
            "managed share {:>3}%, cables full: backup {needed} GW",
            tenth * 10
        );
        if tenth == 0 {
            assert_eq!(needed, pins::value("ccc2050_backup.interconnected_gw"));
        }
    }
}

/// THE DECISIVE PIN. All four advantages at once — an operator who sees
/// the weather coming, vehicles charging overnight, the Committee's own
/// flexibility, and firm imports that never fail — and the pathway still
/// needs 93 GW of deep backup, 2.4 times the 38.28 GW it publishes.
///
/// The four are SUB-additive: alone they are worth 14.3 + 4.6 + 31.6 +
/// 28.0 = 78.5 GW, but together only 68.2, because they substitute for
/// one another in the same scarce half-hours. That is why the composed
/// row is measured and not summed.
#[test]
fn all_four_bookends_at_once_requirement_is_pinned() {
    let scenario = heated();
    let mut inputs = load_multi_zone_inputs(&scenario, &root()).expect("inputs load");
    grid_adequacy::managed_charging(&scenario.zones[0], &mut inputs.zones[0].inputs)
        .expect("managed charging");
    inputs.zones[0].inputs.demand = grid_adequacy::shift_load(
        &inputs.zones[0].inputs.demand,
        FLEX_WINDOW,
        Power::gigawatts(FLEX_GW),
    )
    .expect("flexibility shift");
    grid_adequacy::firm_imports(
        &mut inputs.zones[0].inputs,
        Power::gigawatts(INTERCONNECTION_GW),
    )
    .expect("firm imports");

    let single = inputs.zones[0].inputs.clone();
    // Foresight is solved for energy, not hours, so the three-hours figure is
    // given for the top-up rule, the best rule without foresight.
    let mut topped_up = scenario.clone();
    topped_up.dispatch.policy = DispatchPolicyKind::TopUp;
    pin_requirement("all_four_top_up", &topped_up, &single);
    let needed = pin_foresight_requirement(
        "ccc2050_backup.all_four_gw",
        |gw| {
            run(&with_backup(&scenario, gw), &single)
                .expect("run completes")
                .total_unserved()
                .as_gigawatt_hours()
        },
        |gw| foresight_unserved_of(&with_backup(&scenario, gw), &inputs, 56, 28),
    );

    assert!(
        needed > PUBLISHED_GW || pins::measuring(),
        "all four advantages now bring the requirement to {needed} GW, inside the published \
         {PUBLISHED_GW} GW: the conclusion has changed and must be restated"
    );
}

/// `foresight_unserved` for an already-sized scenario.
fn foresight_unserved_of(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    window_days: usize,
    commit_days: usize,
) -> f64 {
    run_multi_lp_rolling(
        scenario,
        inputs,
        window_days * PERIODS_PER_DAY,
        commit_days * PERIODS_PER_DAY,
    )
    .expect("rolling LP completes")
    .zones
    .iter()
    .map(|z| z.total_unserved().as_gigawatt_hours())
    .sum()
}

// ---------------------------------------------------------------------
// The hydrogen branch.
//
// A CONDITIONAL claim, and the conditional is the Committee's own: it
// publishes the fuel behind `low_carbon_dispatchable` as unresolved —
// gas with capture, or hydrogen, or a mixture. These pins cover the
// hydrogen fork only, and they are FUEL-SUPPLY figures, not adequacy
// figures. The system runs short of turbines, not of stored fuel (the
// backup is at full output in every shortfall half-hour), so no size of
// tank serves one extra half-hour and none of these numbers bears on
// whether the pathway works.
//
// Method and every assumption in `examples/dump_hydrogen_inventory`.
// The 55% turbine efficiency is this model's, not the Committee's, and
// every quantity below scales inversely with it.
// ---------------------------------------------------------------------

/// Assumed turbine electrical efficiency (LHV) for hydrogen.
const TURBINE_EFFICIENCY: f64 = 0.55;

/// Hydrogen's lower heating value, kWh/kg — 119.96 MJ/kg (Williams et
/// al. 2022, the BGS UK salt-cavern assessment, eq. 7).
const H2_KWH_PER_KG: f64 = 119.96 / 3.6;

/// The three fleets whose hydrogen burn and tank are pinned, ALL IN THE
/// COMMITTED SCENARIO: the published fleet, the all-four-bookends size (for
/// the monotonicity check only; three of those bookends supply energy, so
/// never pair its size with its fuel bill here) and the adequate fleet.
/// Tanks are the deepest excursion below the fullest the store ever is,
/// with hydrogen made at a steady rate, the most favourable profile.
fn hydrogen_fleets() -> [(&'static str, f64); 3] {
    [
        ("published", PUBLISHED_GW),
        ("all_four", pins::value("ccc2050_backup.all_four_gw")),
        ("adequate", pins::value("ccc2050_backup.rule_based_gw")),
    ]
}

/// The Committee's published hydrogen storage, TWh (CB7). A range
/// because the fuel question is open.
const CCC_STORE_TWH: (f64, f64) = (5.0, 9.0);

/// Recompute the hydrogen burn and tank for `capacity_gw`, by the method
/// of `examples/dump_hydrogen_inventory`.
fn hydrogen_burn_and_tank(base: &Scenario, capacity_gw: f64) -> (f64, f64) {
    let scenario = with_backup(base, capacity_gw);
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");
    let series = &result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power;

    let dt = grid_core::units::Duration::half_hour();
    let burn: Vec<f64> = series
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours() / TURBINE_EFFICIENCY / 1000.0)
        .collect();
    let total: f64 = burn.iter().sum();
    let production = total / burn.len() as f64;

    let mut level = 0.0_f64;
    let mut inventory = Vec::with_capacity(burn.len());
    for b in &burn {
        level += production - b;
        inventory.push(level);
    }
    let fullest = inventory.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let deepest = inventory.iter().copied().fold(f64::INFINITY, f64::min);
    (total / 40.0, fullest - deepest)
}

/// THE HYDROGEN PINS. Both quantities, for all three fleet sizes.
#[test]
fn hydrogen_burn_and_tank_are_pinned_for_every_fleet_size() {
    let base = heated();
    for (name, capacity_gw) in hydrogen_fleets() {
        let (burn, tank) = hydrogen_burn_and_tank(&base, capacity_gw);
        pins::num(
            &format!("ccc2050_hydrogen.{name}.burn_twh_per_year"),
            burn,
            0.05,
        );
        pins::num(&format!("ccc2050_hydrogen.{name}.tank_twh"), tank, 0.05);
    }
}

/// THE LOAD FACTORS, for the 38 gigawatts page: what the backup fleet
/// generates a year and how hard it runs, for the fleet the Committee
/// publishes and for the fleet that leaves no shortfall. Load factor is
/// output over nameplate capacity for every hour of the record.
#[test]
fn backup_output_and_load_factor_are_pinned() {
    let base = heated();
    for (name, capacity_gw) in [
        ("published", PUBLISHED_GW),
        ("adequate", pins::value("ccc2050_backup.rule_based_gw")),
    ] {
        let scenario = with_backup(&base, capacity_gw);
        let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
        let result = run(&scenario, &inputs).expect("run completes");
        let series = &result
            .thermal
            .iter()
            .find(|t| t.tech.as_str() == BACKUP)
            .expect("backup present")
            .power;
        let dt = grid_core::units::Duration::half_hour();
        let output_gwh: f64 = series.iter().map(|p| (*p * dt).as_gigawatt_hours()).sum();
        let hours = series.len() as f64 / 2.0;
        pins::num(
            &format!("ccc2050_backup.{name}_fleet.output_twh_per_year"),
            output_gwh / 1000.0 / 40.0,
            0.05,
        );
        pins::num(
            &format!("ccc2050_backup.{name}_fleet.load_factor_pct"),
            100.0 * output_gwh / (capacity_gw * hours),
            0.05,
        );
    }
}

/// THE DIRECTION, which is the point of quoting more than one fleet:
/// fixing the power problem makes the fuel problem worse. A fleet that
/// serves every half-hour runs more than one that gives up, so it burns
/// more, so its tank is deeper. If this ever inverts, the study's
/// central sentence about the two problems is wrong.
#[test]
fn a_bigger_fleet_needs_more_fuel_and_a_deeper_tank() {
    let base = heated();
    let mut previous: Option<(f64, f64)> = None;
    for (_, capacity_gw) in hydrogen_fleets() {
        let (burn, tank) = hydrogen_burn_and_tank(&base, capacity_gw);
        if let Some((last_burn, last_tank)) = previous {
            assert!(
                burn > last_burn && tank > last_tank,
                "{capacity_gw} GW burns {burn:.1} TWh/yr and needs {tank:.1} TWh, \
                 against {last_burn:.1} and {last_tank:.1} for the smaller fleet — \
                 the monotonicity the study asserts is broken"
            );
        }
        previous = Some((burn, tank));
    }
}

/// The tank of the published fleet against the Committee's published store,
/// and the adequate fleet's tank in tonnes of hydrogen (the storage
/// literature is in tonnes).
#[test]
fn the_tank_multiples_and_tonnage_are_pinned() {
    let (low, high) = CCC_STORE_TWH;
    let published = pins::value("ccc2050_hydrogen.published.tank_twh");
    let adequate = pins::value("ccc2050_hydrogen.adequate.tank_twh");
    for (name, tank) in [("published", published), ("adequate", adequate)] {
        let key = |end: &str| format!("ccc2050_hydrogen.{name}.times_ccc_store_{end}");
        pins::num(&key("low"), tank / high, 0.1);
        pins::num(&key("high"), tank / low, 0.1);
    }
    pins::num(
        "ccc2050_hydrogen.adequate.tank_megatonnes",
        adequate * 1.0e9 / H2_KWH_PER_KG / 1.0e9,
        0.05,
    );
}

// ---------------------------------------------------------------------
// The gas branch — the other fork of the Committee's own open question.
//
// Same conditional structure as the hydrogen pins above, and the same
// warning applies: these are FUEL-SUPPLY figures in the COMMITTED
// scenario, and the adequacy verdict does not depend on which fuel wins.
//
// Method and both declared assumptions in `examples/dump_gas_branch`.
// ---------------------------------------------------------------------

/// Thermal efficiency band for gas-with-capture, gross (HHV). OURS —
/// the Committee publishes none for this plant.
const GAS_EFFICIENCY: (f64, f64) = (0.45, 0.50);

/// Capture-rate band. OURS. Both ends generous: flexible plant with
/// frequent starts realises less than its design rate.
const CAPTURE: (f64, f64) = (0.90, 0.95);

/// Combustion CO2 per MWh of gas burnt, gross CV, tonnes. NOT ours: UK
/// Government GHG Conversion Factors 2024 (OGL v3.0), committed at
/// `data/reference/prices-2024.toml`. Pinned here so a change to that
/// file cannot silently move a published emissions figure.
const CO2_T_PER_MWH_TH: f64 = 0.18253;

/// The gas branch for the fleet that meets demand, as quoted: gas
/// volume, CO2 produced, and — the number that matters in a net-zero
/// system — CO2 still emitted after capture.
#[test]
fn the_gas_branch_is_pinned_for_the_adequate_fleet() {
    let base = heated();
    let scenario = with_backup(&base, pins::value("ccc2050_backup.rule_based_gw"));
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");
    let dt = grid_core::units::Duration::half_hour();
    let electricity: f64 = result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours())
        .sum::<f64>()
        / 1000.0
        / 40.0;

    // Gas burnt, TWh/yr: most efficient case first, so (low, high).
    let gas_low = electricity / GAS_EFFICIENCY.1;
    let gas_high = electricity / GAS_EFFICIENCY.0;
    pins::num("ccc2050_gas.burn_low_twh", gas_low, 0.5);
    pins::num("ccc2050_gas.burn_high_twh", gas_high, 0.5);

    // CO2 produced, Mt/yr. TWh->MWh and t->Mt are both 1e6 and cancel.
    let co2_low = gas_low * CO2_T_PER_MWH_TH;
    let co2_high = gas_high * CO2_T_PER_MWH_TH;
    pins::num("ccc2050_gas.co2_low_mt", co2_low, 0.5);
    pins::num("ccc2050_gas.co2_high_mt", co2_high, 0.5);

    // What is STILL EMITTED after capture — best case against best
    // efficiency, worst against worst.
    let emitted_low = co2_low * (1.0 - CAPTURE.1);
    let emitted_high = co2_high * (1.0 - CAPTURE.0);
    pins::num("ccc2050_gas.emitted_low_mt", emitted_low, 0.1);
    pins::num("ccc2050_gas.emitted_high_mt", emitted_high, 0.1);
}

/// The emission factor is a TRANSCRIBED public figure, not a modelling
/// choice, so it is pinned against its committed source file rather than
/// left as a literal two tests could disagree about.
#[test]
fn the_emission_factor_matches_the_committed_reference() {
    let text = std::fs::read_to_string(root().join("data/reference/prices-2024.toml"))
        .expect("prices reference loads");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("co2_tonnes_per_mwh_th_hhv"))
        .expect("the reference declares co2_tonnes_per_mwh_th_hhv");
    let value: f64 = line
        .split('=')
        .nth(1)
        .and_then(|v| v.split('#').next())
        .expect("the field has a value")
        .trim()
        .parse()
        .expect("the value parses");
    assert!(
        (value - CO2_T_PER_MWH_TH).abs() < 1e-9,
        "the committed emission factor is {value}, this test pins {CO2_T_PER_MWH_TH} — \
         a published emissions figure has moved underneath the study"
    );
}

// ---------------------------------------------------------------------
// The mechanism figures.
//
// These are the study's most load-bearing claims and they were inherited
// unpinned from an earlier draft, which the pre-publication check caught.
// They are what closes off the standing objection to any modelled
// shortfall — "your model dispatched badly" — so if either ever moves,
// the argument moves with it.
// ---------------------------------------------------------------------

/// NOTHING WAS LEFT UNUSED. In every half-hour the record falls short,
/// the deep backup is already at full output — so the shortfall cannot
/// be blamed on the dispatch rule holding plant back. The two counts are
/// asserted EQUAL rather than merely close, because the claim the study
/// makes is the identity, not a proportion: "of the N half-hours in
/// which this system fails, the plant is at maximum in N of them".
#[test]
fn the_backup_is_at_full_output_in_every_shortfall_half_hour() {
    let scenario = heated();
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");

    // Full output is installed capacity times its published availability.
    let entry = scenario.zones[0]
        .fleet
        .iter()
        .find(|u| u.technology.as_str() == BACKUP)
        .expect("the fleet carries the backup");
    let Some(AvailabilitySpec::Flat { flat }) = &entry.availability else {
        panic!("the backup declares a flat availability");
    };
    let capacity = entry.capacity_gw.as_gigawatts() * flat.value();
    let backup = &result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power;

    let mut short = 0usize;
    let mut short_and_flat_out = 0usize;
    for (index, unserved) in result.unserved.iter().enumerate() {
        if unserved.as_gigawatts() > 0.0 {
            short += 1;
            // Within a megawatt of the ceiling: the LP-free rule-based
            // path lands exactly on it, but the comparison is on
            // floating-point gigawatts.
            if backup[index].as_gigawatts() >= capacity - 1.0e-3 {
                short_and_flat_out += 1;
            }
        }
    }

    pins::text("ccc2050_40y.heated.half_hours_short", short);
    assert_eq!(
        short_and_flat_out, short,
        "the backup is at full output in only {short_and_flat_out} of {short} shortfall \
         half-hours — the study's central claim is that it is at full output in ALL of them"
    );
}

/// The unmanaged vehicle-charging peak across the record, GW — the
/// assumption the study names as the reason the capacity figure was held
/// back for testing.
///
/// QUOTED AS 90 GW, NOT 84. An earlier draft said 84 GW, which is the
/// 2010 peak (84.9 GW measured). The record peak is 90.1 GW, and the
/// sentence it appears in is about the requirement being set by the
/// deepest half-hours ACROSS THE RECORD — so a single year's figure was
/// the wrong statistic for the claim being made. Caught by the
/// pre-publication check finding the number unpinned.
#[test]
fn the_vehicle_charging_peak_across_the_record_is_pinned() {
    let scenario = heated();
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let ev = inputs
        .ev
        .as_ref()
        .expect("the scenario carries a vehicle overlay");
    let peak = ev
        .total
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(f64::NEG_INFINITY, f64::max);
    pins::num("ccc2050_40y.vehicle_charging_peak_gw", peak, 0.1);
}

/// The lean Royal Society fleet, as the F-15 review used it.
const LEAN: &str = "scenarios/royal-society-37y-lean.toml";

/// Keep only the files that name one of the years 1985 to 1987.
fn first_three_years(files: &TraceFiles) -> TraceFiles {
    TraceFiles::from_paths(
        files
            .paths()
            .iter()
            .filter(|p| ["1985", "1986", "1987"].iter().any(|y| p.contains(y)))
            .cloned()
            .collect(),
    )
}

/// Second hostile review, F-15, the reviewer's own case on the real
/// fleet: the lean Royal Society fleet, 1985 to 1987, a 45,000 GWh store.
/// The simple rule serves every half-hour. The windowed optimiser used to
/// empty its store at the end of each window, and left 68,577 GWh unserved
/// at a 14-day window and 30,354 GWh at 56 days. The written mark: at both
/// windows it leaves no more unserved than the simple rule, to within
/// 1 GWh over the three years. The four figures are pinned (the rule's,
/// and the optimiser's at each window; the 1 GWh margin is the mark).
#[test]
fn the_windowed_optimiser_does_no_worse_than_the_rule_on_the_real_fleet() {
    let mut scenario = Scenario::load(&root().join(LEAN)).expect("scenario loads");
    scenario.horizon.start = "1985-01-01T00:00:00Z".to_owned();
    scenario.horizon.end = "1987-12-31T23:30:00Z".to_owned();
    scenario.horizon.weather_years = WeatherYears::All;
    for zone in &mut scenario.zones {
        zone.demand.base_profile = first_three_years(&zone.demand.base_profile);
        for entry in &mut zone.fleet {
            if let Some(trace) = &entry.capacity_factor_trace {
                entry.capacity_factor_trace = Some(first_three_years(trace));
            }
        }
        for store in &mut zone.storage {
            store.energy_gwh = Energy::gigawatt_hours(45_000.0);
        }
    }
    scenario.dispatch.policy = DispatchPolicyKind::RuleBased;
    let inputs = load_multi_zone_inputs(&scenario, &root()).expect("inputs load");

    let unserved = |r: &grid_adequacy::MultiZoneRunResult| -> f64 {
        r.zones
            .iter()
            .map(|z| z.result.total_unserved().as_gigawatt_hours())
            .sum()
    };
    let rule = unserved(&grid_adequacy::run_multi(&scenario, &inputs).expect("rule runs"));
    let at_window = |days: usize| {
        run_multi_lp_rolling(
            &scenario,
            &inputs,
            days * PERIODS_PER_DAY,
            days / 2 * PERIODS_PER_DAY,
        )
        .expect("rolling LP completes")
        .zones
        .iter()
        .map(|z| z.total_unserved().as_gigawatt_hours())
        .sum::<f64>()
    };
    let w14 = at_window(14);
    let w56 = at_window(56);
    eprintln!("F-15 real fleet: rule {rule} GWh, 14-day {w14} GWh, 56-day {w56} GWh");

    pins::num("f15_real_fleet.rule_unserved_gwh", rule, 1e-6);
    pins::num("f15_real_fleet.window_14d_unserved_gwh", w14, 1e-6);
    pins::num("f15_real_fleet.window_56d_unserved_gwh", w56, 1e-6);
    assert!(
        w14 <= rule + 1.0,
        "the 14-day window leaves {w14} GWh unserved, the simple rule {rule}"
    );
    assert!(
        w56 <= rule + 1.0,
        "the 56-day window leaves {w56} GWh unserved, the simple rule {rule}"
    );
}
