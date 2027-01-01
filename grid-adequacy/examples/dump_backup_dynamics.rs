//! Dump the deep-backup and storage internals of the CCC 2050 run.
//!
//! WHAT THIS IS FOR. The pathway's answer to a windless fortnight is two
//! things: 572 GWh of storage, and 38.28 GW of a technology the
//! Committee names only as `low-carbon dispatchable` — no fuel, no
//! price, no split between gas-with-capture and hydrogen. Everything
//! about whether the pathway works turns on what those two are actually
//! asked to do, and neither is visible in a headline capacity table.
//!
//! **There is no hydrogen store in this scenario, and that is a
//! finding, not an omission.** The Committee's 2050 storage is pumped
//! hydro (6.92 GW / 433 GWh) and batteries (35.11 GW / 139 GWh). Its
//! deep backup is the unnamed dispatchable block. If that block burns
//! hydrogen — the only zero-carbon dispatchable fuel at scale — then the
//! store it implies is not in the pathway either. This dump measures
//! what such a store would have to hold.
//!
//! Two outputs, selected by argument:
//!
//! - `duration` — the backup's output sorted descending, one row per
//!   1/1000th of the record, plus its load factor and the longest
//!   continuous run. The screening view: how much plant, for how few
//!   hours.
//! - `trace` — half-hourly state of charge for every store, the
//!   backup's output, and the implied cumulative fuel draw, across a
//!   named year. The dynamics view.
//! - `carpet` — one row per (weather year, day of year): unserved
//!   energy, backup energy and the day's lowest store level. The whole
//!   record at day resolution, for the carpet plot that shows WHEN in
//!   each winter the system fails rather than only how much.
//!
//! ILLUSTRATIVE SHAPE ONLY. No value here is quoted; the study's
//! numbers are pinned in `tests/acceptance_montford_2010.rs`.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_backup_dynamics -- duration
//! cargo run --release -p grid-adequacy --example dump_backup_dynamics -- trace 2010
//! cargo run --release -p grid-adequacy --example dump_backup_dynamics -- carpet
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::needless_range_loop
)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Power};

/// The technology the Committee uses for its deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let scenario = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");
    let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");

    let backup = result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("the CCC 2050 fleet carries low_carbon_dispatchable");

    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "duration".to_owned());
    match mode.as_str() {
        "duration" => duration(&result, &backup.power),
        "trace" => {
            let year: i64 = std::env::args()
                .nth(2)
                .unwrap_or_else(|| "2010".to_owned())
                .parse()
                .expect("year");
            trace(&result, &backup.power, year);
        }
        "carpet" => carpet(&result, &backup.power),
        "binding" => binding(&result, &backup.power),
        other => panic!("unknown mode {other}; expected `duration`, `trace` or `carpet`"),
    }
}

