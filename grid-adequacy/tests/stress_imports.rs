//! Cables in a shortage (`pathway-imports-and-flexibility`, approved 20
//! December 2026): a link that carries a `stress_factor` delivers into a
//! zone that is short, up to its rating times that factor, and at no
//! other time.
//!
//! "Short" is fixed here: demand is above the zone's own must-take supply
//! plus all of its plant. The cable clears before the stores, as links do
//! in a multi-zone run, and a store never charges from it.
//!
//! Every expected value below is worked by hand from the inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{RunInputs, RunResult, run, run_multi};
use grid_core::GridError;
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, FleetEntry, Horizon, LinkSpec, Scenario, StorageKind,
    StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

const START: &str = "2050-01-01T00:00:00Z";
/// The label the cable's deliveries are reported under.
const SERIES: &str = "interconnection-stress";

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

fn battery(power: f64, energy: f64, initial_soc: f64) -> StorageSpec {
    StorageSpec {
        kind: StorageKind::Battery,
        power_gw: Power::gigawatts(power),
        energy_gwh: Energy::gigawatt_hours(energy),
        round_trip_efficiency: PerUnit::new(1.0),
        dispatch_order: 1,
        initial_soc: Some(PerUnit::new(initial_soc)),
        shift_duration: None,
        daily_volume_limit: None,
    }
}

/// A cable from GB to a neighbour that is not modelled.
fn cable(capacity_gw: f64, stress_factor: Option<f64>) -> LinkSpec {
    LinkSpec {
        name: Some("cable".to_owned()),
        from: ZoneId::new("GB"),
        to: ZoneId::new("EXT"),
        capacity_gw: Power::gigawatts(capacity_gw),
        reverse_capacity_gw: None,
        capability_trace: None,
        availability: PerUnit::new(1.0),
        loss: PerUnit::new(0.0),
        stress_factor: stress_factor.map(PerUnit::new),
    }
}

fn zone(id: &str, fleet: Vec<FleetEntry>, storage: Vec<StorageSpec>) -> ZoneSpec {
    ZoneSpec {
        pricing: None,
        id: ZoneId::new(id),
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
    }
}

fn scenario(
    zones: Vec<ZoneSpec>,
    links: Vec<LinkSpec>,
    policy: DispatchPolicyKind,
    periods: usize,
) -> Scenario {
    let start = UtcInstant::parse(START).unwrap();
    Scenario {
        schema_version: 11,
        name: "synthetic-stress".to_owned(),
        description: None,
        horizon: Horizon {
            start: START.to_owned(),
            end: start.plus_periods(periods as i64 - 1).to_string(),
            weather_years: WeatherYears::All,
        },
        zones,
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

fn gb(
    fleet: Vec<FleetEntry>,
    storage: Vec<StorageSpec>,
    links: Vec<LinkSpec>,
    policy: DispatchPolicyKind,
    periods: usize,
) -> Scenario {
    scenario(vec![zone("GB", fleet, storage)], links, policy, periods)
}

fn inputs(demand_gw: &[f64]) -> RunInputs {
    RunInputs {
        demand: Trace::from_parts(
            UtcInstant::parse(START).unwrap(),
            demand_gw.iter().map(|&v| Power::gigawatts(v)).collect(),
        )
        .unwrap(),
        capacity_factors: BTreeMap::new(),
        exogenous: vec![],
        availability: BTreeMap::new(),
        heating: None,
        ev: None,
    }
}

fn gw(series: &[Power]) -> Vec<f64> {
    series.iter().map(|p| p.as_gigawatts()).collect()
}

/// What the cable delivered, period by period.
fn delivered(result: &RunResult) -> Vec<f64> {
    let series = result
        .exogenous
        .iter()
        .find(|s| s.label == SERIES)
        .unwrap_or_else(|| panic!("no {SERIES} series in the result"));
    assert!(series.imports, "the cable's deliveries count as imports");
    gw(&series.power)
}

fn output(result: &RunResult, tech: &str) -> Vec<f64> {
    gw(&result
        .thermal
        .iter()
        .find(|s| s.tech.as_str() == tech)
        .unwrap()
        .power)
}

/// The proposal's own case: Britain is short and the cable is rated 2 GW
/// at a factor of 0.6. Demand 10 GW against 6 GW of plant leaves 4 GW;
/// the cable brings 1.2 GW and 2.8 GW is unserved.
#[test]
fn a_cable_delivers_its_rating_times_its_stress_factor_in_a_shortage() {
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![cable(2.0, Some(0.6))],
        DispatchPolicyKind::RuleBased,
        2,
    );
    let result = run(&scenario, &inputs(&[10.0, 10.0])).unwrap();
    assert_eq!(delivered(&result), vec![1.2, 1.2]);
    assert_eq!(output(&result, "ccgt"), vec![6.0, 6.0]);
    let unserved = gw(&result.unserved);
    assert!((unserved[0] - 2.8).abs() < 1e-12, "unserved {unserved:?}");
    assert!((unserved[1] - 2.8).abs() < 1e-12, "unserved {unserved:?}");
}

/// With plant to spare the cable carries nothing, and the run is the one
/// the same file gives with no cable at all.
#[test]
fn a_cable_carries_nothing_when_the_zone_is_not_short() {
    let with = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![cable(2.0, Some(0.6))],
        DispatchPolicyKind::RuleBased,
        2,
    );
    let without = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![],
        DispatchPolicyKind::RuleBased,
        2,
    );
    let result = run(&with, &inputs(&[5.0, 6.0])).unwrap();
    let plain = run(&without, &inputs(&[5.0, 6.0])).unwrap();
    assert_eq!(delivered(&result), vec![0.0, 0.0]);
    assert_eq!(result.thermal, plain.thermal);
    assert_eq!(result.unserved, plain.unserved);
    assert_eq!(result.curtailment, plain.curtailment);
}

