//! Duration curves for any technology in any scenario, normalised so
//! plant of different sizes can be compared by SHAPE.
//!
//! WHY THIS EXISTS. The CCC 2050 study says its unnamed dispatchable
//! plant "is not a peaker". That is a comparative claim, and a reader
//! who does not already know what a peaking plant's duty cycle looks
//! like cannot check it — they are being asked to take the word
//! "peaker" on trust. This emits the comparison instead: the same
//! statistic, measured the same way by the same engine, for the plant
//! under test and for a REAL peaking plant.
//!
//! THE REAL PEAKER IS GB'S OWN OCGT FLEET IN 2024, AND IT IS TAKEN FROM
//! OBSERVED METERED OUTPUT, NOT FROM A MODEL RUN. Open-cycle gas
//! turbines are the textbook peaking technology: expensive per unit of
//! energy, cheap per unit of capacity, so they are built to run for a
//! few hours at the very top of demand and sit idle the rest of the
//! year.
//!
//! It has to come from the observed trace because the MODELLED OCGT
//! never runs at all. The reference scenario carries 1.0 GW of OCGT
//! behind 30 GW of CCGT in a fixed merit order, so the stack never
//! reaches it: the engine reports a 0% load factor and an idle fleet in
//! every half-hour of the year. That is an artefact of merit-order
//! dispatch, not a fact about peaking plant, and using it as the
//! reference curve would have been badly wrong. The observed series is
//! what actually happened.
//!
//! WHAT IS AND IS NOT COMPARABLE HERE. Both axes are normalised — output
//! as a percentage of each plant's OWN capacity, against percentage of
//! half-hours — so the curves compare DUTY CYCLE and nothing else. They
//! are deliberately not comparable in absolute size, and they do not
//! cover the same span: the CCC run is forty weather years, the 2024
//! reference is one observed year. Shape is the claim; magnitude is not.
//!
//! NORMALISATION, STATED. Every series is expressed as a percentage of
//! its own PEAK output, so no installed-capacity figure is needed for
//! the observed trace and none is assumed. For the CCC plant the peak
//! and the installed capacity are the same number — it reaches full
//! output — so its curve reads identically either way.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_duration_curve -- \
//!     ccc-cb7-bp-2050-40y-heated.toml low_carbon_dispatchable \
//!     data/packs/2024/processed/generation_by_fuel_2024.csv ocgt
//! ```
//!
//! Arguments are pairs. A pair whose first element ends in `.toml` is a
//! (scenario, technology) model run; one ending in `.csv` is an
//! (observed trace, column) series in MW. One row per 1/1000th of each
//! record.

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::Duration;

/// Rows emitted per series: the curve at 0.1% resolution.
const BUCKETS: usize = 1000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(
        args.len() >= 2 && args.len().is_multiple_of(2),
        "usage: <scenario.toml> <technology> [<scenario.toml> <technology> ...]"
    );

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();

    println!("series,percentile,percent_of_peak");
    for pair in args.chunks(2) {
        if pair[0].ends_with(".csv") {
            emit_observed(&root, &pair[0], &pair[1]);
        } else {
            emit(&root, &pair[0], &pair[1]);
        }
    }
}

/// A series from an OBSERVED metered trace (MW), normalised by its own
/// peak. Blank and unparseable cells are skipped rather than read as
/// zero: a missing meter reading is not an idle plant, and treating it
/// as one would flatten the very statistic being measured.
fn emit_observed(root: &Path, relative: &str, column: &str) {
    let path = root.join(relative);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} reads: {e}", path.display()));
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().expect("header row").split(',').collect();
    let index = header
        .iter()
        .position(|h| *h == column)
        .unwrap_or_else(|| panic!("{relative} has no column {column}"));

    let mut output: Vec<f64> = Vec::new();
    for line in lines {
        let Some(cell) = line.split(',').nth(index) else {
            continue;
        };
        if let Ok(v) = cell.trim().parse::<f64>()
            && v.is_finite()
        {
            output.push(v);
        }
    }
    assert!(!output.is_empty(), "{relative}: {column} has no readings");
    output.sort_by(|a, b| b.partial_cmp(a).expect("no NaN retained"));
    let peak = output[0];
    assert!(peak > 0.0, "{relative}: {column} never produced anything");

    let label = format!("{column}@observed-2024");
    for bucket in 0..=BUCKETS {
        let at = ((bucket * (output.len() - 1)) / BUCKETS).min(output.len() - 1);
        println!(
            "{label},{:.4},{:.4}",
            100.0 * bucket as f64 / BUCKETS as f64,
            100.0 * output[at] / peak
        );
    }
    let mean = output.iter().sum::<f64>() / output.len() as f64;
    let above_half = output.iter().filter(|v| **v >= 0.5 * peak).count();
    eprintln!(
        "{label}: peak {peak:.0} MW, load factor {:.1}% of peak, \
         above half its peak in {:.2}% of half-hours",
        100.0 * mean / peak,
        100.0 * above_half as f64 / output.len() as f64
    );
}

fn emit(root: &Path, scenario_file: &str, tech: &str) {
    let scenario = Scenario::load(&root.join("scenarios").join(scenario_file))
        .unwrap_or_else(|e| panic!("{scenario_file} loads: {e}"));
    let inputs = load_run_inputs(&scenario, root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");

    let capacity_gw = scenario
        .zones
        .iter()
        .flat_map(|z| &z.fleet)
        .find(|u| u.technology.as_str() == tech)
        .unwrap_or_else(|| panic!("{scenario_file} has no {tech}"))
        .capacity_gw
        .as_gigawatts();

    let series = &result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == tech)
        .unwrap_or_else(|| panic!("{tech} did not dispatch in {scenario_file}"))
        .power;

    // Sorted descending: the duration curve proper.
    let mut output: Vec<f64> = series.iter().map(|p| p.as_gigawatts()).collect();
    output.sort_by(|a, b| b.partial_cmp(a).expect("no NaN in dispatch output"));

    let label = format!("{tech}@{}", scenario_file.trim_end_matches(".toml"));
    let peak = output[0].max(f64::MIN_POSITIVE);
    for bucket in 0..=BUCKETS {
        let index = ((bucket * (output.len() - 1)) / BUCKETS).min(output.len() - 1);
        println!(
            "{label},{:.4},{:.4}",
            100.0 * bucket as f64 / BUCKETS as f64,
            100.0 * output[index] / peak
        );
    }

    // The two summary statistics the study quotes off this curve.
    let dt = Duration::half_hour();
    let energy: f64 = series.iter().map(|p| (*p * dt).as_gigawatt_hours()).sum();
    let hours = output.len() as f64 * 0.5;
    let load_factor = 100.0 * energy / (capacity_gw * hours);
    let idle = 100.0 * output.iter().filter(|v| **v <= 1e-9).count() as f64 / output.len() as f64;
    let above_half = output.iter().filter(|v| **v >= 0.5 * peak).count();
    eprintln!(
        "{label}: {capacity_gw:.2} GW installed, peak {peak:.2} GW, \
         load factor {load_factor:.1}% of installed, idle in {idle:.1}% of half-hours, \
         above half its peak in {:.2}%",
        100.0 * above_half as f64 / output.len() as f64
    );
}
