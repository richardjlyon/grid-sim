//! Storage plausibility diagnostics (`storage-diagnostics` change):
//! per-store realised utilisation, the untested-store signal, band
//! attribution of realised discharge, and the three assumption flags.
//!
//! The diagnostics are pure accounting over a COMPLETED run — they can
//! never perturb dispatch (the bit-identity obligation lives in the
//! acceptance and regression suites; here we test the arithmetic).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{
    CCC_CB7_RESIDUAL_DEMAND_2040, CYCLE_DEFINITION, ExogenousSupply, PER_YEAR_BATCH_STORAGE_BASIS,
    RunInputs, StoreDiagnostics, StoreVerdict, diagnose_storage, diagnose_storage_per_year_batch,
    residual_demand_bins, run,
};
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, FleetEntry, Horizon, Scenario, StorageKind,
    StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

const START: &str = "2024-01-01T00:00:00Z";

fn scenario_at(
    start: &str,
    fleet: Vec<FleetEntry>,
    storage: Vec<StorageSpec>,
    periods: usize,
) -> Scenario {
    let start_instant = UtcInstant::parse(start).unwrap();
    let end = start_instant.plus_periods(periods as i64 - 1);
    Scenario {
        schema_version: 5,
        name: "synthetic".to_owned(),
        description: None,
        horizon: Horizon {
            start: start.to_owned(),
            end: end.to_string(),
            weather_years: WeatherYears::Years(vec![2024]),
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

fn scenario(fleet: Vec<FleetEntry>, storage: Vec<StorageSpec>, periods: usize) -> Scenario {
    scenario_at(START, fleet, storage, periods)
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

fn store(kind: StorageKind, power: f64, energy: f64, rte: f64, order: u8) -> StorageSpec {
    StorageSpec {
        kind,
        power_gw: Power::gigawatts(power),
        energy_gwh: Energy::gigawatt_hours(energy),
        round_trip_efficiency: PerUnit::new(rte),
        dispatch_order: order,
        initial_soc: None,
        shift_duration: None,
        daily_volume_limit: None,
    }
}

fn store_with_soc(
    kind: StorageKind,
    power: f64,
    energy: f64,
    rte: f64,
    order: u8,
    initial_soc: f64,
) -> StorageSpec {
    StorageSpec {
        initial_soc: Some(PerUnit::new(initial_soc)),
        ..store(kind, power, energy, rte, order)
    }
}

fn power_trace_at(start: &str, values: &[f64]) -> Trace<Power> {
    Trace::from_parts(
        UtcInstant::parse(start).unwrap(),
        values.iter().map(|&v| Power::gigawatts(v)).collect(),
    )
    .unwrap()
}

fn cf_trace_at(start: &str, values: &[f64]) -> Trace<PerUnit> {
    Trace::from_parts(
        UtcInstant::parse(start).unwrap(),
        values.iter().map(|&v| PerUnit::new(v)).collect(),
    )
    .unwrap()
}

fn inputs_at(
    start: &str,
    demand_gw: &[f64],
    cf: &[(&str, &[f64])],
    exogenous: Vec<ExogenousSupply>,
) -> RunInputs {
    RunInputs {
        demand: power_trace_at(start, demand_gw),
        capacity_factors: cf
            .iter()
            .map(|(tech, values)| (TechId::new(*tech), cf_trace_at(start, values)))
            .collect::<BTreeMap<_, _>>(),
        exogenous,
        availability: BTreeMap::new(),
        heating: None,
        ev: None,
    }
}

fn inputs(demand_gw: &[f64], cf: &[(&str, &[f64])]) -> RunInputs {
    inputs_at(START, demand_gw, cf, vec![])
}

/// Diagnose the single store of a one-store scenario.
fn only_store(scenario: &Scenario, inputs: &RunInputs) -> StoreDiagnostics {
    let result = run(scenario, inputs).unwrap();
    let diagnostics = diagnose_storage(&scenario.zones[0], &result).unwrap();
    assert_eq!(diagnostics.stores.len(), 1, "expected a single store");
    diagnostics.stores[0].clone()
}

// ---------------------------------------------------------------------
// 1. Utilisation metrics
// ---------------------------------------------------------------------

/// Task 1.1/1.2. A store that discharges 5 GWh from a 10 GWh usable
/// capacity has completed 0.5 full-equivalent cycles, and the definition
/// travels with the figure.
#[test]
fn full_equivalent_cycles_are_discharge_energy_over_usable_capacity() {
    // Four periods: two of surplus (charging), two of deficit deep
    // enough that the stack cannot cover it, so the store discharges at
    // its 10 GW rating for one full period = 5 GWh grid-side.
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 10.0, 10.0, 1.0, 1)],
        4,
    );
    // demand 5 GW, wind CF 1.0 → 5 GW surplus, then wind 0 → 5 GW
    // deficit with no stack at all.
    let inputs = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[1.0, 1.0, 0.0, 0.0])]);
    let diag = only_store(&scenario, &inputs);

    // Store starts full (10 GWh), so the surplus periods charge nothing.
    // Both deficit periods discharge 5 GW × 0.5 h = 2.5 GWh each.
    assert!(
        (diag.discharged.as_gigawatt_hours() - 5.0).abs() < 1e-12,
        "discharged {}",
        diag.discharged.as_gigawatt_hours()
    );
    assert!(
        (diag.full_equivalent_cycles - 0.5).abs() < 1e-12,
        "cycles {}",
        diag.full_equivalent_cycles
    );
    // Four half-hours of 2024: 4 / 17_568 of a year, so the per-year
    // rate is the horizon figure divided by that fraction.
    let expected_per_year = 0.5 / (4.0 / 17_568.0);
    assert!(
        (diag.full_equivalent_cycles_per_year - expected_per_year).abs() < 1e-6,
        "per year {}",
        diag.full_equivalent_cycles_per_year
    );
    assert_eq!(
        CYCLE_DEFINITION,
        "full-equivalent cycles = grid-side discharge energy / usable energy capacity"
    );
}