/// A link with no stress factor stays inert, as before: no series, and
/// the result is the one with no link at all.
#[test]
fn a_link_without_a_stress_factor_stays_inert() {
    let with = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![cable(2.0, None)],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let without = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![],
        DispatchPolicyKind::RuleBased,
        1,
    );
    assert_eq!(
        run(&with, &inputs(&[10.0])).unwrap(),
        run(&without, &inputs(&[10.0])).unwrap()
    );
}

/// The cable clears before the stores. Demand 10 GW, plant 6 GW, cable
/// 1.2 GW: a full 5 GW battery gives the last 2.8 GW and nothing is
/// unserved. Without the cable the same battery would give 4 GW.
#[test]
fn the_stores_discharge_after_the_cable() {
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![battery(5.0, 100.0, 1.0)],
        vec![cable(2.0, Some(0.6))],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let result = run(&scenario, &inputs(&[10.0])).unwrap();
    assert_eq!(delivered(&result), vec![1.2]);
    let discharge = gw(&result.stores[0].discharge);
    assert!(
        (discharge[0] - 2.8).abs() < 1e-12,
        "discharge {discharge:?}"
    );
    assert!(gw(&result.unserved)[0].abs() < 1e-12);
}

/// A store is never charged from the cable. Under `top_up` a half-full
/// battery charges from 1 GW of spare plant in the first period; in the
/// second the zone is 0.5 GW short, the cable covers it and the battery
/// neither charges nor discharges.
#[test]
fn top_up_never_charges_a_store_from_the_cable() {
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![battery(5.0, 100.0, 0.5)],
        vec![cable(2.0, Some(0.6))],
        DispatchPolicyKind::TopUp,
        2,
    );
    let result = run(&scenario, &inputs(&[5.0, 6.5])).unwrap();
    assert_eq!(delivered(&result), vec![0.0, 0.5]);
    assert_eq!(gw(&result.stores[0].charge), vec![1.0, 0.0]);
    assert_eq!(gw(&result.stores[0].discharge), vec![0.0, 0.0]);
    assert_eq!(output(&result, "ccgt"), vec![6.0, 6.0]);
}

/// Availability and loss still multiply: 2 GW × 0.5 available × 0.6 ×
/// (1 − 0.1) lost on the way is 0.54 GW at the receiving end.
#[test]
fn availability_and_loss_multiply_the_stress_factor() {
    let mut link = cable(2.0, Some(0.6));
    link.availability = PerUnit::new(0.5);
    link.loss = PerUnit::new(0.1);
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![link],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let result = run(&scenario, &inputs(&[10.0])).unwrap();
    let got = delivered(&result)[0];
    assert!((got - 0.54).abs() < 1e-12, "delivered {got}");
}

