//! M-12: the engine must refuse non-finite or unphysical series, and a
//! diagnostic handed one must return, not loop.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration as Wait;

use grid_adequacy::{RunInputs, load_run_inputs, residual_demand_bins, run};
use grid_core::GridError;
use grid_core::scenario::Scenario;
use grid_core::trace::Trace;
use grid_core::units::{PerUnit, Power};

fn reference() -> (Scenario, RunInputs) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let scenario = Scenario::load(&root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    (scenario, inputs)
}

fn with_value<U: Copy>(trace: &Trace<U>, index: usize, value: U) -> Trace<U> {
    let mut values = trace.values().to_vec();
    values[index] = value;
    Trace::from_parts(trace.start(), values).unwrap()
}

fn assert_refused(what: &str, scenario: &Scenario, inputs: &RunInputs) {
    let outcome = run(scenario, inputs);
    assert!(
        matches!(outcome, Err(GridError::InvalidRunInputs { .. })),
        "{what}: expected InvalidRunInputs, got {:?}",
        outcome.map(|r| r.total_unserved())
    );
}

#[test]
fn unphysical_series_are_refused_before_dispatch() {
    let (scenario, good) = reference();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut inputs = good.clone();
        inputs.demand = with_value(&good.demand, 1000, Power::gigawatts(bad));
        assert_refused(&format!("demand {bad}"), &scenario, &inputs);
    }
    let tech = good.capacity_factors.keys().next().unwrap().clone();
    for bad in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        let mut inputs = good.clone();
        let trace = with_value(&good.capacity_factors[&tech], 1000, PerUnit::new(bad));
        inputs.capacity_factors.insert(tech.clone(), trace);
        assert_refused(&format!("capacity factor {bad}"), &scenario, &inputs);
    }
    // Exogenous supply is signed (exports, pumping), so only non-finite
    // values are unphysical.
    for bad in [f64::NAN, f64::INFINITY] {
        let mut inputs = good.clone();
        inputs.exogenous[0].trace =
            with_value(&good.exogenous[0].trace, 1000, Power::gigawatts(bad));
        assert_refused(&format!("exogenous {bad}"), &scenario, &inputs);
    }
}

#[test]
fn a_nan_residual_is_an_error_not_an_endless_loop() {
    let (scenario, inputs) = reference();
    let mut result = run(&scenario, &inputs).unwrap();
    result.demand[1000] = Power::gigawatts(f64::NAN);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || tx.send(residual_demand_bins(&result).is_err()));
    assert_eq!(
        rx.recv_timeout(Wait::from_secs(20)),
        Ok(true),
        "residual_demand_bins must return an error within 20 s"
    );
}
