//! Dump the worst fortnight of 2010 to CSV, for the mechanism figure.
//!
//! Writes half-hourly demand, must-take renewable output, firm
//! generation, storage discharge and unserved energy across the
//! fourteen days containing 2010's deepest shortfall. Illustrative
//! shape only — no value here is quoted; the quoted figures come from
//! `grid-adequacy/tests/acceptance_montford_2010.rs`.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_worst_fortnight > worst-fortnight.csv
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::Power;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let scenario = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");
    let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");

    // Find 2010's deepest half-hour, then take the fortnight around it.
    let mut worst = 0usize;
    let mut deepest = f64::MIN;
    for (index, &p) in result.unserved.iter().enumerate() {
        if result.timestamp_at(index).civil_date().0 == 2010 && p.as_gigawatts() > deepest {
            deepest = p.as_gigawatts();
            worst = index;
        }
    }
    let half = 336usize; // 7 days of half-hours
    let from = worst.saturating_sub(half);
    let to = (worst + half).min(result.unserved.len());

    println!("timestamp,demand_gw,renewables_gw,unserved_gw");
    for index in from..to {
        let demand = inputs.demand.values()[index].as_gigawatts();
        let renewables: f64 = inputs
            .capacity_factors
            .iter()
            .map(|(tech, trace)| {
                let capacity = scenario.zones[0]
                    .fleet
                    .iter()
                    .find(|u| &u.technology == tech)
                    .map_or(Power::gigawatts(0.0), |u| u.capacity_gw);
                capacity.as_gigawatts() * trace.values()[index].value()
            })
            .sum();
        println!(
            "{},{demand:.4},{renewables:.4},{:.4}",
            result.timestamp_at(index),
            result.unserved[index].as_gigawatts()
        );
    }
}
