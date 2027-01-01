//! Direction tests: changes whose sign is not in doubt. No magnitudes are
//! pinned here; a failure means the model has a sign wrong somewhere.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_adequacy::{RunInputs, RunResult, load_run_inputs, managed_charging, run};
use grid_core::scenario::Scenario;

/// Scenarios with a shortfall to move: one year, forty years, and forty
/// years with heat and vehicles.
const SHORT_SCENARIOS: [&str; 3] = [
    "scenarios/ccc-cb7-bp-2050.toml",
    "scenarios/ccc-cb7-bp-2050-40y.toml",
    "scenarios/ccc-cb7-bp-2050-40y-heated.toml",
];

const HEATED: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn load(rel: &str) -> (Scenario, RunInputs) {
    let scenario = Scenario::load(&root().join(rel)).unwrap();
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    (scenario, inputs)
}

fn unserved_twh(result: &RunResult) -> f64 {
    result.total_unserved().as_gigawatt_hours() / 1000.0
}

#[test]
fn more_firm_capacity_never_increases_unserved() {
    for rel in SHORT_SCENARIOS {
        let (scenario, inputs) = load(rel);
        let mut previous = f64::INFINITY;
        for factor in [1.0, 1.1, 1.5, 3.0] {
            let mut s = scenario.clone();
            for entry in &mut s.zones[0].fleet {
                if entry.capacity_factor_trace.is_none() {
                    entry.capacity_gw = entry.capacity_gw * factor;
                }
            }
            let unserved = unserved_twh(&run(&s, &inputs).unwrap());
            println!("{rel} firm x{factor}: {unserved:.3} TWh unserved");
            assert!(unserved <= previous + 1e-9, "{rel} at x{factor}");
            previous = unserved;
        }
        assert!(previous < unserved_twh(&run(&scenario, &inputs).unwrap()));
    }
}

#[test]
fn more_storage_never_increases_unserved() {
    for rel in SHORT_SCENARIOS {
        let (scenario, inputs) = load(rel);
        let mut previous = f64::INFINITY;
        for factor in [1.0, 1.1, 1.5, 3.0] {
            let mut s = scenario.clone();
            for store in &mut s.zones[0].storage {
                store.power_gw = store.power_gw * factor;
                store.energy_gwh = store.energy_gwh * factor;
            }
            let unserved = unserved_twh(&run(&s, &inputs).unwrap());
            println!("{rel} storage x{factor}: {unserved:.3} TWh unserved");
            assert!(unserved <= previous + 1e-9, "{rel} at x{factor}");
            previous = unserved;
        }
    }
}

/// The heated scenario with charging as published, or perfectly managed.
fn charging(managed: bool) -> RunResult {
    let (scenario, mut inputs) = load(HEATED);
    if managed {
        assert!(managed_charging(&scenario.zones[0], &mut inputs).unwrap());
    }
    run(&scenario, &inputs).unwrap()
}

fn peak_gw(result: &RunResult) -> f64 {
    result
        .demand
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(0.0, f64::max)
}

#[test]
fn managed_charging_is_no_worse_than_unmanaged_at_the_peak() {
    let (managed, unmanaged) = (peak_gw(&charging(true)), peak_gw(&charging(false)));
    println!("peak: managed {managed:.1} GW, unmanaged {unmanaged:.1} GW");
    assert!(managed <= unmanaged, "{managed:.1} > {unmanaged:.1} GW");
}

#[test]
fn managed_charging_is_no_worse_than_unmanaged_for_unserved_energy() {
    let (managed, unmanaged) = (
        unserved_twh(&charging(true)),
        unserved_twh(&charging(false)),
    );
    println!("unserved: managed {managed:.0} TWh, unmanaged {unmanaged:.0} TWh");
    assert!(managed <= unmanaged, "{managed:.0} > {unmanaged:.0} TWh");
}
