//! Three heating routes on two grids: air source, a shallow ground loop
//! and a warm geothermal heat network, each with its COP curve fitted to
//! an industry correspondent's Carnot-fraction parameterisation [PC27]
//! (identity on file), run over the 1985-2024 weather record on
//! (a) today's GB fleet (`scenarios/gb-2024-fleet-40y.toml`) and
//! (b) the RS-37y wind + solar + hydrogen fleet (the D16 continuum's
//! grid, `scenarios/royal-society-37y.toml`).
//!
//! The question [PC27] asks: does the engine carry a seasonal COP into
//! the peak hours? It does not: COP is recomputed every half-hour from
//! that half-hour's temperature (D9 rule 4). These tests put the
//! correspondent's own temperature dependence into that machinery.
//!
//! # The fitted routes (method: investigations/three-heating-routes/)
//!
//! [PC27] COP = eta x T_flow[K] / lift, lift floored 8 K; flow 45 - T
//! (50 C at -5 C design, 30 C at +15 C), DHW 52 C. Sources: air T - 3 K
//! (eta 0.33658), shallow ground 8.0 C (eta 0.33700), geothermal network
//! 19.6 C (eta 0.33522). The engine's quadratic in its own dT (sink
//! 40 - T, DHW 50 C, 15 K floor, 5 K brine offset) is least-squares
//! fitted to that curve on a uniform temperature grid, -12 C to the
//! 15.5 C base, cold half (<= 5 C) weighted 5:1, floored dT excluded;
//! correction factor and RHPP derating set to 1 (the fitted curve IS
//! the correspondent's as-delivered figure). Ground sources placed by
//! depth on the committed gradient: shallow at 15 m (the seasonal wave
//! extinguished; brine 5.56 C), network at 376.64 m (ground mean
//! 19.6 C, brine 14.6 C, so the engine's space dT equals [PC27]'s lift
//! exactly). Fit quality at the coldest half-hour of the record
//! (-8.66 C): within 1 % for all three routes.
//!
//! Every stated approximation leans AGAINST the ground routes: defrost
//! (shape not supplied) is left out of the air fit; the engine's 15 K
//! dT floor caps the network's COP on mild days; the engine's DHW sink
//! maps to a lift 3 K above [PC27]'s on every route.
//!
//! These tests need the fetched data packs. They FAIL LOUDLY if any is
//! missing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::PathBuf;

use grid_adequacy::{
    RunInputs, RunResult, SolveOptions, load_run_inputs, min_storage_for_zero_unserved, run,
};
use grid_core::analysis::residual_load;
use grid_core::scenario::{HeatingEntry, HeatingKind, HeatingSpec, Scenario, TraceRefSpec};
use grid_core::units::{Energy, Length, PerUnit, Power};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn require(rel: &str) {
    let path = repo_root().join(rel);
    assert!(
        path.exists(),
        "required data is missing ({}) — build the pack first",
        path.display()
    );
}

fn require_packs() {
    require("data/weather/gb_t2m_pop.parquet");
    for year in 1985..=2024 {
        require(&format!("data/packs/demand-weather/demand_{year}.parquet"));
        require(&format!("data/packs/cf/gb_offshore_cf_{year}.parquet"));
        require(&format!(
            "data/packs/cf-physical/gb_offshore_cf_{year}.parquet"
        ));
        require(&format!(
            "data/packs/cf-physical/gb_onshore_cf_{year}.parquet"
        ));
        require(&format!(
            "data/packs/cf-physical/gb_solar_cf_{year}.parquet"
        ));
    }
}

/// One of the three fitted routes.
#[derive(Debug, Clone, Copy)]
enum Route {
    Air,
    ShallowGround,
    GeothermalNetwork,
}

const ROUTES: [Route; 3] = [Route::Air, Route::ShallowGround, Route::GeothermalNetwork];

/// The fitted heating entry for a route (coefficients from the fit
/// recorded in investigations/three-heating-routes/fit.txt).
fn entry(route: Route) -> HeatingEntry {
    let (kind, cop_curve, depth) = match route {
        Route::Air => (
            HeatingKind::Ashp,
            [
                5.935_695_252_166_516,
                -0.134_749_255_344_375_64,
                0.001_053_577_957_030_209,
            ],
            None,
        ),
        Route::ShallowGround => (
            HeatingKind::Gshp,
            [
                8.191_050_950_235_008,
                -0.231_964_426_487_805_3,
                0.002_269_211_194_072_295_7,
            ],
            Some(15.0),
        ),
        Route::GeothermalNetwork => (
            HeatingKind::Gshp,
            [
                12.186_398_515_576_315,
                -0.460_937_752_596_035_64,
                0.005_787_463_881_320_221,
            ],
            Some(376.64),
        ),
    };
    HeatingEntry {
        kind,
        share: PerUnit::new(1.0),
        cop_curve: Some(cop_curve),
        correction_factor: Some(PerUnit::new(1.0)),
        rhpp_derating: Some(PerUnit::new(1.0)),
        cop_const: None,
        resource_depth_m: depth.map(Length::metres),
    }
}

