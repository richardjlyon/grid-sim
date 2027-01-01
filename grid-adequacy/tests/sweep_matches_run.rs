//! M-10: a one-point sweep at the scenario's own values must reproduce a
//! direct run. The sweep runner loads demand once and re-applies the
//! scenario's scaling in memory, so any overlay it forgets to protect
//! from `annual_scale` silently changes the demand it dispatches.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use grid_adequacy::sweep::{Dimension, Execution, run_sweep};
use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::Energy;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn close(a: Energy, b: Energy) -> bool {
    let (a, b) = (a.as_gigawatt_hours(), b.as_gigawatt_hours());
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// Sweep `annual_scale` at `factor` × the scenario's own value and
/// compare with a direct run of the same variant.
fn check(rel: &str, factor: f64) {
    let root = repo_root();
    let scenario = Scenario::load(&root.join(rel)).unwrap();
    let scale = scenario.zones[0].demand.annual_scale * factor;

    let mut direct = scenario.clone();
    direct.zones[0].demand.annual_scale = scale;
    let inputs = load_run_inputs(&direct, &root).unwrap();
    let result = run(&direct, &inputs).unwrap();

    let dimensions = [Dimension::AnnualScale {
        values: vec![scale],
    }];
    let sweep = run_sweep(&scenario, &root, &dimensions, Execution::Serial).unwrap();
    let point = &sweep.points[0];
    for (what, swept, ran) in [
        ("demand", point.demand, result.total_demand_energy()),
        ("unserved", point.unserved, result.total_unserved()),
        ("curtailment", point.curtailment, result.total_curtailment()),
    ] {
        assert!(
            close(swept, ran),
            "{rel} at {factor}x: sweep {what} {} GWh, direct run {} GWh",
            swept.as_gigawatt_hours(),
            ran.as_gigawatt_hours()
        );
    }
}

#[test]
fn heated_scenario_with_vehicles_at_its_own_scale() {
    check("scenarios/ccc-cb7-bp-2050-40y-heated.toml", 1.0);
}

#[test]
fn heated_scenario_with_vehicles_at_a_changed_scale() {
    check("scenarios/ccc-cb7-bp-2050-40y-heated.toml", 1.1);
}

#[test]
fn heated_scenario_without_vehicles() {
    check("scenarios/royal-society-37y-heated.toml", 1.0);
}

#[test]
fn unheated_scenarios() {
    for rel in [
        "scenarios/gb-2024-reference.toml",
        "scenarios/fes2025-ee-2050.toml",
        "scenarios/ccc-cb7-bp-2050.toml",
        "scenarios/royal-society-37y-lean.toml",
    ] {
        check(rel, 1.0);
    }
}

/// The import conventions rewrite imports only. Dropping the vehicle
/// record while its load stays in `demand` would make a later sweep scale
/// that load (the same defect by another route).
#[test]
fn import_conventions_keep_the_vehicle_record() {
    use grid_adequacy::{ImportConvention, apply_import_convention};
    let root = repo_root();
    let scenario = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    assert!(inputs.ev.is_some(), "the scenario declares vehicles");
    let rewritten =
        apply_import_convention(&scenario, &inputs, &ImportConvention::ZeroInSurplus).unwrap();
    assert_eq!(rewritten.ev, inputs.ev);
    assert_eq!(rewritten.heating, inputs.heating);
}
