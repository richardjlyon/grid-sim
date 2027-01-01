//! Acceptance tests for the CYCLIC storage boundary of the
//! perfect-foresight LP (openspec change `solver-parity`, D1).
//!
//! The boundary convention pinned here: for each store, state of charge
//! at the END of the horizon equals state of charge at the START, with
//! the start value FREE to the optimiser within capacity bounds — NOT
//! defaulted full. Whatever the optimiser borrows from the boundary it
//! must return, so pre-conditioning is priced, not free, and the
//! oracle's feasibility question (does a zero-unserved dispatch over the
//! WHOLE horizon exist?) coincides with the objective it minimises.
//! This replaces the retired LP-leg burn-in exclusion, which could
//! falsely reject a workable capacity (the total-minimising optimum may
//! park unserved after the burn-in boundary even when a
//! zero-post-burn-in dispatch exists) while the full initial store
//! quietly subsidised the first winter — two opposite-signed errors
//! removed at once.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{
    MultiZoneInputs, RunInputs, SolveOptions, ZoneInputs, min_storage_for_zero_unserved_lp,
    run_multi_lp_split_undetermined,
};
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, FleetEntry, Horizon, Scenario, StorageKind,
    StorageSpec, TechId, WeatherYears, ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

fn horizon(start: &str, periods: usize) -> Horizon {
    let s = UtcInstant::parse(start).unwrap();
    Horizon {
        start: start.to_owned(),
        end: s.plus_periods(periods as i64 - 1).to_string(),
        weather_years: WeatherYears::All,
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

fn scenario(
    start: &str,
    fleet: Vec<FleetEntry>,
    storage: Vec<StorageSpec>,
    periods: usize,
) -> Scenario {
    Scenario {
        schema_version: 6,
        name: "synthetic-lp-cyclic".to_owned(),
        description: None,
        horizon: horizon(start, periods),
        zones: vec![ZoneSpec {
            pricing: None,
            id: ZoneId::new("Z"),
            demand: demand_spec(),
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

fn inputs(start: &str, demand_gw: &[f64], cf: &[(&str, &[f64])]) -> MultiZoneInputs {
    let s = UtcInstant::parse(start).unwrap();
    MultiZoneInputs {
        zones: vec![ZoneInputs {
            pricing: None,
            id: ZoneId::new("Z"),
            inputs: RunInputs {
                demand: Trace::from_parts(
                    s,
                    demand_gw.iter().map(|&v| Power::gigawatts(v)).collect(),
                )
                .unwrap(),
                capacity_factors: cf
                    .iter()
                    .map(|(tech, values)| {
                        (
                            TechId::new(*tech),
                            Trace::from_parts(
                                s,
                                values.iter().map(|&v| PerUnit::new(v)).collect::<Vec<_>>(),
                            )
                            .unwrap(),
                        )
                    })
                    .collect::<BTreeMap<_, _>>(),
                exogenous: vec![],
                availability: BTreeMap::new(),
                heating: None,
                ev: None,
            },
            budgets: BTreeMap::new(),
        }],
        link_capabilities: vec![],
    }
}

const START: &str = "2024-01-01T00:00:00Z";

/// The start-of-horizon SoC the solution implies, backed out of the
/// first period's dynamics: `soc[0] = start + charge[0]·dt·√η −
/// discharge[0]·dt/√η`.
fn implied_start_soc(store: &grid_adequacy::StoreSeries, rte: f64) -> f64 {
    let sqrt_eta = rte.sqrt();
    store.soc[0].as_gigawatt_hours() - store.charge[0].as_gigawatts() * 0.5 * sqrt_eta
        + store.discharge[0].as_gigawatts() * 0.5 / sqrt_eta
}

// ---------------------------------------------------------------------
// Task 1.1 — per-store SoC is equal at horizon start and end, with the
// start value chosen by the optimiser, NOT defaulted full.
//
// Wind [4, 0] GW against demand [2, 2]; battery power 10 GW, energy
// 1.0 GWh, rte 1, and initial_soc DECLARED FULL. Under the retired
// fixed-start convention the LP starts full and serves P1 from charge
// the boundary conjured (charge[0] = 0). Under the cyclic boundary the
// declared initial_soc is ignored on the whole-horizon LP: the start is
// free, and the only zero-unserved dispatch banks P0's surplus
// (charge[0] = 2 GW → 1.0 GWh) and returns to the start value (0.0 —
// forced by the capacity bound, since SoC rises 1.0 GWh above start).
// ---------------------------------------------------------------------

#[test]
fn soc_is_cyclic_and_the_start_is_chosen_not_defaulted_full() {
    let s = scenario(
        START,
        vec![renewable("onshore_wind", 4.0)],
        vec![battery(10.0, 1.0, 1.0, 1.0)],
        2,
    );
    let inputs = inputs(START, &[2.0, 2.0], &[("onshore_wind", &[1.0, 0.0])]);
    let lp = run_multi_lp_split_undetermined(&s, &inputs).unwrap();
    let r = &lp.zones[0].result;
    assert!(
        r.total_unserved().as_gigawatt_hours() <= 1e-9,
        "the cyclic dispatch banks P0 surplus for P1 — zero unserved"
    );

    let store = &r.stores[0];
    let start_soc = implied_start_soc(store, 1.0);
    let end_soc = store.soc[1].as_gigawatt_hours();
    // The boundary: SoC(end) == SoC(start).
    assert!(
        (end_soc - start_soc).abs() < 1e-9,
        "cyclic boundary violated: start {start_soc} GWh != end {end_soc} GWh"
    );
    // The start was CHOSEN by the optimiser (0.0 — the capacity bound
    // forces it), not defaulted to the declared full initial_soc.
    assert!(
        start_soc < 1e-6,
        "start SoC {start_soc} GWh should be optimiser-chosen ~0, not the declared full 1.0"
    );
    // And the bank really happens (the fixed-start convention charged
    // nothing in P0 — the store began full).
    assert!(
        (store.charge[0].as_gigawatts() - 2.0).abs() < 1e-9,
        "P0 must bank the 2 GW surplus, got {} GW",
        store.charge[0].as_gigawatts()
    );
}

// ---------------------------------------------------------------------
// Task 1.2 — no boundary-conjured charge: a horizon whose first year is
// hardest cannot be served by a free full start.
//
// One period of pure deficit (demand 2 GW, no supply), battery declared
// full (10 GWh at 10 GW — ample under the retired convention, which
// discharged the conjured initial store and reported zero unserved).
// Under the cyclic boundary any discharge must be repaid within the
// horizon; there is no energy to repay with, so the deficit is
// reported: unserved = 2 GW × 0.5 h = 1.0 GWh.
// ---------------------------------------------------------------------

#[test]
fn a_deficit_only_horizon_cannot_be_served_by_boundary_conjured_charge() {
    let s = scenario(
        START,
        vec![renewable("onshore_wind", 4.0)],
        vec![battery(10.0, 10.0, 1.0, 1.0)],
        1,
    );
    let inputs = inputs(START, &[2.0], &[("onshore_wind", &[0.0])]);
    let lp = run_multi_lp_split_undetermined(&s, &inputs).unwrap();
    let unserved = lp.zones[0].result.total_unserved().as_gigawatt_hours();
    assert!(
        (unserved - 1.0).abs() < 1e-9,
        "the whole 1.0 GWh deficit must be reported unserved (no free start), got {unserved}"
    );
}

// ---------------------------------------------------------------------
// Adversarial pin (verifier, D1's own scenario) — a multi-period
// horizon whose FIRST year is the hardest, sized so ONLY a free full
// start would avoid year-1 unserved: P0–P1 are a 2 GWh deficit (demand
// 2 GW, no wind), P2–P3 are exactly balanced (wind 2 GW == demand
// 2 GW) — no surplus anywhere to bank or to repay a boundary loan
// with. The battery is declared FULL at 10 GWh: under the retired
// fixed-start convention it serves year 1 entirely from conjured
// charge (zero unserved). Under the cyclic boundary any start SoC the
// optimiser picks must be restored by horizon end, and with no surplus
// the loan cannot be repaid — the full 2 GWh deficit must be reported.
// ---------------------------------------------------------------------

#[test]
fn a_hardest_first_year_reports_its_deficit_when_later_years_have_no_surplus() {
    let s = scenario(
        START,
        vec![renewable("onshore_wind", 4.0)],
        vec![battery(10.0, 10.0, 1.0, 1.0)],
        4,
    );
    let inputs = inputs(START, &[2.0; 4], &[("onshore_wind", &[0.0, 0.0, 0.5, 0.5])]);
    let lp = run_multi_lp_split_undetermined(&s, &inputs).unwrap();
    let unserved = lp.zones[0].result.total_unserved().as_gigawatt_hours();
    assert!(
        (unserved - 2.0).abs() < 1e-9,
        "year-1's 2.0 GWh deficit must be reported unserved (a boundary loan cannot be \
         repaid from a surplus-free horizon), got {unserved}"
    );
}

// ---------------------------------------------------------------------
// Task 1.3 — the bisection's feasibility question is the whole horizon
// under the cyclic boundary; the LP-leg burn-in machinery is retired.
//
// A horizon crossing a calendar-year boundary (starts 2024-12-31T23:00,
// six periods, so the old year-1 window covered the first two). Wind
// alternates surplus/deficit; the cyclic requirement is exactly
// 1.0 GWh (each 2 GW deficit period is covered by the preceding surplus
// period). Under the retired machinery this fixture flagged
// initial-condition-sensitive (min SoC in the first weather year) and
// re-ran with a burn-in-excluded oracle whose accept/reject could
// diverge from "does a zero-unserved dispatch exist?" — the
// total-minimising optimum may park unserved after the burn-in boundary
// (a degenerate-vertex outcome), falsely rejecting a workable capacity.
// The structural retirement is what is pinned: one leg, whole horizon,
// no burn-in re-run, no sensitivity flag.
// ---------------------------------------------------------------------

#[test]
fn the_lp_bisection_asks_one_whole_horizon_question_with_no_burn_in_leg() {
    const YEAR_END: &str = "2024-12-31T23:00:00Z";
    let s = scenario(
        YEAR_END,
        vec![renewable("onshore_wind", 4.0)],
        vec![battery(10.0, 1.0, 1.0, 1.0)],
        6,
    );
    let inputs = inputs(
        YEAR_END,
        &[2.0; 6],
        &[("onshore_wind", &[1.0, 0.0, 1.0, 0.0, 1.0, 0.0])],
    );
    let out =
        min_storage_for_zero_unserved_lp(&s, &inputs, 0, 0, &SolveOptions::default()).unwrap();
    let req = out.naive.requirement.as_gigawatt_hours();
    assert!(
        (req - 1.0).abs() <= 0.1,
        "cyclic LP requirement {req} GWh should be ~1.0 (each deficit period covered by \
         the preceding surplus period)"
    );
    // The retired machinery: no first-year sensitivity flag, no burn-in
    // re-run, no skip note — the oracle asks one question over the
    // whole horizon.
    assert!(
        !out.initial_condition_sensitive,
        "the cyclic LP leg has no initial condition to be sensitive to"
    );
    assert!(
        out.burn_in.is_none(),
        "the LP-leg burn-in re-run is retired"
    );
    assert!(out.burn_in_skipped.is_none());
}