/// The screening view: output sorted descending, thinned to 1000 rows.
fn duration(result: &grid_adequacy::RunResult, output: &[Power]) {
    let mut sorted: Vec<f64> = output.iter().map(|p| p.as_gigawatts()).collect();
    sorted.sort_by(|a, b| b.partial_cmp(a).expect("finite"));

    let periods = sorted.len();
    let capacity = sorted[0];
    let energy: f64 = sorted.iter().sum::<f64>() * 0.5 / 1000.0 / 40.0; // TWh a year
    let running = sorted.iter().filter(|v| **v > 1e-9).count();

    // Longest unbroken spell above half capacity: the spell a fuel store
    // would have to cover without a refill.
    let (mut longest, mut current) = (0usize, 0usize);
    for value in output {
        if value.as_gigawatts() > capacity * 0.5 {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }

    eprintln!(
        "backup: {capacity:.2} GW peak, {energy:.1} TWh/yr, running {:.1}% of half-hours, \
         load factor {:.1}%, longest spell above half capacity {:.1} days",
        100.0 * running as f64 / periods as f64,
        100.0 * energy * 1000.0 / (capacity * 8766.0),
        longest as f64 / 48.0
    );

    println!("percentile,output_gw");
    let rows = 1000;
    for row in 0..=rows {
        let index = (row * (periods - 1)) / rows;
        println!(
            "{:.4},{:.4}",
            100.0 * index as f64 / periods as f64,
            sorted[index]
        );
    }
    let _ = result;
}

/// Is the shortfall POWER-bound or ENERGY-bound?
///
/// The distinction decides whether a bigger fuel store could help at
/// all. If the backup is already at full output in every half-hour the
/// system falls short, then no quantity of stored fuel changes the
/// outcome: the system has run out of turbines, not out of fuel. If it
/// is short while the backup is part-loaded, fuel is the binding
/// constraint and a store is the remedy.
fn binding(result: &grid_adequacy::RunResult, output: &[Power]) {
    let capacity = output
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(f64::NEG_INFINITY, f64::max);
    let tolerance = capacity * 1e-6;

    let (mut short, mut short_at_full, mut headroom_gw) = (0usize, 0usize, 0.0f64);
    for index in 0..result.periods() {
        if result.unserved[index].as_gigawatts() > 0.0 {
            short += 1;
            let spare = capacity - output[index].as_gigawatts();
            if spare <= tolerance {
                short_at_full += 1;
            } else {
                headroom_gw += spare;
            }
        }
    }
    println!("capacity_gw,{capacity:.4}");
    println!("short_half_hours,{short}");
    println!("short_half_hours_with_backup_at_full,{short_at_full}");
    println!(
        "share_power_bound,{:.6}",
        short_at_full as f64 / short as f64
    );
    println!(
        "mean_unused_backup_in_remaining_short_periods_gw,{:.4}",
        if short > short_at_full {
            headroom_gw / (short - short_at_full) as f64
        } else {
            0.0
        }
    );
}

/// The whole record at day resolution, keyed by (year, day of year).
///
/// Day of year is 1-based and runs to 366 in a leap year; a consumer
/// drawing a rectangular carpet gets an empty cell at 366 for the
/// thirty non-leap years, which is correct rather than something to
/// paper over.
fn carpet(result: &grid_adequacy::RunResult, output: &[Power]) {
    use std::collections::BTreeMap;
    let dt = Duration::half_hour();
    // (year, day-of-year) -> (unserved GWh, backup GWh, lowest store GWh)
    let mut days: BTreeMap<(i64, u32), (f64, f64, f64)> = BTreeMap::new();

    for index in 0..result.periods() {
        let stamp = result.timestamp_at(index);
        let (year, month, day) = stamp.civil_date();
        let doy = day_of_year(year, month, day);
        let store: f64 = result
            .stores
            .iter()
            .map(|s| s.soc[index].as_gigawatt_hours())
            .sum();
        let entry = days.entry((year, doy)).or_insert((0.0, 0.0, f64::INFINITY));
        entry.0 += (result.unserved[index] * dt).as_gigawatt_hours();
        entry.1 += (output[index] * dt).as_gigawatt_hours();
        entry.2 = entry.2.min(store);
    }

    println!("year,day_of_year,unserved_gwh,backup_gwh,store_min_gwh");
    for ((year, doy), (unserved, backup, store)) in days {
        println!("{year},{doy},{unserved:.3},{backup:.3},{store:.2}");
    }
}

/// 1-based day of the year for a civil date, leap years included.
fn day_of_year(year: i64, month: u8, day: u8) -> u32 {
    const CUMULATIVE: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let extra = u32::from(leap && month > 2);
    CUMULATIVE[usize::from(month - 1)] + u32::from(day) + extra
}

/// The dynamics view: one year, half-hourly.
fn trace(result: &grid_adequacy::RunResult, output: &[Power], year: i64) {
    let dt = Duration::half_hour();
    print!("timestamp,backup_gw,unserved_gw,backup_cumulative_twh");
    for store in &result.stores {
        print!(",{}_soc_gwh", store.label);
    }
    println!();

    let mut cumulative = 0.0f64;
    for index in 0..result.periods() {
        if result.timestamp_at(index).civil_date().0 != year {
            continue;
        }
        cumulative += (output[index] * dt).as_gigawatt_hours() / 1000.0;
        print!(
            "{},{:.4},{:.4},{cumulative:.5}",
            result.timestamp_at(index),
            output[index].as_gigawatts(),
            result.unserved[index].as_gigawatts()
        );
        for store in &result.stores {
            print!(",{:.3}", store.soc[index].as_gigawatt_hours());
        }
        println!();
    }
}