/// Task 1.3. Minimum and maximum SoC are reported with the period each
/// first occurred.
#[test]
fn min_and_max_soc_are_reported_with_their_periods() {
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::Battery,
            10.0,
            10.0,
            1.0,
            1,
            0.5,
        )],
        4,
    );
    // Period 0: 5 GW deficit → discharge 5 GW = 2.5 GWh (SoC 5 → 2.5).
    // Period 1: 5 GW deficit → discharge 5 GW = 2.5 GWh (SoC 2.5 → 0).
    // Periods 2-3: 5 GW surplus → charge 5 GW = 2.5 GWh each
    //              (SoC 0 → 2.5 → 5).
    let inputs = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 1.0, 1.0])]);
    let diag = only_store(&scenario, &inputs);

    assert!(diag.min_soc.as_gigawatt_hours().abs() < 1e-12);
    assert_eq!(diag.min_soc_period, 1);
    assert!((diag.max_soc.as_gigawatt_hours() - 5.0).abs() < 1e-12);
    assert_eq!(diag.max_soc_period, 3);
    assert!((diag.initial_soc.as_gigawatt_hours() - 5.0).abs() < 1e-12);
}

/// Task 1.4. A store that is at full state of charge while the system
/// curtails surplus has its inability to absorb counted.
#[test]
fn periods_full_during_curtailment_are_counted() {
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 1.0, 1.0, 1.0, 1)],
        3,
    );
    // A 5 GW surplus every period against a 1 GW / 1 GWh store that
    // starts full: it can absorb nothing, and 5 GW is curtailed each
    // period.
    let inputs = inputs(&[5.0, 5.0, 5.0], &[("wind", &[1.0, 1.0, 1.0])]);
    let diag = only_store(&scenario, &inputs);

    assert_eq!(diag.periods_full_during_curtailment, 3);
    assert!(diag.charged.as_gigawatt_hours().abs() < 1e-12);
}

/// A store with headroom to spare absorbs what it is offered, so no
/// period is counted even though the system curtails.
#[test]
fn a_store_with_headroom_is_not_counted_as_full_during_curtailment() {
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::Battery,
            1.0,
            100.0,
            1.0,
            1,
            0.0,
        )],
        3,
    );
    // 5 GW surplus, 1 GW store: it charges at its POWER rating every
    // period and 4 GW is curtailed — power-limited, not headroom-limited.
    let inputs = inputs(&[5.0, 5.0, 5.0], &[("wind", &[1.0, 1.0, 1.0])]);
    let diag = only_store(&scenario, &inputs);

    assert_eq!(diag.periods_full_during_curtailment, 0);
    assert!((diag.charged.as_gigawatt_hours() - 1.5).abs() < 1e-12);
}

// ---------------------------------------------------------------------
// 2. The untested-store signal
// ---------------------------------------------------------------------

