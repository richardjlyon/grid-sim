//! Where does 2010 rank against the whole weather record?
//!
//! The Montford claim is about one year. The thing a single-year model
//! cannot say — and the reason this project exists alongside it — is
//! whether that year is exceptional or ordinary. This runs the CCC 2050
//! fleet continuously across 1985-2024 and reports the shortfall
//! attributed to each weather year, ranked.
//!
//! Note the horizon is CONTINUOUS: storage state carries across year
//! boundaries, so a year's figure includes the state its predecessor
//! left behind. That is the honest construction for a storage question
//! and it means the years are not independent samples.
//!
//! Defaults to the unheated forty-year scenario. Pass a scenario path
//! to rank any other — in particular the heated twin, where demand
//! responds to each year's temperature as well as its wind:
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example weather_year_ranking
//! cargo run --release -p grid-adequacy --example weather_year_ranking -- \
//!     scenarios/ccc-cb7-bp-2050-40y-heated.toml
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Energy, Power};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let relative = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "scenarios/ccc-cb7-bp-2050-40y.toml".to_owned());
    let path = root.join(&relative);
    let scenario = Scenario::load(&path).expect("scenario loads");
    let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");
    let dt = Duration::half_hour();
    let zero = Power::gigawatts(0.0);

    let mut unserved: BTreeMap<i64, Energy> = BTreeMap::new();
    let mut periods_short: BTreeMap<i64, usize> = BTreeMap::new();
    let mut deepest: BTreeMap<i64, Power> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let (year, _, _) = result.timestamp_at(index).civil_date();
        let entry = unserved.entry(year).or_insert(Energy::gigawatt_hours(0.0));
        *entry = *entry + power * dt;
        if power > zero {
            *periods_short.entry(year).or_insert(0) += 1;
            let worst = deepest.entry(year).or_insert(zero);
            if power > *worst {
                *worst = power;
            }
        }
    }

    let total = result.total_unserved().as_gigawatt_hours();
    println!(
        "{}: {} periods, 1985-2024 continuous",
        scenario.name,
        result.periods()
    );
    println!("total unserved across the record: {total:.1} GWh\n");

    let mut ranked: Vec<(&i64, &Energy)> = unserved.iter().collect();
    ranked.sort_by(|a, b| {
        b.1.as_gigawatt_hours()
            .partial_cmp(&a.1.as_gigawatt_hours())
            .unwrap_or(core::cmp::Ordering::Equal)
    });

    println!("  rank  year   unserved GWh   hours short   deepest GW");
    for (rank, (year, energy)) in ranked.iter().enumerate() {
        let marker = if **year == 2010 { "  <-- 2010" } else { "" };
        println!(
            "  {:>4}  {year}   {:>12.1}   {:>11.1}   {:>10.2}{marker}",
            rank + 1,
            energy.as_gigawatt_hours(),
            periods_short.get(year).copied().unwrap_or(0) as f64 * 0.5,
            deepest.get(year).copied().unwrap_or(zero).as_gigawatts(),
        );
    }

    // The question the single-year study cannot answer.
    if let Some(position) = ranked.iter().position(|(y, _)| **y == 2010) {
        let value = ranked[position].1.as_gigawatt_hours();
        let worst = ranked[0].1.as_gigawatt_hours();
        let median = ranked[ranked.len() / 2].1.as_gigawatt_hours();
        println!(
            "\n2010 ranks {} of {} weather years: {:.1} GWh against a worst year of {:.1} \
             and a median of {:.1}",
            position + 1,
            ranked.len(),
            value,
            worst,
            median
        );
        println!(
            "  2010 is {:.2}x the median year and {:.0}% of the worst",
            if median > 0.0 { value / median } else { 0.0 },
            if worst > 0.0 {
                100.0 * value / worst
            } else {
                0.0
            }
        );
    }
}