/// Two cables add.
#[test]
fn two_cables_add() {
    let mut second = cable(1.0, Some(0.5));
    second.name = Some("second".to_owned());
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![cable(2.0, Some(0.6)), second],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let result = run(&scenario, &inputs(&[10.0])).unwrap();
    let got = delivered(&result)[0];
    assert!((got - 1.7).abs() < 1e-12, "delivered {got}");
}

/// Where both ends are modelled the neighbour's own plant decides what it
/// can spare, so a stress factor there is refused, not ignored.
#[test]
fn a_stress_factor_between_two_modelled_zones_is_refused() {
    let mut link = cable(2.0, Some(0.6));
    link.to = ZoneId::new("FR");
    let scenario = scenario(
        vec![
            zone("GB", vec![thermal("ccgt", 6.0)], vec![]),
            zone("FR", vec![thermal("ccgt", 6.0)], vec![]),
        ],
        vec![link],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let err = scenario.validate().unwrap_err();
    assert!(
        matches!(err, GridError::InvalidScenario { .. }),
        "unexpected error {err:?}"
    );
    assert!(err.to_string().contains("stress_factor"), "err: {err}");
}

/// The multi-zone engine keeps a one-zone file's links inert. It refuses
/// a stress-factor cable by name; it does not run and leave it out.
#[test]
fn the_multi_zone_path_refuses_a_stress_factor_cable() {
    let scenario = gb(
        vec![thermal("ccgt", 6.0)],
        vec![],
        vec![cable(2.0, Some(0.6))],
        DispatchPolicyKind::RuleBased,
        1,
    );
    let multi = grid_adequacy::MultiZoneInputs {
        zones: vec![grid_adequacy::ZoneInputs {
            id: ZoneId::new("GB"),
            inputs: inputs(&[10.0]),
            budgets: BTreeMap::new(),
            pricing: None,
        }],
        link_capabilities: vec![],
    };
    let err = run_multi(&scenario, &multi).unwrap_err();
    assert!(
        matches!(err, GridError::UnsupportedFeature { .. }),
        "unexpected error {err:?}"
    );
    assert!(err.to_string().contains("stress_factor"), "err: {err}");
    let err = grid_adequacy::run_multi_lp(&scenario, &multi).unwrap_err();
    assert!(
        matches!(err, GridError::UnsupportedFeature { .. }),
        "unexpected error {err:?}"
    );
}

/// The government's cable factors (`data/reference/interconnector-derating.toml`):
/// the three weighted figures the publishers' files use are the sums of
/// the eleven rows, weighted by connection capacity, and each cable's
/// factor is its country factor times its technical adjustment as printed.
#[test]
fn the_weighted_cable_factors_are_the_sums_of_the_published_rows() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../data/reference/interconnector-derating.toml");
    let table: toml::Table = std::fs::read_to_string(path).unwrap().parse().unwrap();
    let cables = table["cable"].as_array().unwrap();
    assert_eq!(cables.len(), 11);
    let num = |cable: &toml::Value, key: &str| cable[key].as_float().unwrap();
    let total: f64 = cables.iter().map(|c| num(c, "capacity_gw")).sum();
    assert!((total - 12.1).abs() < 1e-9, "capacity {total}");
    let weighted = |each: &dyn Fn(&toml::Value) -> f64| -> f64 {
        cables
            .iter()
            .map(|c| num(c, "capacity_gw") * each(c))
            .sum::<f64>()
            / total
    };
    let mean = weighted(&|c| num(c, "factor"));
    let low = weighted(&|c| num(c, "neso_low") * num(c, "technical"));
    let high = weighted(&|c| num(c, "neso_high") * num(c, "technical"));
    for (key, value) in [
        ("weighted_mean", mean),
        ("weighted_low", low),
        ("weighted_high", high),
    ] {
        let stated = table[key].as_float().unwrap();
        assert!(
            (stated - value).abs() < 5e-5,
            "{key}: the file says {stated}, the rows give {value}"
        );
    }
    // The printed factor is the product of its parts, to the rounding of
    // the printed technical adjustment (a point either way).
    for cable in cables {
        let product = num(cable, "pte") * num(cable, "technical");
        assert!(
            (num(cable, "factor") - product).abs() < 0.011,
            "{}: {} against {product}",
            cable["name"],
            num(cable, "factor")
        );
    }
}
