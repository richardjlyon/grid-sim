//! The hydrogen inventory the deep backup implies, for one or more
//! fleet sizes.
//!
//! WHAT THIS COMPUTES, AND WHAT IT IS NOT. The scenario's deep backup
//! is a CAPACITY AND NOTHING ELSE — no fuel chain, no fuel cost, no
//! supply constraint, available in every period. No hydrogen flows
//! anywhere in the model, and there is no hydrogen store in the
//! Committee's fleet either. So this is not a modelled flow: it is
//! arithmetic done AFTERWARDS on the run's own dispatch, answering a
//! conditional question. IF the unnamed `low_carbon_dispatchable` plant
//! burns hydrogen — the Committee publishes the fuel split as
//! unresolved, gas-with-capture or hydrogen or a mixture — then this is
//! the tank it implies.
//!
//! THE METHOD, in full, because every step is an assumption:
//!
//! 1. Run the scenario and take the backup's half-hourly output.
//! 2. Divide by [`TURBINE_EFFICIENCY`] to get the hydrogen burnt. The
//!    55% is THIS MODEL'S assumption, not the Committee's, and every
//!    quantity below scales inversely with it.
//! 3. Manufacture hydrogen at a STEADY RATE, every hour of every year,
//!    set so that total production over the record equals total burn.
//!    A constant rate is the most favourable assumption available: it
//!    is the smallest tank that can serve a given burn pattern, since
//!    any other production profile is either idle when it could be
//!    filling or producing when the tank is already full.
//! 4. Integrate production minus burn to get the running inventory,
//!    then shift the series so its MAXIMUM is zero. Zero is therefore
//!    the fullest the tank ever is and the curve is how far below that
//!    it must fall; the deepest point is the tank's required size.
//!
//! WHY IT IS ASKED OF MORE THAN ONE FLEET SIZE. The Committee's own
//! 38.28 GW is the fleet that FAILS — it cannot serve the record, so
//! its burn understates what an adequate system would consume. Asking
//! the same question of the fleet that actually works
//! (`examples/solve_backup_capacity`) is the honest version, and it
//! moves the answer the wrong way for the pathway: a bigger fleet
//! serves more half-hours, so it burns more, so the tank grows. Fixing
//! the power problem makes the fuel problem worse. Passing both sizes
//! puts that comparison on one chart.
//!
//! THIS IS A FUEL-SUPPLY CLAIM, NOT AN ADEQUACY CLAIM. The system runs
//! short on TURBINES, not on stored energy — the backup is at full
//! output in every half-hour the record falls short — so no size of
//! tank serves one extra half-hour. The two findings are independent
//! and must not be read as alternatives.
//!
//! ```sh
//! # the published fleet and the fleet that would actually work
//! cargo run --release -p grid-adequacy --example dump_hydrogen_inventory -- 38.28 160.8
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Power};

/// The technology carrying the pathway's deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

/// Assumed turbine electrical efficiency (LHV) for hydrogen. OURS, not
/// the Committee's — it publishes no figure. Every hydrogen quantity
/// here scales inversely with it, so it is stated on every quote.
const TURBINE_EFFICIENCY: f64 = 0.55;

fn main() {
    let capacities: Vec<f64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("capacity is a number in GW"))
        .collect();
    let capacities = if capacities.is_empty() {
        vec![38.28]
    } else {
        capacities
    };

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let base = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");

    println!("capacity_gw,year,day_of_year,inventory_twh");
    for capacity_gw in capacities {
        emit(&base, &root, capacity_gw);
    }
}

fn emit(base: &Scenario, root: &Path, capacity_gw: f64) {
    let mut scenario = base.clone();
    for zone in &mut scenario.zones {
        for unit in &mut zone.fleet {
            if unit.technology.as_str() == BACKUP {
                unit.capacity_gw = Power::gigawatts(capacity_gw);
            }
        }
    }
    let inputs = load_run_inputs(&scenario, root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");
    let series = &result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power;

    // Step 2: hydrogen burnt per period, in TWh.
    let dt = Duration::half_hour();
    let burn: Vec<f64> = series
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours() / TURBINE_EFFICIENCY / 1000.0)
        .collect();

    // Step 3: steady manufacture, set so the record balances exactly.
    let total: f64 = burn.iter().sum();
    let production = total / burn.len() as f64;

    // Step 4: integrate, then shift so the fullest point reads zero.
    let mut inventory = Vec::with_capacity(burn.len());
    let mut level = 0.0_f64;
    for b in &burn {
        level += production - b;
        inventory.push(level);
    }
    let fullest = inventory.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for v in &mut inventory {
        *v -= fullest;
    }

    // One row per day, at the day's LAST half-hour: the daily closing
    // level, which is what a tank gauge would read at midnight.
    let mut day: Option<(i64, i64)> = None;
    let mut last = 0.0_f64;
    for (index, &value) in inventory.iter().enumerate() {
        let (year, _, _) = result.timestamp_at(index).civil_date();
        let doy = day_of_year(result.timestamp_at(index));
        match day {
            Some(current) if current != (year, doy) => {
                println!("{capacity_gw:.2},{},{},{last:.4}", current.0, current.1);
                day = Some((year, doy));
            }
            None => day = Some((year, doy)),
            _ => {}
        }
        last = value;
    }
    if let Some((year, doy)) = day {
        println!("{capacity_gw:.2},{year},{doy},{last:.4}");
    }

    let deepest = inventory.iter().copied().fold(f64::INFINITY, f64::min);
    let electricity: f64 = series
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours())
        .sum::<f64>()
        / 1000.0
        / 40.0;
    eprintln!(
        "{capacity_gw:.2} GW: {electricity:.1} TWh/yr electricity, \
         {:.1} TWh/yr hydrogen at {:.0}% turbine efficiency, \
         deepest drawdown {:.1} TWh",
        total / 40.0,
        100.0 * TURBINE_EFFICIENCY,
        -deepest
    );
}

/// Day of year (1-366) for an instant, from its civil date.
fn day_of_year(instant: grid_core::time::UtcInstant) -> i64 {
    let (year, month, day) = instant.civil_date();
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let lengths = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut doy = i64::from(day);
    for length in lengths.iter().take((month - 1) as usize) {
        doy += length;
    }
    doy
}
