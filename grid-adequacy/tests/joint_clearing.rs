//! Joint clearing of surplus (`joint-flow-clearing`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_adequacy::{MultiZoneRunResult, load_multi_zone_inputs, run_multi, scenario_for_year};
use grid_core::scenario::{FlowSignal, Scenario};
use grid_core::units::{PerUnit, Power};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A committed file under `joint_surplus`, the rule this file tests. The
/// Clean Power 2030 files declared it until 20 December 2026 and now
/// declare `joint` (`border-optimiser`).
fn load(name: &str, year: i32) -> Scenario {
    let mut scenario = Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap();
    // These tests are about the border rule. The Clean Power 2030 files name
    // `cycling` (R3-C2); stores are held to the rule they were written under.
    scenario.dispatch.policy = grid_core::scenario::DispatchPolicyKind::RuleBased;
    if scenario.zones.len() > 1 {
        scenario.dispatch.flow_signal = FlowSignal::JointSurplus;
    }
    scenario_for_year(&scenario, year).unwrap()
}

fn dispatch(scenario: &Scenario) -> MultiZoneRunResult {
    let inputs = load_multi_zone_inputs(scenario, &root()).unwrap();
    run_multi(scenario, &inputs).unwrap()
}

fn curtailment_gwh(result: &MultiZoneRunResult) -> f64 {
    result
        .zones
        .iter()
        .map(|z| z.result.total_curtailment().as_gigawatt_hours())
        .sum()
}

/// The requirement in the proposal: with unlimited wires, curtailment is
/// that of the single zone. The old rule leaves 16 to 20 TWh a year more.
/// What remains (under 1%) is storage: each zone's stores serve only their
/// own zone, so they empty at different times.
#[test]
fn unlimited_wires_curtail_no_more_than_one_zone() {
    for year in [1990, 2010, 2024] {
        let one_zone = curtailment_gwh(&dispatch(&load("cp2030-gb-copperplate", year)));
        let mut unlimited = load("cp2030-3zone-plannedwire", year);
        for link in &mut unlimited.links {
            link.capacity_gw = Power::gigawatts(1e4);
            link.reverse_capacity_gw = None;
            link.capability_trace = None;
        }
        let joint = curtailment_gwh(&dispatch(&unlimited));
        assert!(
            (joint / one_zone - 1.0).abs() < 0.01,
            "{year}: {joint} GWh against {one_zone} GWh in one zone"
        );
        unlimited.dispatch.flow_signal = FlowSignal::Scarcity;
        let old = curtailment_gwh(&dispatch(&unlimited));
        assert!(old > one_zone + 10_000.0, "{year}: {old}");
    }
}

/// Neither the order of links nor the order of zones matters.
#[test]
fn the_order_of_links_and_zones_does_not_matter() {
    let written = load("cp2030-3zone-2024wire", 2010);
    let mut reordered = written.clone();
    reordered.links.reverse();
    reordered.zones.reverse();
    let (first, second) = (dispatch(&written), dispatch(&reordered));
    for zone in &first.zones {
        let other = second.zone(zone.id.as_str()).unwrap();
        let moved = zone.result.total_curtailment().as_gigawatt_hours()
            - other.total_curtailment().as_gigawatt_hours();
        assert!(moved.abs() < 1e-6, "{}: {moved} GWh", zone.id);
    }
}

/// Net energy a link carried over the run, GWh (half-hourly periods).
fn net_gwh(home_end: &[Power]) -> f64 {
    home_end.iter().map(|p| p.as_gigawatts()).sum::<f64>() * 0.5
}

/// Second blind review, F-03: a zone's name is a label, so renaming zones
/// must not move a flow. The test above checks curtailment only.
#[test]
#[ignore = "F-03: KNOWN FAILURE. Renaming two zones moves B4 by 1,109 GWh in 2010 weather (11,265 against 10,156): after surplus is shared, the shortage step settles the wires one at a time in zone-name order. The border optimiser replaces that step."]
fn renaming_zones_does_not_move_a_flow() {
    let path = root().join("scenarios/cp2030-3zone-2024wire.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let renamed_text = text
        .replace("\"NSCO\"", "\"ZN\"")
        .replace("\"RGB\"", "\"AAA\"");
    assert_ne!(renamed_text, text);
    let written = load("cp2030-3zone-2024wire", 2010);
    let mut renamed = Scenario::from_toml_str(&renamed_text).unwrap();
    renamed.dispatch.flow_signal = FlowSignal::JointSurplus;
    let renamed = scenario_for_year(&renamed, 2010).unwrap();
    let (first, second) = (dispatch(&written), dispatch(&renamed));
    for (as_written, as_renamed) in first.links.iter().zip(&second.links) {
        let moved = net_gwh(&as_written.home_end) - net_gwh(&as_renamed.home_end);
        assert!(
            moved.abs() < 1.0,
            "{}: {moved} GWh ({} against {})",
            as_written.name,
            net_gwh(&as_written.home_end),
            net_gwh(&as_renamed.home_end)
        );
    }
}

/// A network with losses is refused, not approximated.
#[test]
fn links_with_losses_are_refused() {
    let mut lossy = load("cp2030-3zone-plannedwire", 2010);
    lossy.links[0].loss = PerUnit::new(0.02);
    let inputs = load_multi_zone_inputs(&lossy, &root()).unwrap();
    let error = run_multi(&lossy, &inputs).unwrap_err().to_string();
    assert!(error.contains("joint_surplus"), "{error}");
}