/// The D9 reference heating block (quantum 410.5 TWh record-mean,
/// electrified share 0.5, DHW 0.170) with one fitted route — the same
/// block as the September 2026 run and the D16 continuum.
fn block(route: Route) -> HeatingSpec {
    HeatingSpec {
        delivered_heat_twh: Energy::gigawatt_hours(410_500.0),
        electrified_share: PerUnit::new(0.5),
        dhw_fraction: PerUnit::new(0.170),
        temperature_trace: TraceRefSpec {
            path: "data/weather/gb_t2m_pop.parquet".to_owned(),
            column: "t2m_pop".to_owned(),
        },
        daily_profile: grid_core::scenario::DailyHeatProfile::Measured,
        // The heated files' setting (`heat-temperature-memory`, 20 December 2026).
        temperature_memory: Some(PerUnit::new(0.5)),
        entries: vec![entry(route)],
    }
}

fn inputs(scenario_rel: &str, route: Option<Route>) -> (Scenario, RunInputs) {
    let root = repo_root();
    let mut scenario = Scenario::load(&root.join(scenario_rel)).unwrap();
    let demand = &mut scenario.zones[0].demand;
    demand.heating = route.map(block);
    // An added heat block replaces 2024's own electric heating, so it is
    // not counted twice (`weather-responsive-demand`). Today's baseline
    // keeps it: that is today's grid.
    if demand.heating.is_some() {
        demand.column = "without_heating".to_owned();
    }
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    (scenario, inputs)
}

fn peak_demand_gw(result: &RunResult) -> f64 {
    result
        .demand
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(f64::NEG_INFINITY, f64::max)
}

const TODAY: &str = "scenarios/gb-2024-fleet-40y.toml";
const FUTURE: &str = "scenarios/royal-society-37y-heated.toml";

// ---------------------------------------------------------------------
// The ordering (property): a warmer winter source adds less peak.
// ---------------------------------------------------------------------

/// On today's fleet, over 40 winters, the geothermal network adds less
/// peak demand than the shallow loop, and the shallow loop less than
/// air source — the correspondent's central claim, as a property of the
/// fitted curves on real weather, independent of the pinned values.
#[test]
fn warmer_source_adds_less_peak_on_todays_grid() {
    require_packs();
    let peaks: Vec<f64> = ROUTES
        .iter()
        .map(|&r| {
            let (scenario, inputs) = inputs(TODAY, Some(r));
            peak_demand_gw(&run(&scenario, &inputs).unwrap())
        })
        .collect();
    assert!(
        peaks[2] < peaks[1] && peaks[1] < peaks[0],
        "peak demand must fall air {} > shallow {} > network {} GW",
        peaks[0],
        peaks[1],
        peaks[2]
    );
}

// ---------------------------------------------------------------------
// Today's grid, pinned: peak demand, the largest shortfall, energy short.
// ---------------------------------------------------------------------

/// What one run on today's fleet measures: peak demand (GW), the
/// largest half-hourly shortfall (GW, the firm capacity the GB fleet
/// lacks with imports left out), and the energy short over 40 years
/// (GWh).
fn today_measures(result: &RunResult) -> (f64, f64, f64) {
    let largest_short = result
        .unserved
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(0.0, f64::max);
    let energy_short_gwh: f64 = result.unserved.iter().map(|p| p.as_gigawatts() * 0.5).sum();
    (peak_demand_gw(result), largest_short, energy_short_gwh)
}

