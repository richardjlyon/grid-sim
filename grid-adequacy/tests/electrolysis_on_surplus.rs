//! Electrolysers that run on surplus (`pathway-imports-and-flexibility`,
//! approved 20 December 2026): an `electrolysis` load draws only power
//! that would otherwise be thrown away, after the stores have taken what
//! they can, up to its capacity and its energy for the calendar year. It
//! never adds to a shortfall and never moves plant or stores.
//!
//! Every expected value below is worked by hand from the inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{ELECTROLYSIS_LABEL, ExogenousSupply, RunInputs, RunResult, run, run_multi};
use grid_core::GridError;
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, ElectrolysisSpec, ExogenousReliability, FleetEntry,
    Horizon, Scenario, StorageKind, StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

const START: &str = "2050-01-01T00:00:00Z";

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

/// An empty battery with no losses.
fn battery(power: f64, energy: f64) -> StorageSpec {
    StorageSpec {
        kind: StorageKind::Battery,
        power_gw: Power::gigawatts(power),
        energy_gwh: Energy::gigawatt_hours(energy),
        round_trip_efficiency: PerUnit::new(1.0),
        dispatch_order: 1,
        initial_soc: Some(PerUnit::new(0.0)),
        shift_duration: None,
        daily_volume_limit: None,
    }
}

fn electrolysers(capacity_gw: f64, annual_energy_gwh: Option<f64>) -> ElectrolysisSpec {
    ElectrolysisSpec {
        capacity_gw: Power::gigawatts(capacity_gw),
        annual_energy_twh: annual_energy_gwh.map(Energy::gigawatt_hours),
    }
}

fn scenario_at(
    start: &str,
    storage: Vec<StorageSpec>,
    electrolysis: Option<ElectrolysisSpec>,
    periods: usize,
) -> Scenario {
    let first = UtcInstant::parse(start).unwrap();
    Scenario {
        schema_version: 11,
        name: "synthetic-electrolysis".to_owned(),
        description: None,
        horizon: Horizon {
            start: start.to_owned(),
            end: first.plus_periods(periods as i64 - 1).to_string(),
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
                electrolysis,
            },
            exogenous_supply: vec![],
            fleet: vec![thermal("ccgt", 1.0)],
            storage,
        }],
        links: vec![],
        dispatch: Dispatch {
            flow_signal: Default::default(),
            policy: DispatchPolicyKind::RuleBased,
        },
        constraints: None,
        solver: None,
        pricing: None,
    }
}

fn scenario(
    storage: Vec<StorageSpec>,
    electrolysis: Option<ElectrolysisSpec>,
    periods: usize,
) -> Scenario {
    scenario_at(START, storage, electrolysis, periods)
}

/// Demand, and a must-take supply (wind, say) given directly.
fn inputs_at(start: &str, demand_gw: &[f64], must_take_gw: &[f64]) -> RunInputs {
    let trace = |values: &[f64]| {
        Trace::from_parts(
            UtcInstant::parse(start).unwrap(),
            values.iter().map(|&v| Power::gigawatts(v)).collect(),
        )
        .unwrap()
    };
    RunInputs {
        demand: trace(demand_gw),
        capacity_factors: BTreeMap::new(),
        exogenous: vec![ExogenousSupply {
            label: "wind".to_owned(),
            imports: false,
            reliability: ExogenousReliability::Variable,
            trace: trace(must_take_gw),
        }],
        availability: BTreeMap::new(),
        heating: None,
        ev: None,
    }
}

fn inputs(demand_gw: &[f64], must_take_gw: &[f64]) -> RunInputs {
    inputs_at(START, demand_gw, must_take_gw)
}

fn gw(series: &[Power]) -> Vec<f64> {
    series.iter().map(|p| p.as_gigawatts()).collect()
}

/// What the electrolysers drew, period by period, as a positive load.
fn drawn(result: &RunResult) -> Vec<f64> {
    let series = result
        .exogenous
        .iter()
        .find(|s| s.label == ELECTROLYSIS_LABEL)
        .unwrap_or_else(|| panic!("no {ELECTROLYSIS_LABEL} series in the result"));
    assert!(!series.imports);
    series.power.iter().map(|p| -p.as_gigawatts()).collect()
}

/// Surplus of 3 GW then 1 GW against 2 GW of electrolysers: they draw 2
/// then 1, and 1 then 0 is thrown away.
#[test]
fn electrolysers_take_surplus_up_to_their_capacity() {
    let scenario = scenario(vec![], Some(electrolysers(2.0, None)), 2);
    let result = run(&scenario, &inputs(&[5.0, 5.0], &[8.0, 6.0])).unwrap();
    assert_eq!(drawn(&result), vec![2.0, 1.0]);
    assert_eq!(gw(&result.curtailment), vec![1.0, 0.0]);
}

