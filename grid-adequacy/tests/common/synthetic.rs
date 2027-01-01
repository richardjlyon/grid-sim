//! Small made-up systems for the reliability-with-breakdowns tests.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{AvailabilityModel, ExogenousSupply, RunInputs};
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, ExogenousReliability, FleetEntry, Horizon, LinkSpec,
    Scenario, StorageKind, StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

pub const START: &str = "2050-01-01T00:00:00Z";

pub fn thermal(tech: &str, capacity_gw: f64, minimum_output: Option<f64>) -> FleetEntry {
    FleetEntry {
        technology: TechId::new(tech),
        capacity_gw: Power::gigawatts(capacity_gw),
        capacity_factor_scale: None,
        minimum_output: minimum_output.map(PerUnit::new),
        capacity_factor_trace: None,
        availability: None,
        reliability: None,
        inertia_h: None,
        synchronous: None,
        energy_budget: None,
    }
}

pub fn battery(power_gw: f64, energy_gwh: f64, initial_soc: f64) -> StorageSpec {
    StorageSpec {
        kind: StorageKind::Battery,
        power_gw: Power::gigawatts(power_gw),
        energy_gwh: Energy::gigawatt_hours(energy_gwh),
        round_trip_efficiency: PerUnit::new(1.0),
        dispatch_order: 1,
        initial_soc: Some(PerUnit::new(initial_soc)),
        shift_duration: None,
        daily_volume_limit: None,
    }
}

/// A cable from GB to a neighbour that is not modelled.
pub fn cable(capacity_gw: f64, stress_factor: f64) -> LinkSpec {
    LinkSpec {
        name: Some("cable".to_owned()),
        from: ZoneId::new("GB"),
        to: ZoneId::new("EXT"),
        capacity_gw: Power::gigawatts(capacity_gw),
        reverse_capacity_gw: None,
        capability_trace: None,
        availability: PerUnit::new(0.95),
        loss: PerUnit::new(0.02),
        stress_factor: Some(PerUnit::new(stress_factor)),
    }
}

pub fn scenario(
    fleet: Vec<FleetEntry>,
    storage: Vec<StorageSpec>,
    links: Vec<LinkSpec>,
    policy: DispatchPolicyKind,
    periods: usize,
) -> Scenario {
    let start = UtcInstant::parse(START).unwrap();
    Scenario {
        schema_version: 11,
        name: "synthetic-breakdowns".to_owned(),
        description: None,
        horizon: Horizon {
            start: START.to_owned(),
            end: start.plus_periods(periods as i64 - 1).to_string(),
            weather_years: WeatherYears::All,
        },
        zones: vec![ZoneSpec {
            pricing: None,
            id: ZoneId::new("GB"),
            demand: DemandSpec {
                base_profile: "unused-in-synthetic-runs".into(),
                column: "underlying_demand".to_owned(),
                extra_profiles: vec![],
                annual_scale: 1.0,
                extra_demand_gw: Power::gigawatts(0.0),
                heating: None,
                ev: None,
                electrolysis: None,
            },
            exogenous_supply: vec![],
            fleet,
            storage,
        }],
        links,
        dispatch: Dispatch {
            flow_signal: Default::default(),
            policy,
        },
        constraints: None,
        solver: None,
        pricing: None,
    }
}

pub fn trace_gw(values: &[f64]) -> Trace<Power> {
    Trace::from_parts(
        UtcInstant::parse(START).unwrap(),
        values.iter().map(|&v| Power::gigawatts(v)).collect(),
    )
    .unwrap()
}

/// Inputs with a demand series, optional must-take supply, and the
/// availability of each named technology (flat).
pub fn inputs(
    demand_gw: &[f64],
    exogenous_gw: Option<&[f64]>,
    availability: &[(&str, f64)],
) -> RunInputs {
    RunInputs {
        demand: trace_gw(demand_gw),
        capacity_factors: BTreeMap::new(),
        exogenous: exogenous_gw
            .map(|values| {
                vec![ExogenousSupply {
                    label: "must-take".to_owned(),
                    imports: false,
                    reliability: ExogenousReliability::Variable,
                    trace: trace_gw(values),
                }]
            })
            .unwrap_or_default(),
        availability: availability
            .iter()
            .map(|(tech, a)| {
                (
                    TechId::new(*tech),
                    AvailabilityModel::flat(PerUnit::new(*a)).unwrap(),
                )
            })
            .collect(),
        heating: None,
        ev: None,
    }
}

/// The made-up system with a store and a cable: a nuclear plant with a
/// floor, gas, a wind-like must-take supply, a battery, a stress cable.
/// Returns the scenario and inputs at the declared availabilities.
pub fn store_and_cable_system(policy: DispatchPolicyKind) -> (Scenario, RunInputs) {
    let periods = 960;
    let demand: Vec<f64> = (0..periods)
        .map(|t| {
            let t = t as f64;
            5.2 + 2.6 * (t / 7.0).sin() + 0.6 * (t / 1.3).sin()
        })
        .collect();
    let wind: Vec<f64> = (0..periods)
        .map(|t| 1.5 + 1.5 * (t as f64 / 11.0 + 1.0).sin())
        .collect();
    let scenario = scenario(
        vec![
            thermal("nuclear", 2.0, Some(0.8)),
            thermal("ccgt", 4.0, None),
        ],
        vec![battery(1.0, 2.0, 0.5)],
        vec![cable(1.0, 0.6)],
        policy,
        periods,
    );
    (
        scenario,
        inputs(&demand, Some(&wind), &[("nuclear", 0.75), ("ccgt", 0.9)]),
    )
}

/// The same inputs with every dispatchable availability set to 1.
pub fn at_full_availability(inputs: &RunInputs, scenario: &Scenario) -> RunInputs {
    let mut full = inputs.clone();
    for entry in scenario.zones[0]
        .fleet
        .iter()
        .filter(|e| e.capacity_factor_trace.is_none())
    {
        full.availability.insert(
            entry.technology.clone(),
            AvailabilityModel::flat(PerUnit::new(1.0)).unwrap(),
        );
    }
    full
}
