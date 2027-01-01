//! F-16: the least-unserved optimiser reports its unserved energy and
//! nothing else.
//!
//! That optimiser minimises unserved energy and is indifferent to the rest,
//! so which plant ran, what was thrown away and what the stores did are
//! whatever the solver returned (839 TWh of backup where the simple rule
//! burns 164 on the 2024 file). `run_multi_lp` and the rolling form now
//! hand back unserved energy only. The full answer stays reachable under a
//! name that says its split is not determined, for the tests of energy
//! balance and repeatability, and for the store search's read of the
//! designated store's charge.
//!
//! The hand-checkable case is the one of `lp_dispatch.rs`: wind [4, 0] GW
//! against demand [2, 2] GW and a lossless battery of 0.9 GWh leaves
//! exactly 0.1 GWh unserved.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{
    MultiZoneInputs, RunInputs, ZoneInputs, run_multi_lp, run_multi_lp_rolling,
    run_multi_lp_rolling_split_undetermined, run_multi_lp_split_undetermined,
};
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, FleetEntry, Horizon, LinkSpec, Scenario, StorageKind,
    StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

const START: &str = "2024-01-01T00:00:00Z";

fn start() -> UtcInstant {
    UtcInstant::parse(START).unwrap()
}

fn horizon(periods: usize) -> Horizon {
    Horizon {
        start: START.to_owned(),
        end: start().plus_periods(periods as i64 - 1).to_string(),
        weather_years: WeatherYears::Years(vec![2024]),
    }
}

fn demand_spec() -> DemandSpec {
    DemandSpec {
        base_profile: "unused-in-synthetic-runs".into(),
        column: "underlying_demand".to_owned(),
        extra_profiles: vec![],
        annual_scale: 1.0,
        extra_demand_gw: Power::gigawatts(0.0),
        heating: None,
        ev: None,
        electrolysis: None,
    }
}

fn thermal(tech: &str, capacity_gw: f64) -> FleetEntry {
    FleetEntry {
        technology: TechId::new(tech),
        capacity_gw: Power::gigawatts(capacity_gw),
        capacity_factor_scale: None,
        minimum_output: None,
        capacity_factor_trace: None,
        availability: None,
        reliability: None,
        inertia_h: None,
        synchronous: None,
        energy_budget: None,
    }
}

fn renewable(tech: &str, capacity_gw: f64) -> FleetEntry {
    FleetEntry {
        technology: TechId::new(tech),
        capacity_gw: Power::gigawatts(capacity_gw),
        capacity_factor_scale: None,
        minimum_output: None,
        capacity_factor_trace: Some(format!("synthetic/{tech}.parquet").into()),
        availability: None,
        reliability: None,
        inertia_h: None,
        synchronous: None,
        energy_budget: None,
    }
}

fn battery(power_gw: f64, energy_gwh: f64, rte: f64, initial_soc: f64) -> StorageSpec {
    StorageSpec {
        kind: StorageKind::Battery,
        power_gw: Power::gigawatts(power_gw),
        energy_gwh: Energy::gigawatt_hours(energy_gwh),
        round_trip_efficiency: PerUnit::new(rte),
        dispatch_order: 1,
        initial_soc: Some(PerUnit::new(initial_soc)),
        shift_duration: None,
        daily_volume_limit: None,
    }
}

fn zone(id: &str, fleet: Vec<FleetEntry>, storage: Vec<StorageSpec>) -> ZoneSpec {
    ZoneSpec {
        pricing: None,
        id: ZoneId::new(id),
        demand: demand_spec(),
        exogenous_supply: vec![],
        fleet,
        storage,
    }
}

fn link(name: &str, from: &str, to: &str, cap: f64) -> LinkSpec {
    LinkSpec {
        name: Some(name.to_owned()),
        from: ZoneId::new(from),
        to: ZoneId::new(to),
        capacity_gw: Power::gigawatts(cap),
        reverse_capacity_gw: None,
        capability_trace: None,
        availability: PerUnit::new(1.0),
        loss: PerUnit::new(0.0),
        stress_factor: None,
    }
}

fn scenario(zones: Vec<ZoneSpec>, links: Vec<LinkSpec>, periods: usize) -> Scenario {
    Scenario {
        schema_version: 6,
        name: "synthetic-lp".to_owned(),
        description: None,
        horizon: horizon(periods),
        zones,
        links,
        dispatch: Dispatch {
            flow_signal: Default::default(),
            policy: DispatchPolicyKind::RuleBased,
        },
        constraints: None,
        solver: None,
        pricing: None,
    }
}

fn power_trace(values: &[f64]) -> Trace<Power> {
    Trace::from_parts(
        start(),
        values.iter().map(|&v| Power::gigawatts(v)).collect(),
    )
    .unwrap()
}