/// Task 2.1. A store whose state of charge never limits its discharge is
/// reported as never binding — an explicit statement, not a zero.
#[test]
fn a_store_that_never_runs_short_is_reported_as_never_binding() {
    let scenario = scenario(
        vec![renewable("wind", 10.0), thermal("ccgt", 50.0)],
        vec![store(StorageKind::Battery, 10.0, 1_000.0, 1.0, 1)],
        4,
    );
    // The stack covers every deficit, so the store is never reached.
    let inputs = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0, 0.0])]);
    let diag = only_store(&scenario, &inputs);

    assert!(diag.never_binding, "store should never bind");
    assert_eq!(diag.periods_soc_limited_discharge, 0);
    assert!(diag.discharged.as_gigawatt_hours().abs() < 1e-12);
}

/// Task 2.2. Two runs, both with NO unserved energy — one whose store
/// bound in some periods, one whose store never bound — are
/// distinguishable from the diagnostics alone. This is the whole point
/// of the change: adequacy output alone cannot tell them apart.
#[test]
fn a_bound_store_and_an_unexercised_store_are_distinguishable() {
    // Run A: a small first store that empties, with a deep second store
    // behind it, so nothing is ever unserved.
    let scenario_a = scenario(
        vec![renewable("wind", 10.0), thermal("ccgt", 4.0)],
        vec![
            store_with_soc(StorageKind::Battery, 10.0, 1.0, 1.0, 1, 1.0),
            store(StorageKind::PumpedHydro, 10.0, 1_000.0, 1.0, 2),
        ],
        3,
    );
    // 5 GW deficit each period: the 4 GW stack leaves 1 GW for storage.
    // The battery covers it for two periods (SoC 1 → 0.5 → 0), then is
    // empty while 1 GW is still wanted — SoC-limited — and the pumped
    // store covers the rest.
    let deficit = inputs(&[5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0])]);
    let result_a = run(&scenario_a, &deficit).unwrap();
    assert!(
        result_a.total_unserved().as_gigawatt_hours().abs() < 1e-12,
        "run A must serve everything"
    );
    let diag_a = diagnose_storage(&scenario_a.zones[0], &result_a).unwrap();
    let battery = &diag_a.stores[0];
    let pumped = &diag_a.stores[1];

    // Run B: one deep store, never short of energy.
    let scenario_b = scenario(
        vec![renewable("wind", 10.0), thermal("ccgt", 4.0)],
        vec![store(StorageKind::Battery, 10.0, 1_000.0, 1.0, 1)],
        3,
    );
    let result_b = run(&scenario_b, &deficit).unwrap();
    assert!(result_b.total_unserved().as_gigawatt_hours().abs() < 1e-12);
    let diag_b = diagnose_storage(&scenario_b.zones[0], &result_b).unwrap();

    assert!(!battery.never_binding, "run A's battery bound");
    assert_eq!(battery.periods_soc_limited_discharge, 1);
    assert!(pumped.never_binding, "the deep store behind it never bound");
    assert!(
        diag_b.stores[0].never_binding,
        "run B's store never bound — the run says nothing about its adequacy"
    );
    assert_eq!(diag_b.stores[0].periods_soc_limited_discharge, 0);
}

/// "Never binding" covers two very different claims, and the verdict
/// separates them: a store that did nothing, and a store that worked
/// hard but never ran short. The baseline run turned up both — the 2024
/// reference fleet is inert, the Royal Society hydrogen store discharges
/// thousands of TWh and still never binds — so reporting them with one
/// sentence would have been misleading in exactly the direction this
/// change exists to correct.
#[test]
fn the_verdict_separates_an_inert_store_from_an_ample_one() {
    // Inert: a big stack covers every deficit and there is never a
    // surplus, so the store neither charges nor discharges.
    let idle = scenario(
        vec![renewable("wind", 5.0), thermal("ccgt", 50.0)],
        vec![store(StorageKind::Battery, 10.0, 100.0, 1.0, 1)],
        4,
    );
    let steady = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0, 0.0])]);
    let diag = only_store(&idle, &steady);
    assert!(diag.never_binding);
    assert_eq!(diag.verdict(), StoreVerdict::Inert);
    assert!(diag.verdict().as_sentence().starts_with("INERT"));

    // Ample but untested: the store carries real deficits and never runs
    // short. That IS a finding — it is not the same as doing nothing.
    let ample = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 10.0, 1_000.0, 1.0, 1)],
        4,
    );
    let deficit = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0, 0.0])]);
    let diag = only_store(&ample, &deficit);
    assert!(diag.never_binding);
    assert!(diag.discharged.as_gigawatt_hours() > 0.0);
    assert_eq!(diag.verdict(), StoreVerdict::AmpleButUntested);
    assert!(
        diag.verdict()
            .as_sentence()
            .contains("NEVER SHORT, NEVER TESTED")
    );

    // Binding: the store empties while more is wanted.
    let small = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 10.0, 1.0, 1.0, 1)],
        4,
    );
    let diag = only_store(&small, &deficit);
    assert!(!diag.never_binding);
    assert_eq!(diag.verdict(), StoreVerdict::Binding);
}