/// With no surplus they draw nothing, and the shortfall is the one the
/// same run has without them: 10 GW of demand, 8 of wind, 1 of plant.
#[test]
fn electrolysers_draw_nothing_without_surplus_and_never_add_to_a_shortfall() {
    let with = scenario(vec![], Some(electrolysers(2.0, None)), 1);
    let without = scenario(vec![], None, 1);
    let result = run(&with, &inputs(&[10.0], &[8.0])).unwrap();
    let plain = run(&without, &inputs(&[10.0], &[8.0])).unwrap();
    assert_eq!(drawn(&result), vec![0.0]);
    assert_eq!(gw(&result.unserved), vec![1.0]);
    assert_eq!(result.unserved, plain.unserved);
    assert_eq!(result.thermal, plain.thermal);
}

/// The stores take surplus first. Of 3 GW spare a 1 GW battery takes 1,
/// 1.5 GW of electrolysers take 1.5 and 0.5 is thrown away. The battery
/// does exactly what it does without the electrolysers.
#[test]
fn the_stores_charge_before_the_electrolysers() {
    let with = scenario(vec![battery(1.0, 100.0)], Some(electrolysers(1.5, None)), 1);
    let without = scenario(vec![battery(1.0, 100.0)], None, 1);
    let result = run(&with, &inputs(&[5.0], &[8.0])).unwrap();
    let plain = run(&without, &inputs(&[5.0], &[8.0])).unwrap();
    assert_eq!(gw(&result.stores[0].charge), vec![1.0]);
    assert_eq!(drawn(&result), vec![1.5]);
    assert_eq!(gw(&result.curtailment), vec![0.5]);
    assert_eq!(result.stores, plain.stores);
}

/// The yearly energy is a ceiling for each calendar year. With 1.5 GWh
/// allowed and 3 GW spare in every half-hour: 2 GW (1 GWh), then 1 GW
/// (the last 0.5 GWh), then nothing. The run starts at 22:30 on 31
/// December, so its fourth half-hour opens a new year and a new
/// allowance: 2 GW again.
#[test]
fn the_yearly_energy_is_a_ceiling_that_starts_again_each_calendar_year() {
    let start = "2050-12-31T22:30:00Z";
    let scenario = scenario_at(start, vec![], Some(electrolysers(2.0, Some(1.5))), 4);
    let result = run(&scenario, &inputs_at(start, &[5.0; 4], &[8.0; 4])).unwrap();
    assert_eq!(drawn(&result), vec![2.0, 1.0, 0.0, 2.0]);
    assert_eq!(gw(&result.curtailment), vec![1.0, 2.0, 3.0, 1.0]);
}

/// A capacity or a yearly energy that is negative or not a number is
/// refused when the scenario is checked.
#[test]
fn a_bad_capacity_or_energy_is_refused() {
    for bad in [
        electrolysers(-1.0, None),
        electrolysers(f64::NAN, None),
        electrolysers(2.0, Some(-1.0)),
        electrolysers(2.0, Some(f64::INFINITY)),
    ] {
        let err = scenario(vec![], Some(bad), 1).validate().unwrap_err();
        assert!(
            matches!(err, GridError::InvalidScenario { .. }),
            "unexpected error {err:?}"
        );
        assert!(err.to_string().contains("electrolysis"), "err: {err}");
    }
}

/// The multi-zone engine and the optimiser do not run electrolysers yet.
/// They say so; they do not run and leave them out.
#[test]
fn the_other_run_paths_refuse_electrolysers() {
    let scenario = scenario(vec![], Some(electrolysers(2.0, None)), 1);
    let multi = grid_adequacy::MultiZoneInputs {
        zones: vec![grid_adequacy::ZoneInputs {
            id: ZoneId::new("GB"),
            inputs: inputs(&[5.0], &[8.0]),
            budgets: BTreeMap::new(),
            pricing: None,
        }],
        link_capabilities: vec![],
    };
    for err in [
        run_multi(&scenario, &multi).unwrap_err(),
        grid_adequacy::run_multi_lp(&scenario, &multi).unwrap_err(),
    ] {
        assert!(
            matches!(err, GridError::UnsupportedFeature { .. }),
            "unexpected error {err:?}"
        );
        assert!(err.to_string().contains("electrolysis"), "err: {err}");
    }
}
