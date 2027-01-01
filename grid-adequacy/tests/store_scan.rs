//! F-28: sizing one store when there are two.
//!
//! With two stores, unserved energy can rise as one of them grows, and the
//! bisection assumes it cannot. A file with more than one store is scanned
//! across the search range first, and refused if unserved energy rises
//! anywhere as the store grows.
//!
//! The reviewer's case, on today's inputs: the lean Royal Society fleet,
//! 2010 weather alone, wind and solar scaled by 0.8, and a 60,000 GWh
//! battery placed behind the hydrogen store (dispatch order 2). Measured
//! on the Mac Mini: hydrogen of 0 to 2,000 GWh leaves nothing unserved,
//! 5,000 leaves 7,554 GWh, 10,000 leaves 10,677 GWh, 20,000 leaves
//! 7,576 GWh, and 50,000 and above leave nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use grid_adequacy::{
    SolveOptions, load_run_inputs, min_storage_for_zero_unserved, run, scenario_for_year,
};
use grid_core::GridError;
use grid_core::scenario::{Scenario, StorageKind};
use grid_core::units::{Energy, PerUnit, Power};

const LEAN: &str = "scenarios/royal-society-37y-lean.toml";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The reviewer's case, with the battery's dispatch order as given.
fn reviewer_case(battery_order: u8) -> Scenario {
    let base = Scenario::load(&root().join(LEAN)).unwrap();
    let mut s = scenario_for_year(&base, 2010).unwrap();
    for entry in &mut s.zones[0].fleet {
        entry.capacity_gw = entry.capacity_gw * 0.8;
    }
    let mut battery = s.zones[0].storage[0].clone();
    battery.kind = StorageKind::Battery;
    battery.power_gw = Power::gigawatts(100.0);
    battery.energy_gwh = Energy::gigawatt_hours(60_000.0);
    battery.round_trip_efficiency = PerUnit::new(0.88);
    battery.dispatch_order = battery_order;
    if battery_order == 1 {
        s.zones[0].storage[0].dispatch_order = 2;
    }
    s.zones[0].storage.push(battery);
    s
}

/// Unserved energy at a hydrogen size as the search counts it: the record
/// run once, then run again starting every store from the charge it ended
/// the first run with, and the worse of the two. Written out here with the
/// public API, not taken from the solver.
fn unserved_at(scenario: &Scenario, hydrogen_gwh: f64) -> f64 {
    let inputs = load_run_inputs(scenario, &root()).unwrap();
    let mut s = scenario.clone();
    s.zones[0].storage[0].energy_gwh = Energy::gigawatt_hours(hydrogen_gwh);
    let first = run(&s, &inputs).unwrap();
    let first_unserved = first.total_unserved().as_gigawatt_hours();
    for store in &mut s.zones[0].storage {
        let end = first
            .stores
            .iter()
            .find(|series| series.label == store.kind.as_str())
            .and_then(|series| series.soc.last().copied())
            .unwrap();
        let share = end.as_gigawatt_hours() / store.energy_gwh.as_gigawatt_hours();
        store.initial_soc = Some(PerUnit::new(share.clamp(0.0, 1.0)));
    }
    let second = run(&s, &inputs).unwrap();
    first_unserved.max(second.total_unserved().as_gigawatt_hours())
}

/// The two sizes named after "between" in a refusal message.
fn named_sizes(reason: &str) -> (f64, f64) {
    let after = reason
        .split("between ")
        .nth(1)
        .unwrap_or_else(|| panic!("the message names no two sizes: {reason}"));
    let mut sizes = after
        .split(" GWh")
        .take(2)
        .map(|part| part.rsplit(' ').next().unwrap().replace(',', ""));
    let first: f64 = sizes.next().unwrap().parse().unwrap();
    let second: f64 = sizes.next().unwrap().parse().unwrap();
    (first, second)
}

#[test]
fn the_reviewers_two_store_case_is_refused_naming_two_sizes_where_unserved_energy_rises() {
    let scenario = reviewer_case(2);
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let error = min_storage_for_zero_unserved(&scenario, &inputs, 0, &SolveOptions::default())
        .expect_err("a response that rises with store size must be refused");
    let GridError::SolveInfeasible { reason } = error else {
        panic!("wrong error: {error:?}");
    };
    let (small, large) = named_sizes(&reason);
    assert!(small < large, "{reason}");
    // The named sizes really are a rise, measured independently by `run`.
    let at_small = unserved_at(&scenario, small);
    let at_large = unserved_at(&scenario, large);
    assert!(
        at_large > at_small + 1e-3,
        "{small} GWh leaves {at_small}, {large} GWh leaves {at_large}: {reason}"
    );
}

#[test]
fn a_two_store_file_that_passes_says_the_check_was_a_scan_not_a_proof() {
    // The same fleet with the battery first in the order: the response
    // does not rise, so the scan passes.
    let scenario = reviewer_case(1);
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let result =
        min_storage_for_zero_unserved(&scenario, &inputs, 0, &SolveOptions::default()).unwrap();
    let scan = result.scan.expect("a two-store solve reports its scan");
    assert!(scan.sizes_tested >= 10, "{scan:?}");
    assert!(scan.statement().contains("scan"), "{}", scan.statement());
    assert!(
        scan.statement().contains("not a proof"),
        "{}",
        scan.statement()
    );
    assert!(
        scan.statement().contains(&scan.sizes_tested.to_string()),
        "{}",
        scan.statement()
    );
}

#[test]
fn a_one_store_solve_is_not_scanned() {
    let base = Scenario::load(&root().join(LEAN)).unwrap();
    let scenario = scenario_for_year(&base, 2010).unwrap();
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let result =
        min_storage_for_zero_unserved(&scenario, &inputs, 0, &SolveOptions::default()).unwrap();
    assert!(result.scan.is_none());
}

#[test]
fn the_module_comment_no_longer_says_the_fault_has_not_been_observed() {
    let text = std::fs::read_to_string(root().join("grid-adequacy/src/solve.rs")).unwrap();
    assert!(!text.contains("have not been observed"));
    assert!(!text.contains("not been observed"));
}