/// REGRESSION (independent review, 2026-07-26). A store that never moved
/// was reported as `Binding`. A store parked at an empty floor while
/// demand goes unserved scores as state-of-charge-limited in every such
/// period, so testing `never_binding` before throughput reported a
/// motionless store as one working to its limit — the exact inversion
/// this type exists to prevent.
#[test]
fn a_store_that_never_moved_is_inert_even_though_it_scores_binding_periods() {
    // A store declared empty and with no surplus to charge from: it can
    // never discharge, yet unserved energy exists in every period, so
    // every period counts as SoC-limited.
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::Battery,
            10.0,
            100.0,
            1.0,
            1,
            0.0,
        )],
        4,
    );
    let inputs = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0, 0.0])]);
    let result = run(&scenario, &inputs).unwrap();
    let diag = diagnose_storage(&scenario.zones[0], &result)
        .unwrap()
        .stores[0]
        .clone();

    assert!(result.total_unserved().as_gigawatt_hours() > 0.0);
    assert!(diag.charged.as_gigawatt_hours().abs() < 1e-12);
    assert!(diag.discharged.as_gigawatt_hours().abs() < 1e-12);
    assert!(
        diag.periods_soc_limited_discharge > 0,
        "the empty store does score binding periods — that is the trap"
    );
    assert_eq!(
        diag.verdict(),
        StoreVerdict::Inert,
        "a store that moved nothing cannot be Binding, whatever the period counts say"
    );
}

/// REGRESSION (independent review, 2026-07-26). `horizon_bounded` keyed
/// on the FIRST occurrence of the minimum, so any store that bottoms out
/// more than once — every binding store does, at zero — had its first
/// minimum early and the flag never fired. Across the entire committed
/// baseline it fired zero times.
#[test]
fn a_store_that_bottoms_out_twice_is_still_flagged_at_the_horizon_end() {
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(StorageKind::Battery, 10.0, 5.0, 1.0, 1, 0.5)],
        6,
    );
    // Drain to empty, recover a little, drain to empty again and end
    // there. The first minimum is period 1; the run ends at the same
    // level, so the store may well have gone on falling.
    let inputs = inputs(
        &[5.0, 5.0, 5.0, 5.0, 5.0, 5.0],
        &[("wind", &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0])],
    );
    let result = run(&scenario, &inputs).unwrap();
    let diag = diagnose_storage(&scenario.zones[0], &result)
        .unwrap()
        .stores[0]
        .clone();

    assert!(
        diag.min_soc_period < result.periods() - 1,
        "the FIRST minimum is early — that is what broke the old test"
    );
    assert!(
        diag.horizon_bounded,
        "the store is at its minimum when the run ends, so it is bounded by the run"
    );
}

// ---------------------------------------------------------------------
// 3. Band attribution of realised discharge
// ---------------------------------------------------------------------

