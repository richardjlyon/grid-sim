//! `storage-cycling`, task 2.3: pumped storage in 2024 under the `cycling`
//! store policy, against what it really generated.
//!
//! The 2024 file feeds pumped storage in as an observed trace. Here the
//! trace is taken out and the pumped-storage store is left to act.
//!
//! PASS MARK, fixed on 20 December 2026 before the first run (commit
//! a7080a1, `docs/notes/publication-gate-results.md`) and not to be
//! moved: modelled pumped-storage discharge within 20% of the 1.88 TWh
//! observed (Elexon FUELHH, gross), that is 1.50 to 2.26 TWh. A miss is
//! `#[ignore]`d with the finding; it is never made to pass by changing
//! the mark or the scenario.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use grid_adequacy::{RunResult, load_run_inputs, run};
use grid_core::scenario::{DispatchPolicyKind, Scenario};

const OBSERVED_TWH: f64 = 1.88;
const PASS_BAND_TWH: std::ops::RangeInclusive<f64> = 1.50..=2.26;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The 2024 run with the observed pumped-storage trace removed, under
/// `policy`.
fn run_2024_without_the_trace(policy: DispatchPolicyKind) -> RunResult {
    let mut scenario = Scenario::load(&root().join("scenarios/gb-2024-reference.toml")).unwrap();
    scenario.dispatch.policy = policy;
    let zone = &mut scenario.zones[0];
    let before = zone.exogenous_supply.len();
    zone.exogenous_supply
        .retain(|supply| supply.label != "pumped_storage_net");
    assert_eq!(zone.exogenous_supply.len() + 1, before);
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    run(&scenario, &inputs).unwrap()
}

fn twh(series: &[grid_core::units::Power]) -> f64 {
    series.iter().map(|p| p.as_gigawatts()).sum::<f64>() * 0.5 / 1000.0
}

fn store_discharge_twh(result: &RunResult, label: &str) -> f64 {
    let store = result.stores.iter().find(|s| s.label == label).unwrap();
    twh(&store.discharge)
}

fn gas_twh(result: &RunResult) -> f64 {
    result
        .thermal
        .iter()
        .filter(|t| matches!(t.tech.as_str(), "ccgt" | "ocgt"))
        .map(|t| twh(&t.power))
        .sum()
}

/// What the run gives, pinned whether or not it meets the mark.
#[test]
fn the_2024_cycling_run_is_pinned() {
    let cycled = run_2024_without_the_trace(DispatchPolicyKind::Cycling);
    let ruled = run_2024_without_the_trace(DispatchPolicyKind::RuleBased);
    let figures = [
        (
            "pumped_discharge_twh",
            store_discharge_twh(&cycled, "pumped_hydro"),
        ),
        (
            "battery_discharge_twh",
            store_discharge_twh(&cycled, "battery"),
        ),
        ("curtailment_twh", twh(&cycled.curtailment)),
        ("gas_twh", gas_twh(&cycled)),
        ("unserved_twh", twh(&cycled.unserved)),
        (
            "rule_based.pumped_discharge_twh",
            store_discharge_twh(&ruled, "pumped_hydro"),
        ),
        ("rule_based.curtailment_twh", twh(&ruled.curtailment)),
        ("rule_based.gas_twh", gas_twh(&ruled)),
    ];
    for (name, value) in figures {
        eprintln!("storage_cycling.gb2024.{name} = {value}");
        pins::num(&format!("storage_cycling.gb2024.{name}"), value, 1e-6);
    }
}

/// The comparison with outturn.
#[test]
#[ignore = "storage-cycling 2.3: KNOWN FAILURE. Modelled pumped storage generates 0.10 TWh in 2024 against 1.88 observed (mark 1.50 to 2.26). The rule charges from surplus only and 2024 has 0.14 TWh of it; real pumped storage fills overnight from running plant."]
fn modelled_pumped_storage_is_within_a_fifth_of_2024_outturn() {
    let cycled = run_2024_without_the_trace(DispatchPolicyKind::Cycling);
    let modelled = store_discharge_twh(&cycled, "pumped_hydro");
    assert!(
        PASS_BAND_TWH.contains(&modelled),
        "modelled {modelled} TWh against {OBSERVED_TWH} TWh observed"
    );
}