/// Today's fleet over 40 winters: the baseline (no added heat) and each
/// fitted route at the D9 reference block (half of GB buildings heat
/// electrified). Every number quoted from this table is pinned here
/// first (the publication rule; measured 2026-11-23, this engine and
/// pack).
#[test]
fn todays_grid_peak_and_shortfall_pinned() {
    require_packs();
    let (scenario, base_inputs) = inputs(TODAY, None);
    let baseline = today_measures(&run(&scenario, &base_inputs).unwrap());
    let routes: Vec<(f64, f64, f64)> = ROUTES
        .iter()
        .map(|&r| {
            let (scenario, inputs) = inputs(TODAY, Some(r));
            today_measures(&run(&scenario, &inputs).unwrap())
        })
        .collect();

    eprintln!("today's fleet, 1985-2024 (peak GW, largest shortfall GW, energy short GWh):");
    eprintln!("  baseline  {baseline:?}");
    for (r, m) in ROUTES.iter().zip(&routes) {
        eprintln!("  {r:?}  {m:?}  (delta peak {:+.3} GW)", m.0 - baseline.0);
    }

    for (name, m) in [
        ("baseline", &baseline),
        ("ashp_fitted", &routes[0]),
        ("gshp_fitted", &routes[1]),
        ("geothermal_network", &routes[2]),
    ] {
        pins::num(&format!("today_40y.{name}.peak_gw"), m.0, 1e-9);
        pins::num(&format!("today_40y.{name}.largest_shortfall_gw"), m.1, 1e-9);
        pins::num(&format!("today_40y.{name}.energy_short_gwh"), m.2, 1e-9);
    }
}

// ---------------------------------------------------------------------
// The future grid, pinned: peak residual and the 40-year store.
// ---------------------------------------------------------------------

/// Peak residual demand, GW (demand less all must-take supply), as the
/// D16 continuum measures it.
fn peak_residual(result: &RunResult) -> f64 {
    let must_take: Vec<&[Power]> = result
        .renewables
        .iter()
        .map(|s| s.power.as_slice())
        .chain(result.exogenous.iter().map(|s| s.power.as_slice()))
        .collect();
    residual_load(&result.demand, &must_take)
        .unwrap()
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The 40-year zero-unserved store requirement at the D16 continuum's
/// stated 200 GW store-power convention.
fn requirement_at_200gw(scenario: &Scenario, inputs: &RunInputs) -> f64 {
    let mut wide = scenario.clone();
    wide.zones[0].storage[0].power_gw = Power::gigawatts(200.0);
    min_storage_for_zero_unserved(&wide, inputs, 0, &SolveOptions::default())
        .unwrap()
        .naive
        .requirement
        .as_gigawatt_hours()
}

/// The RS-37y wind + solar + hydrogen fleet over 40 winters (the grid
/// of the September 2026 run and the D16 continuum): baseline and each
/// fitted route — peak residual (GW), 40-year store (GWh) and the
/// route's delivered seasonal COP over the record. Pinned before quoting
/// (measured 2026-11-23, this engine and pack).
#[test]
fn future_grid_peak_store_and_scop_pinned() {
    require_packs();
    let (scenario, base_inputs) = inputs(FUTURE, None);
    let base_peak = peak_residual(&run(&scenario, &base_inputs).unwrap());
    let base_store = requirement_at_200gw(&scenario, &base_inputs);
    let routes: Vec<(f64, f64, f64)> = ROUTES
        .iter()
        .map(|&r| {
            let (scenario, inputs) = inputs(FUTURE, Some(r));
            let scop = inputs.heating.as_ref().unwrap().seasonal_cop().unwrap();
            let peak = peak_residual(&run(&scenario, &inputs).unwrap());
            (peak, requirement_at_200gw(&scenario, &inputs), scop)
        })
        .collect();

    eprintln!("RS-37y, 1985-2024 (peak residual GW, store GWh, SCOP):");
    eprintln!("  baseline  ({base_peak:?}, {base_store:?})");
    for (r, m) in ROUTES.iter().zip(&routes) {
        eprintln!(
            "  {r:?}  {m:?}  (delta peak {:+.3} GW, delta store {:+.0} GWh)",
            m.0 - base_peak,
            m.1 - base_store
        );
    }

    pins::num("rs37y_no_heat.peak_residual_gw", base_peak, 1e-9);
    pins::num("rs37y_no_heat.store_at_200gw_gwh", base_store, 1e-9);
    for (name, m) in ["ashp_fitted", "gshp_fitted", "geothermal_network"]
        .iter()
        .zip(&routes)
    {
        pins::num(&format!("rs37y.{name}.peak_residual_gw"), m.0, 1e-9);
        pins::num(&format!("rs37y.{name}.store_gwh"), m.1, 1e-9);
        pins::num(&format!("rs37y.{name}.scop"), m.2, 1e-9);
    }
}