fn cf_trace(values: &[f64]) -> Trace<PerUnit> {
    Trace::from_parts(start(), values.iter().map(|&v| PerUnit::new(v)).collect()).unwrap()
}

fn zone_inputs(id: &str, demand_gw: &[f64], cf: &[(&str, &[f64])]) -> ZoneInputs {
    ZoneInputs {
        pricing: None,
        id: ZoneId::new(id),
        inputs: RunInputs {
            demand: power_trace(demand_gw),
            capacity_factors: cf
                .iter()
                .map(|(tech, values)| (TechId::new(*tech), cf_trace(values)))
                .collect::<BTreeMap<_, _>>(),
            exogenous: vec![],
            availability: BTreeMap::new(),
            heating: None,
            ev: None,
        },
        budgets: BTreeMap::new(),
    }
}

fn multi(zones: Vec<ZoneInputs>) -> MultiZoneInputs {
    MultiZoneInputs {
        zones,
        link_capabilities: vec![],
    }
}

fn feasibility_scenario(energy_gwh: f64) -> (Scenario, MultiZoneInputs) {
    let s = scenario(
        vec![zone(
            "Z",
            vec![renewable("onshore_wind", 4.0)],
            vec![battery(10.0, energy_gwh, 1.0, 0.0)],
        )],
        vec![],
        2,
    );
    let inputs = multi(vec![zone_inputs(
        "Z",
        &[2.0, 2.0],
        &[("onshore_wind", &[1.0, 0.0])],
    )]);
    (s, inputs)
}

#[test]
fn a_least_unserved_run_hands_back_unserved_energy_only() {
    let (s, inputs) = feasibility_scenario(0.9);
    let least = run_multi_lp(&s, &inputs).unwrap();
    let unserved = least.total_unserved().as_gigawatt_hours();
    assert!((unserved - 0.1).abs() < 1e-9, "{unserved}");
    assert_eq!(least.zones.len(), 1);
    assert_eq!(least.zones[0].id.as_str(), "Z");
    assert_eq!(least.zones[0].unserved.len(), 2);
}

#[test]
fn the_unserved_energy_is_bit_for_bit_what_the_full_answer_holds() {
    for energy in [0.9, 1.0, 2.0] {
        let (s, inputs) = feasibility_scenario(energy);
        let least = run_multi_lp(&s, &inputs).unwrap();
        let full = run_multi_lp_split_undetermined(&s, &inputs).unwrap();
        assert_eq!(
            least.zones[0].unserved, full.zones[0].result.unserved,
            "{energy} GWh"
        );
        assert_eq!(
            least.total_unserved(),
            full.zones[0].result.total_unserved()
        );
    }
}

#[test]
fn the_rolling_form_hands_back_unserved_energy_only_and_matches_the_full_answer() {
    let (s, inputs) = feasibility_scenario(0.9);
    let least = run_multi_lp_rolling(&s, &inputs, 2, 1).unwrap();
    let full = run_multi_lp_rolling_split_undetermined(&s, &inputs, 2, 1).unwrap();
    assert_eq!(least.zones[0].unserved, full.zones[0].result.unserved);
}

/// The full answer's name and its words say the split is not determined.
#[test]
fn the_full_answer_is_documented_as_having_an_undetermined_split() {
    let text =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lp.rs"))
            .unwrap();
    for name in [
        "pub fn run_multi_lp_split_undetermined",
        "pub fn run_multi_lp_rolling_split_undetermined",
    ] {
        let at = text.find(name).unwrap_or_else(|| panic!("no {name}"));
        let doc: String = text[..at]
            .lines()
            .rev()
            .take_while(|l| l.trim_start().starts_with("///") || l.trim_start().starts_with("#["))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            doc.contains("split is not determined"),
            "{name} needs the words 'split is not determined' in its doc"
        );
    }
}

/// The cross-check example writes the least-unserved leg's unserved energy
/// and nothing else. It cannot be run in a test (it loads the 2024 pack and
/// writes files), so this reads its source: the leg comes from
/// `run_multi_lp` (unserved only), never from the full answer, and has its
/// own writer.
#[test]
fn the_cross_check_example_writes_unserved_energy_only_for_the_least_unserved_leg() {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/dump_xval_lp_legs.rs"),
    )
    .unwrap();
    assert!(!text.contains("run_multi_lp_split_undetermined"));
    assert!(text.contains("fn unserved_csv("), "no unserved-only writer");
    assert!(text.contains("unserved energy only"));
}

/// The two notes that quote the least-unserved leg's gas figures say, in
/// one added sentence each, that the run never determined that split.
#[test]
fn the_notes_that_quote_the_leg_say_its_split_was_never_determined() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    for file in [
        "docs/notes/pypsa-xval-findings.md",
        "scripts/pypsa-xval/first-light.md",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(
            text.contains("never determined by that run"),
            "{file} lacks the sentence"
        );
    }
}
