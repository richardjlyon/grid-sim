//! Montford's construction versus ours: one year alone, or one year
//! inside forty.
//!
//! His thread describes applying 2010 conditions to the CCC's 2050 fleet
//! — a single year, run on its own. Every 2010 figure this project has
//! produced comes instead from a CONTINUOUS 1985-2024 run, in which
//! storage enters January 2010 carrying whatever the preceding
//! twenty-five years left in it.
//!
//! These are not the same experiment, and the difference is not
//! obviously signed. A standalone year starts with full stores, which
//! helps it; but it also cannot draw on anything banked earlier, and it
//! ends without having to leave anything behind. Zeyringer et al. (2018)
//! run ten years both ways and treat the difference as a finding rather
//! than a nuisance, which is the right instinct: this measures it
//! instead of assuming it.
//!
//! Both runs use the identical fleet, storage, demand basis and heating
//! overlay. Only the horizon changes.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example standalone_2010
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::{Scenario, TraceFiles};
use grid_core::units::{Duration, Power};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");
    let contiguous = Scenario::load(&path).expect("scenario loads");

    // The same scenario, wound down to 2010 alone.
    let mut standalone = contiguous.clone();
    standalone.horizon.start = "2010-01-01T00:00:00Z".to_owned();
    standalone.horizon.end = "2010-12-31T23:30:00Z".to_owned();
    // The loader requires the trace set to cover the horizon EXACTLY, so
    // every per-year list is filtered down to its 2010 member. The
    // temperature trace is a single file spanning the whole record and
    // stays as it is — the heating overlay windows into it, which is
    // what makes the two runs share one set of constants.
    keep_2010(&mut standalone.zones[0].demand.base_profile);
    for entry in &mut standalone.zones[0].fleet {
        if let Some(trace) = entry.capacity_factor_trace.as_mut() {
            keep_2010(trace);
        }
    }

    let dt = Duration::half_hour();
    println!("2010 under the CCC 2050 fleet: one year alone, or one year inside forty\n");
    println!(
        "  {:<26} {:>10} {:>12} {:>12} {:>11}",
        "construction", "periods", "unserved GWh", "hours short", "deepest GW"
    );

    // Contiguous: run the record, then read 2010 out of it.
    let inputs = load_run_inputs(&contiguous, &root).expect("inputs load");
    let result = run(&contiguous, &inputs).expect("run completes");
    let (energy, hours, deepest) = summarise(
        result
            .unserved
            .iter()
            .enumerate()
            .filter(|(index, _)| result.timestamp_at(*index).civil_date().0 == 2010)
            .map(|(_, p)| *p),
        dt,
    );
    let contiguous_periods = result
        .unserved
        .iter()
        .enumerate()
        .filter(|(index, _)| result.timestamp_at(*index).civil_date().0 == 2010)
        .count();
    println!(
        "  {:<26} {contiguous_periods:>10} {energy:>12.1} {hours:>12.1} {deepest:>11.2}",
        "inside 1985-2024"
    );
    let (base_energy, base_deepest) = (energy, deepest);

    // Standalone: 2010 on its own, stores starting wherever the scenario
    // says they start.
    let alone_inputs = load_run_inputs(&standalone, &root).expect("standalone inputs load");
    let alone = run(&standalone, &alone_inputs).expect("standalone run completes");
    let (energy, hours, deepest) = summarise(alone.unserved.iter().copied(), dt);
    println!(
        "  {:<26} {:>10} {energy:>12.1} {hours:>12.1} {deepest:>11.2}",
        "2010 alone",
        alone.periods()
    );

    println!(
        "\n  difference: {:+.1} GWh ({:+.1}%), deepest half-hour {:+.2} GW",
        energy - base_energy,
        if base_energy > 0.0 {
            100.0 * (energy - base_energy) / base_energy
        } else {
            0.0
        },
        deepest - base_deepest
    );
    println!(
        "\nA standalone year begins with its stores as the scenario declares them and \
         owes nothing to any later year, so it is the MORE FAVOURABLE construction. The \
         contiguous run is the honest one for a storage question, and it is what every \
         other figure in this project uses."
    );
}

/// Total unserved energy, hours short, and the deepest half-hour.
fn summarise(series: impl Iterator<Item = Power>, dt: Duration) -> (f64, f64, f64) {
    let zero = Power::gigawatts(0.0);
    let (mut energy, mut hours, mut deepest) = (0.0_f64, 0.0_f64, 0.0_f64);
    for power in series {
        energy += (power * dt).as_gigawatt_hours();
        if power > zero {
            hours += 0.5;
            deepest = deepest.max(power.as_gigawatts());
        }
    }
    (energy, hours, deepest)
}

/// Filter a per-year trace list down to its 2010 member.
fn keep_2010(files: &mut TraceFiles) {
    if let TraceFiles::Many(paths) = files {
        let only: Vec<String> = paths
            .iter()
            .filter(|path| path.contains("2010"))
            .cloned()
            .collect();
        assert_eq!(
            only.len(),
            1,
            "expected exactly one 2010 trace, got {only:?}"
        );
        *files = TraceFiles::from_paths(only);
    }
}
