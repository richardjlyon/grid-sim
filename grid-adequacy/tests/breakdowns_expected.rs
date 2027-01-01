//! F-10 (`reliability-with-breakdowns`), marks 2, 5 (first sentence) and 8:
//! expected hours short and expected energy not served.
//!
//! Mark 2: a case with a store, worked by hand. Ten units of 1 GW, each
//! there 90% of the time; a need of 9 GW for eight hours and none
//! otherwise; a store of 2 GW and 4 GWh, lossless, full at the start. With
//! eight units there the store covers 1 GW for four hours, then four hours
//! are short; with seven, 2 GW is covered for two hours and six are short;
//! with six or fewer all eight hours are short. Expected hours short for
//! the event: 1.2215763332.
//!
//! Mark 5, first sentence: H(a) and E(a) never rise as `a` rises, at any
//! grid point worked out.
//!
//! Mark 8: the same inputs give the same bits, serial and parallel.
//!
//! Also: the spec's scenarios (a hand-worked fleet reproduced through the
//! real dispatch; availability 1 gives the weather run) and the reserve.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/synthetic.rs"]
mod synthetic;

use grid_adequacy::breakdowns::{AvailabilityTable, PooledCase, ReliabilityCurve, units_of};
use grid_adequacy::{Execution, Shortfall, run};
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::units::{PerUnit, Power};

/// Hours in an average year, as the engine counts them.
const HOURS_PER_YEAR: f64 = 365.25 * 24.0;

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{what}: got {got}, wanted {want}"
    );
}

/// The ten-unit system of mark 2 as a scenario and its inputs: 48
/// half-hours, the first sixteen needing 9 GW.
fn ten_units(policy: DispatchPolicyKind) -> (Scenario, grid_adequacy::RunInputs) {
    let demand: Vec<f64> = (0..48).map(|t| if t < 16 { 9.0 } else { 0.0 }).collect();
    let scenario = synthetic::scenario(
        vec![synthetic::thermal("ccgt", 10.0, None)],
        vec![synthetic::battery(2.0, 4.0, 1.0)],
        vec![],
        policy,
        48,
    );
    (scenario, synthetic::inputs(&demand, None, &[("ccgt", 0.9)]))
}

fn table_of(units: &[(&str, f64, f64, f64)]) -> AvailabilityTable {
    let mut all = Vec::new();
    for (_, capacity, size, availability) in units {
        all.extend(
            units_of(
                Power::gigawatts(*capacity),
                Power::gigawatts(*size),
                PerUnit::new(*availability),
            )
            .unwrap(),
        );
    }
    AvailabilityTable::from_units(&all).unwrap()
}

#[test]
fn a_store_case_worked_by_hand() {
    let (scenario, inputs) = ten_units(DispatchPolicyKind::RuleBased);
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Serial,
    );
    let table = table_of(&[("ccgt", 10.0, 1.0, 0.9)]);
    let expected = curve.expected(&table, Power::gigawatts(0.0)).unwrap();
    // The horizon is 24 hours, so a year holds this many of them.
    let years = 24.0 / HOURS_PER_YEAR;
    close(
        expected.hours_per_year.as_hours() * years,
        1.2215763332,
        "expected hours short for the event",
    );
    // Energy: with eight there, 1 GW is short for four hours, and so on.
    // Chances by hand: P(8) = 45 x 0.9^8 x 0.1^2, P(7) = 120 x 0.9^7 x
    // 0.1^3, P(<=6) = 1 - P(10) - P(9) - P(8) - P(7).
    let p10 = 0.9_f64.powi(10);
    let p9 = 10.0 * 0.9_f64.powi(9) * 0.1;
    let p8 = 45.0 * 0.9_f64.powi(8) * 0.01;
    let p7 = 120.0 * 0.9_f64.powi(7) * 0.001;
    let p6_or_less = 1.0 - p10 - p9 - p8 - p7;
    close(
        expected.hours_per_year.as_hours() * years,
        p8 * 4.0 + p7 * 6.0 + p6_or_less * 8.0,
        "hours short, from the chances",
    );
}

