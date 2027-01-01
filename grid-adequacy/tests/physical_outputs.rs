//! Every run's output is checked against what any physical system must
//! satisfy: each zone's energy balances in every half-hour, nothing that
//! cannot be negative is, stores stay within their size and end each
//! period where their charging leaves them.
//!
//! The engines check each period as they go. This is the independent
//! read of the finished result, from the same series the CLI writes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_adequacy::{
    RunResult, check_run_result, load_multi_zone_inputs, load_run_inputs, run, run_multi,
};
use grid_core::scenario::Scenario;
use grid_core::units::{Energy, Power};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed_scenarios() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root().join("scenarios"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    paths.sort();
    paths
}

#[test]
fn every_committed_scenario_balances_in_every_half_hour() {
    let paths = committed_scenarios();
    assert!(paths.len() >= 20, "found {}", paths.len());
    for path in paths {
        let scenario = Scenario::load(&path).unwrap();
        if scenario.zones.len() == 1 {
            let inputs = load_run_inputs(&scenario, &root()).unwrap();
            let result = run(&scenario, &inputs).unwrap();
            check_run_result(&scenario.zones[0], &result).unwrap();
        } else {
            let inputs = load_multi_zone_inputs(&scenario, &root()).unwrap();
            let result = run_multi(&scenario, &inputs).unwrap();
            for (spec, zone) in scenario.zones.iter().zip(&result.zones) {
                check_run_result(spec, &zone.result).unwrap();
            }
        }
    }
}

fn reference() -> (Scenario, RunResult) {
    let scenario = Scenario::load(&root().join("scenarios/ccc-cb7-bp-2050.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let result = run(&scenario, &inputs).unwrap();
    (scenario, result)
}

#[test]
fn a_tampered_result_is_refused_for_the_right_reason() {
    let (scenario, good) = reference();
    let spec = &scenario.zones[0];
    check_run_result(spec, &good).unwrap();

    type Tamper = fn(&mut RunResult);
    let cases: [(&str, Tamper); 7] = [
        ("balance", |r| {
            r.unserved[100] = r.unserved[100] + Power::gigawatts(0.01);
        }),
        ("demand", |r| r.demand[100] = Power::gigawatts(-1.0)),
        ("demand", |r| r.demand[100] = Power::gigawatts(f64::NAN)),
        ("nuclear", |r| {
            r.thermal
                .iter_mut()
                .find(|s| s.tech.as_str() == "nuclear")
                .unwrap()
                .power[100] = Power::gigawatts(-0.5);
        }),
        ("nuclear", |r| {
            r.thermal
                .iter_mut()
                .find(|s| s.tech.as_str() == "nuclear")
                .unwrap()
                .power[100] = Power::gigawatts(500.0);
        }),
        ("state of charge", |r| {
            r.stores[0].soc[100] = Energy::gigawatt_hours(-1.0);
        }),
        ("state of charge", |r| {
            r.stores[0].soc[100] = Energy::gigawatt_hours(1.0e9);
        }),
    ];
    for (expected, tamper) in cases {
        let mut bad = good.clone();
        tamper(&mut bad);
        let message = check_run_result(spec, &bad).unwrap_err().to_string();
        assert!(message.contains(expected), "{expected}: {message}");
        assert!(message.contains("period 100"), "{message}");
    }
}

#[test]
fn series_of_different_lengths_are_refused() {
    let (scenario, mut result) = reference();
    result.curtailment.pop();
    assert!(check_run_result(&scenario.zones[0], &result).is_err());
}