/// Task 3.1/3.3. The construction's own validation: the four bands sum
/// back to the store's realised state-of-charge trajectory, so the depth
/// of their total is the store's realised depth — the range of its state
/// of charge INCLUDING where it started. This identity is why the
/// decomposition needs no separate fixture: it checks itself against
/// quantities the run already reports.
#[test]
fn realised_bands_reconstruct_the_state_of_charge_trajectory() {
    // A full day of alternating surplus and deficit: enough periods for
    // the decomposition to be well defined.
    let periods = 48;
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(StorageKind::Battery, 5.0, 50.0, 1.0, 1, 0.5)],
        periods,
    );
    let demand: Vec<f64> = vec![5.0; periods];
    let cf: Vec<f64> = (0..periods)
        .map(|t| if t % 4 < 2 { 1.0 } else { 0.0 })
        .collect();
    let inputs = inputs(&demand, &[("wind", &cf)]);
    let result = run(&scenario, &inputs).unwrap();
    let diag = diagnose_storage(&scenario.zones[0], &result).unwrap();
    let store = &diag.stores[0];
    let work = store.realised_work.expect("48 periods decompose");

    // The store's realised depth, read straight off the state-of-charge
    // series and the state it started in.
    let series = &result.stores[0].soc;
    let highest = series
        .iter()
        .fold(store.initial_soc, |a, &b| if b > a { b } else { a });
    let lowest = series
        .iter()
        .fold(store.initial_soc, |a, &b| if b < a { b } else { a });
    let realised_depth = (highest - lowest).as_gigawatt_hours();
    assert!(realised_depth > 0.0, "the store must have done some work");

    // THE IDENTITY. The depth reconstructed by summing the four band
    // series equals that figure — so the decomposition loses nothing,
    // and the bands are a faithful cut of the store's actual work.
    assert!(
        (work.depth.as_gigawatt_hours() - realised_depth).abs() < 1e-9,
        "reconstructed depth {} != realised depth {realised_depth}",
        work.depth.as_gigawatt_hours()
    );

    // Band depths are NOT shares of that total: ranges are subadditive,
    // so together they cover at least it, and a single band can exceed
    // it where bands swing against one another.
    let summed: f64 = work.bands.iter().map(|b| b.depth.as_gigawatt_hours()).sum();
    assert!(
        summed >= realised_depth - 1e-9,
        "band depths {summed} should cover the realised depth {realised_depth}"
    );

    // A store cycling every two hours does its work in the diurnal band.
    let diurnal = work.bands[0].depth.as_gigawatt_hours();
    let inter_annual = work.bands[3].depth.as_gigawatt_hours();
    assert!(
        diurnal > inter_annual,
        "two-hourly cycling is diurnal work: diurnal {diurnal}, inter-annual {inter_annual}"
    );
}

/// Task 3.2. A store with seasonal-scale energy capacity that only
/// cycles daily shows the mismatch: its realised depth sits in the
/// diurnal band and is a small fraction of the capacity it was given.
#[test]
fn a_deep_store_doing_shallow_work_shows_the_mismatch() {
    let periods = 96;
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::PumpedHydro,
            5.0,
            2_000.0,
            1.0,
            1,
            0.5,
        )],
        periods,
    );
    let demand: Vec<f64> = vec![5.0; periods];
    let cf: Vec<f64> = (0..periods)
        .map(|t| if t % 4 < 2 { 1.0 } else { 0.0 })
        .collect();
    let inputs = inputs(&demand, &[("wind", &cf)]);
    let diag = only_store(&scenario, &inputs);
    let work = diag.realised_work.expect("96 periods decompose");

    let diurnal = work.bands[0].depth.as_gigawatt_hours();
    let capacity = diag.energy_capacity.as_gigawatt_hours();
    assert!(
        diurnal / capacity < 0.01,
        "a 2,000 GWh store doing {diurnal} GWh of diurnal work is doing shallow work"
    );
    assert!(
        work.depth.as_gigawatt_hours() / capacity < 0.01,
        "the store used {} GWh of its {capacity} GWh — the mismatch this change exists to see",
        work.depth.as_gigawatt_hours()
    );
    assert!(
        diurnal > work.bands[3].depth.as_gigawatt_hours(),
        "the realised work is diurnal, whatever the store's size implies"
    );
}

// ---------------------------------------------------------------------
// 4. The three assumption flags
// ---------------------------------------------------------------------

/// Task 4.1. The initial state of charge is reported, with whether the
/// scenario declared it or the engine defaulted it.
#[test]
fn initial_state_of_charge_records_whether_it_was_declared() {
    let defaulted = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 1.0, 10.0, 1.0, 1)],
        2,
    );
    let inputs = inputs(&[5.0, 5.0], &[("wind", &[1.0, 1.0])]);
    let diag = only_store(&defaulted, &inputs);
    assert!(!diag.initial_soc_declared, "no initial_soc in the scenario");
    assert!((diag.initial_soc.as_gigawatt_hours() - 10.0).abs() < 1e-12);

    let declared = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::Battery,
            1.0,
            10.0,
            1.0,
            1,
            0.25,
        )],
        2,
    );
    let diag = only_store(&declared, &inputs);
    assert!(diag.initial_soc_declared);
    assert!((diag.initial_soc.as_gigawatt_hours() - 2.5).abs() < 1e-12);
}

