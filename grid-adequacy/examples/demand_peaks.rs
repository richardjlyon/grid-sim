//! What peak demand does each scenario actually reach, and when?
//!
//! This exists to make one comparison checkable: Montford's public
//! claim (thread, 24 July 2026) that under 2010 weather "the 2010 peak
//! is over 200GW", against the peak our encoding of the same CCC 2050
//! fleet reaches. The two are NOT like for like and the differences are
//! printed alongside, because quoting the gap without them would be
//! dishonest in either direction.
//!
//! Reports, per scenario: annual demand, the record peak and when it
//! fell, the 2010 peak, the peak-to-mean ratio, and the firm capacity
//! the fleet can put against it.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example demand_peaks
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Power};

const SCENARIOS: [&str; 2] = [
    "scenarios/ccc-cb7-bp-2050-40y.toml",
    "scenarios/ccc-cb7-bp-2050-40y-heated.toml",
];

/// Technologies that can be counted on in a still, dark, cold hour —
/// everything that is not weather-driven and not storage.
const FIRM: [&str; 4] = [
    "nuclear",
    "beccs",
    "other_generation",
    "low_carbon_dispatchable",
];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();

    for relative in SCENARIOS {
        let scenario = Scenario::load(&root.join(relative)).expect("scenario loads");
        let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
        let result = run(&scenario, &inputs).expect("run completes");
        let dt = Duration::half_hour();

        let demand = &inputs.demand;
        let mut record_peak = Power::gigawatts(0.0);
        let mut record_peak_at = 0usize;
        let mut peak_2010 = Power::gigawatts(0.0);
        let mut peak_2010_at = 0usize;
        let mut total = 0.0_f64;
        for (index, &power) in demand.values().iter().enumerate() {
            total += (power * dt).as_gigawatt_hours();
            if power > record_peak {
                record_peak = power;
                record_peak_at = index;
            }
            let (year, _, _) = result.timestamp_at(index).civil_date();
            if year == 2010 && power > peak_2010 {
                peak_2010 = power;
                peak_2010_at = index;
            }
        }
        let periods = demand.values().len();
        let mean = total / (periods as f64 * 0.5);

        let firm: f64 = scenario.zones[0]
            .fleet
            .iter()
            .filter(|unit| FIRM.contains(&unit.technology.as_str()))
            .map(|unit| unit.capacity_gw.as_gigawatts())
            .sum();

        println!("\n=== {} ===", scenario.name);
        println!(
            "  annual demand           {:>8.2} TWh",
            total / 1000.0 / 40.0
        );
        println!("  mean demand             {mean:>8.2} GW");
        println!(
            "  RECORD peak             {:>8.2} GW  at {}",
            record_peak.as_gigawatts(),
            result.timestamp_at(record_peak_at)
        );
        println!(
            "  2010 peak               {:>8.2} GW  at {}",
            peak_2010.as_gigawatts(),
            result.timestamp_at(peak_2010_at)
        );
        println!(
            "  peak-to-mean            {:>8.3}",
            record_peak.as_gigawatts() / mean
        );
        println!("  firm capacity           {firm:>8.2} GW");
        println!(
            "  2010 peak less firm     {:>8.2} GW  (before wind, solar or storage)",
            peak_2010.as_gigawatts() - firm
        );
    }

    println!(
        "\nNOT LIKE FOR LIKE with Montford's \"over 200GW\": our demand carries only \
         RESIDENTIAL heat on the temperature record. Electric vehicles, commercial and \
         public heating all sit inside the flat 2024 shape and do not respond to cold. \
         Network losses are excluded from the CCC demand basis we transcribe. Every one of \
         those omissions pushes our peak DOWN."
    );
}