/// Two units of 1 GW, each there 90% of the time, and a steady need of
/// 1.5 GW, through the real dispatch: a shortfall in 0.19 of half-hours,
/// 0.105 GW short on average.
#[test]
fn a_hand_worked_fleet_is_reproduced_through_the_real_dispatch() {
    let scenario = synthetic::scenario(
        vec![synthetic::thermal("ccgt", 2.0, None)],
        vec![],
        vec![],
        DispatchPolicyKind::RuleBased,
        96,
    );
    let inputs = synthetic::inputs(&[1.5; 96], None, &[("ccgt", 0.9)]);
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Serial,
    );
    let table = table_of(&[("ccgt", 2.0, 1.0, 0.9)]);
    let expected = curve.expected(&table, Power::gigawatts(0.0)).unwrap();
    close(
        expected.hours_per_year.as_hours(),
        0.19 * HOURS_PER_YEAR,
        "hours short a year",
    );
    close(
        expected.energy_per_year.as_gigawatt_hours(),
        0.105 * HOURS_PER_YEAR,
        "energy not served a year, GWh",
    );
    // The reserve lowers every state, and not below no plant: states of 0,
    // 1 and 2 GW become 0, 0.5 and 1.5 GW against the same need of 1.5 GW.
    // By hand: 0.01 x 1.5 + 0.18 x 1.0 + 0.81 x 0 = 0.195 GW short.
    let reserved = curve.expected(&table, Power::gigawatts(0.5)).unwrap();
    close(
        reserved.energy_per_year.as_gigawatt_hours(),
        0.195 * HOURS_PER_YEAR,
        "energy not served a year with a reserve of 0.5 GW, GWh",
    );
}

/// With every availability 1 the calculation is the weather run.
#[test]
fn full_availability_gives_the_weather_run() {
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let (scenario, declared) = synthetic::store_and_cable_system(policy);
        let full = synthetic::at_full_availability(&declared, &scenario);
        let weather = Shortfall::of(&run(&scenario, &full).unwrap());
        let mut curve = ReliabilityCurve::new(
            PooledCase::new(&scenario, &full).unwrap(),
            Execution::Serial,
        );
        let table = table_of(&[("nuclear", 2.0, 1.0, 1.0), ("ccgt", 4.0, 0.5, 1.0)]);
        let expected = curve.expected(&table, Power::gigawatts(0.0)).unwrap();
        close(
            expected.hours_per_year.as_hours(),
            weather.time_short_per_year.as_hours(),
            "hours",
        );
        close(
            expected.energy_per_year.as_gigawatt_hours(),
            weather.unserved_per_year.as_gigawatt_hours(),
            "energy",
        );
    }
}

/// H(a) and E(a) never rise as `a` rises, at any grid point worked out; and
/// the same inputs give the same bits serial and parallel.
#[test]
fn the_curves_fall_with_more_plant_and_serial_equals_parallel() {
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let (scenario, declared) = synthetic::store_and_cable_system(policy);
        let table = table_of(&[("nuclear", 2.0, 0.5, 0.75), ("ccgt", 4.0, 0.1, 0.9)]);
        let mut results = Vec::new();
        for execution in [Execution::Serial, Execution::Parallel] {
            let mut curve =
                ReliabilityCurve::new(PooledCase::new(&scenario, &declared).unwrap(), execution);
            let expected = curve.expected(&table, Power::gigawatts(0.0)).unwrap();
            let points: Vec<_> = curve.points().collect();
            assert!(points.len() > 50, "{} grid points", points.len());
            for pair in points.windows(2) {
                let (low, high) = (&pair[0], &pair[1]);
                assert!(low.0 < high.0);
                assert!(
                    high.1.time_short_per_year <= low.1.time_short_per_year
                        && high.1.unserved_per_year <= low.1.unserved_per_year,
                    "{policy:?}: more plant ({} GW against {} GW) is worse",
                    high.0.as_gigawatts(),
                    low.0.as_gigawatts()
                );
            }
            results.push((expected, points));
        }
        // The same bits: exact equality, not a tolerance.
        assert_eq!(
            results[0], results[1],
            "{policy:?}: serial and parallel differ"
        );
        assert!(results[0].0.hours_per_year.as_hours() > 0.0);
    }
}