/// Task 4.2. A store whose energy capacity exceeds anything the horizon
/// could accumulate is flagged: its initial state, not the weather,
/// determines the result.
#[test]
fn a_store_the_horizon_cannot_fill_is_flagged() {
    // 1 GW rating over two half-hours can accumulate at most 1 GWh; a
    // 500 GWh store is therefore decided by where it started.
    let deep = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 1.0, 500.0, 1.0, 1)],
        2,
    );
    let surplus = inputs(&[5.0, 5.0], &[("wind", &[1.0, 1.0])]);
    let diag = only_store(&deep, &surplus);
    assert!(diag.initial_state_dominates);

    // A store the horizon could fill several times over is not flagged.
    let shallow = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 1.0, 0.25, 1.0, 1)],
        2,
    );
    let diag = only_store(&shallow, &surplus);
    assert!(!diag.initial_state_dominates);
}

/// Task 4.4. A per-year batch run records that storage state does not
/// carry across year boundaries. The caller must declare that context —
/// a clamped run is indistinguishable from a genuine single-year run in
/// its result alone, which is precisely why it cannot be inferred.
#[test]
fn a_per_year_batch_run_records_that_storage_does_not_carry_across_years() {
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::PumpedHydro, 5.0, 100.0, 1.0, 1)],
        4,
    );
    let inputs = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 1.0, 1.0])]);
    let result = run(&scenario, &inputs).unwrap();

    let continuous = diagnose_storage(&scenario.zones[0], &result).unwrap();
    assert!(
        !continuous.per_year_batch,
        "an ordinary run carries state across years"
    );

    let batched = diagnose_storage_per_year_batch(&scenario.zones[0], &result).unwrap();
    assert!(batched.per_year_batch);
    // The two differ ONLY in the declaration: batching changes no
    // measurement, it changes what the measurement can be said to mean.
    assert_eq!(batched.stores, continuous.stores);

    assert!(
        PER_YEAR_BATCH_STORAGE_BASIS.contains("does NOT carry across year boundaries"),
        "the basis must state the limitation, not allude to it"
    );
    assert!(PER_YEAR_BATCH_STORAGE_BASIS.contains("seasonal store"));
}

// ---------------------------------------------------------------------
// 5. Benchmark
// ---------------------------------------------------------------------

/// Task 5.2. The benchmark reports with its basis: the year it
/// describes, the weather-year basis, and the component it includes that
/// our scenarios exclude.
#[test]
fn the_storage_benchmark_reports_with_its_basis() {
    let benchmark = CCC_CB7_RESIDUAL_DEMAND_2040;
    assert_eq!(benchmark.year, 2040, "the CCC publishes no 2050 equivalent");
    assert!(benchmark.weather_basis.contains("1-in-20"));
    assert!(
        benchmark.basis_caveat.contains("smart demand flexibility"),
        "the caveat must name what the published figure bundles in"
    );
    // Full published precision, from sheet 7.5.5 — the report rounds.
    assert!((benchmark.bins[0].flexibility_share - 0.1667674909894431).abs() < 1e-15);
    assert!((benchmark.bins[1].flexibility_share - 0.18908763101405826).abs() < 1e-15);
    assert!((benchmark.bins[2].flexibility_share - 0.1438671597669788).abs() < 1e-15);
    // Each published bin's three resource classes exhaust it.
    for bin in &benchmark.bins {
        let total = bin.flexibility_share + bin.interconnection_share + bin.storable_fuels_share;
        assert!((total - 1.0).abs() < 1e-12, "{} sums to {total}", bin.label);
    }

    let report = format!(
        "storage benchmark: {} ({}, {}) — {}",
        benchmark.bins[0].flexibility_share,
        benchmark.year,
        benchmark.weather_basis,
        benchmark.basis_caveat,
    );
    let report = format!("{report}\nsource: {}", benchmark.source);
    assert!(benchmark.report_conforms(&report));
}

/// Task 5.3. A benchmark reported WITHOUT its basis is detectable as
/// non-conforming — an unqualified benchmark reads as a target.
#[test]
fn a_benchmark_without_its_basis_is_non_conforming() {
    let benchmark = CCC_CB7_RESIDUAL_DEMAND_2040;
    let bare = format!(
        "storage meets {} of residual demand up to a day",
        benchmark.bins[0].flexibility_share
    );
    assert!(
        !benchmark.report_conforms(&bare),
        "a bare share must not pass the basis check"
    );
    // Year alone is not enough; the caveat and source must travel too.
    let partial = format!("{bare} ({})", benchmark.year);
    assert!(!benchmark.report_conforms(&partial));
}

