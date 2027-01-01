//! C-01 controls: the 2024 reference run, deliberately broken, against the
//! yearly gas gate (gas within 5% of 72.79 TWh).
//!
//! **The yearly gate is a closure check** (named so on 20 December 2026,
//! F-01 of the second review). Every supply term but gas is the record or
//! a number fitted to the 2024 record, so the gate checks that the accounts
//! close. It catches a wrong total (half the wind, no imports) and cannot
//! see the weather: constant wind and sun pass it, and a test here says so.
//! The gates that test the weather model, with controls that fail them, are
//! in `held_out_years.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_adequacy::{RunInputs, RunResult, load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::trace::Trace;
use grid_core::units::PerUnit;

/// The gate, as in acceptance_2024.rs.
const GAS_ACTUAL_TWH: f64 = 72.79;
const GAS_TOLERANCE_PERCENT: f64 = 5.0;

fn reference() -> (Scenario, RunInputs) {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let scenario = Scenario::load(&root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    (scenario, inputs)
}

/// Gas error against outturn, percent, and unserved energy in TWh.
fn gas_error_percent(result: &RunResult) -> f64 {
    let gas: f64 = ["ccgt", "ocgt"]
        .iter()
        .map(|tech| result.thermal_energy(tech).unwrap().as_gigawatt_hours() / 1000.0)
        .sum();
    let error = 100.0 * (gas - GAS_ACTUAL_TWH) / GAS_ACTUAL_TWH;
    println!(
        "gas {gas:.2} TWh ({error:+.2}%), unserved {:.3} TWh",
        result.total_unserved().as_gigawatt_hours() / 1000.0
    );
    error
}

fn assert_gate_rejects(what: &str, result: &RunResult) {
    let error = gas_error_percent(result);
    assert!(
        error.abs() > GAS_TOLERANCE_PERCENT,
        "{what} PASSES the 2024 gas gate at {error:+.2}%: the gate cannot tell it from the \
         validated run"
    );
}

#[test]
fn the_unbroken_run_passes_the_gate() {
    let (scenario, inputs) = reference();
    let error = gas_error_percent(&run(&scenario, &inputs).unwrap());
    assert!(error.abs() <= GAS_TOLERANCE_PERCENT);
}

/// The yearly gate cannot see the weather. Kept as a running test so the
/// gate is never again read as evidence of weather skill.
#[test]
fn the_yearly_gas_gate_is_a_closure_check_constant_weather_passes_it() {
    let (scenario, mut inputs) = reference();
    for trace in inputs.capacity_factors.values_mut() {
        let n = trace.len();
        let mean = trace.values().iter().map(|cf| cf.value()).sum::<f64>() / n as f64;
        *trace = Trace::from_parts(trace.start(), vec![PerUnit::new(mean); n]).unwrap();
    }
    let error = gas_error_percent(&run(&scenario, &inputs).unwrap());
    assert!(
        error.abs() <= GAS_TOLERANCE_PERCENT,
        "constant weather now FAILS the yearly gas gate at {error:+.2}%: the gate has gained \
         sight of the weather; say so in the docs"
    );
}

#[test]
fn half_the_wind_must_fail_the_gas_gate() {
    let (mut scenario, inputs) = reference();
    for entry in &mut scenario.zones[0].fleet {
        if entry.technology.as_str().ends_with("_wind") {
            entry.capacity_gw = entry.capacity_gw * 0.5;
        }
    }
    assert_gate_rejects("half the wind", &run(&scenario, &inputs).unwrap());
}

#[test]
fn no_imports_must_fail_the_gas_gate() {
    let (scenario, mut inputs) = reference();
    let before = inputs.exogenous.len();
    inputs.exogenous.retain(|e| e.label != "net_imports");
    assert_eq!(inputs.exogenous.len(), before - 1);
    assert_gate_rejects("no imports", &run(&scenario, &inputs).unwrap());
}