/// Task 5.4. The measured counterpart bins residual demand the source's
/// way: events up to a day, up to a week, longer.
#[test]
fn residual_demand_is_binned_by_event_length() {
    // 100 periods: a two-period deficit event, then a long one of 49
    // periods (just over a day), separated by surplus.
    let periods = 100;
    let scenario = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(StorageKind::Battery, 2.0, 20.0, 1.0, 1, 1.0)],
        periods,
    );
    let demand: Vec<f64> = vec![5.0; periods];
    let mut cf = vec![1.0; periods];
    cf[1] = 0.0;
    cf[2] = 0.0;
    for value in cf.iter_mut().take(60).skip(10) {
        *value = 0.0;
    }
    let inputs = inputs(&demand, &[("wind", &cf)]);
    let result = run(&scenario, &inputs).unwrap();
    let bins = residual_demand_bins(&result).unwrap();

    assert_eq!(bins.bins[0].label, "up_to_one_day");
    assert_eq!(bins.bins[0].events, 1, "the two-period event");
    assert_eq!(bins.bins[1].label, "up_to_one_week");
    assert_eq!(bins.bins[1].events, 1, "the fifty-period event");
    assert_eq!(bins.bins[2].events, 0, "nothing lasts over a week here");
    // A 2 GW / 20 GWh store against a 5 GW deficit contributes 40% of
    // the short event, but runs empty part-way through the long one —
    // the shape the CCC's own binning is meant to expose.
    assert!(
        (bins.bins[0].storage_share - 0.4).abs() < 1e-12,
        "short-event share {}",
        bins.bins[0].storage_share
    );
    assert!(
        bins.bins[1].storage_share < bins.bins[0].storage_share,
        "long-event share {} should fall below the short-event share {}",
        bins.bins[1].storage_share,
        bins.bins[0].storage_share
    );
}

/// Task 4.3. A store still falling when the run ends is flagged as
/// bounded by the horizon rather than by the physics.
#[test]
fn a_store_whose_minimum_falls_at_the_horizon_end_is_flagged() {
    let draining = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 10.0, 100.0, 1.0, 1)],
        3,
    );
    // Deficit throughout: the store drains monotonically and its
    // minimum is the final period.
    let all_deficit = inputs(&[5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0])]);
    let diag = only_store(&draining, &all_deficit);
    assert!(diag.horizon_bounded, "minimum SoC is in the final period");

    // A store that recovers before the horizon ends is not flagged.
    let recovering = inputs(&[5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 1.0])]);
    let diag = only_store(&draining, &recovering);
    assert!(!diag.horizon_bounded);
}

/// m-04: a store sized at its solved minimum runs to empty without ever
/// falling short. Calling that "NEVER TESTED" misdescribed exactly the
/// runs the storage solver produces.
#[test]
fn a_store_at_its_solved_minimum_is_not_called_untested() {
    // Four half-hours of 5 GW: 10 GWh, lossless, from a full start.
    let exact = scenario(
        vec![renewable("wind", 10.0)],
        vec![store(StorageKind::Battery, 10.0, 10.1, 1.0, 1)],
        4,
    );
    let deficit = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[0.0, 0.0, 0.0, 0.0])]);
    let diag = only_store(&exact, &deficit);
    assert!(diag.never_binding);
    assert_eq!(diag.verdict(), StoreVerdict::NearlyEmptied);
    let sentence = diag.verdict().as_sentence();
    assert!(!sentence.contains("NEVER TESTED"), "{sentence}");

    // Low only because it STARTED empty, then never called on: untested.
    let filled = scenario(
        vec![renewable("wind", 10.0)],
        vec![store_with_soc(
            StorageKind::Battery,
            10.0,
            100.0,
            1.0,
            1,
            0.0,
        )],
        4,
    );
    let surplus = inputs(&[5.0, 5.0, 5.0, 5.0], &[("wind", &[1.0, 1.0, 1.0, 1.0])]);
    let diag = only_store(&filled, &surplus);
    assert_eq!(diag.verdict(), StoreVerdict::AmpleButUntested);
}
