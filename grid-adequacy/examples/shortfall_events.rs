//! Where does the shortfall actually live?
//!
//! The claim this branch exists to test takes the form "the system falls
//! short by X over Y hours". That sentence needs the shape of the
//! shortfall, not its annual total: energy concentrated in three January
//! evenings is a different proposition from the same energy spread over
//! a year, and only the first is what a reader understands by a system
//! failing.
//!
//! Prints, per scenario: every contiguous run of periods with unserved
//! energy, its duration, its energy and its peak power; then the totals
//! and the concentration. Finally it sets the shortfall against the
//! CCC's own declared demand flexibility (32.55 GW at peak in 2050,
//! 22.0 GW at 2035 — `data/reference/pathways-published.toml`), which
//! our scenarios currently exclude, to show how much of the shortfall
//! sits inside an asset the pathway declares and we withhold.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example shortfall_events
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use grid_adequacy::{RunResult, load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Energy, Power};

/// The CCC's declared smart demand flexibility at peak, by snapshot year
/// (Figure 7.5.3 note 3, "flexibility at peak"; transcribed in
/// `data/reference/pathways-published.toml`). Excluded from our
/// scenarios with the magnitude named.
const DECLARED_FLEXIBILITY_GW: [(&str, f64); 2] = [("2050", 32.55), ("2035", 22.0)];

struct Event {
    start: usize,
    periods: usize,
    energy: Energy,
    peak: Power,
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    for name in [
        "scenarios/ccc-cb7-bp-2050.toml",
        "scenarios/ccc-cb7-bp-2035.toml",
    ] {
        println!("=== {name}");
        match report(&root.join(name), &root) {
            Ok(()) => {}
            Err(reason) => println!("  SKIPPED: {reason}"),
        }
        println!();
    }
}

fn report(path: &Path, root: &Path) -> Result<(), String> {
    let scenario = Scenario::load(path).map_err(|e| e.to_string())?;
    let inputs = load_run_inputs(&scenario, root).map_err(|e| e.to_string())?;
    let result = run(&scenario, &inputs).map_err(|e| e.to_string())?;
    let dt = Duration::half_hour();
    let zero = Power::gigawatts(0.0);

    let mut events: Vec<Event> = Vec::new();
    let mut index = 0usize;
    while index < result.unserved.len() {
        if result.unserved[index] <= zero {
            index += 1;
            continue;
        }
        let start = index;
        let mut energy = zero * dt;
        let mut peak = zero;
        while index < result.unserved.len() && result.unserved[index] > zero {
            energy = energy + result.unserved[index] * dt;
            if result.unserved[index] > peak {
                peak = result.unserved[index];
            }
            index += 1;
        }
        events.push(Event {
            start,
            periods: index - start,
            energy,
            peak,
        });
    }

    let total = result.total_unserved().as_gigawatt_hours();
    if events.is_empty() {
        println!("  no unserved energy");
        return Ok(());
    }

    println!(
        "  {} events, {:.1} GWh unserved over {} periods ({:.1} h)",
        events.len(),
        total,
        events.iter().map(|e| e.periods).sum::<usize>(),
        events.iter().map(|e| e.periods).sum::<usize>() as f64 * 0.5,
    );

    let mut ranked: Vec<&Event> = events.iter().collect();
    ranked.sort_by(|a, b| {
        b.energy
            .as_gigawatt_hours()
            .partial_cmp(&a.energy.as_gigawatt_hours())
            .unwrap_or(core::cmp::Ordering::Equal)
    });

    println!("  worst events:");
    for event in ranked.iter().take(8) {
        println!(
            "    {}  {:>4} periods ({:>5.1} h)  {:>8.1} GWh  peak {:>6.2} GW",
            result.timestamp_at(event.start),
            event.periods,
            event.periods as f64 * 0.5,
            event.energy.as_gigawatt_hours(),
            event.peak.as_gigawatts(),
        );
    }

    let top_share: f64 = ranked
        .iter()
        .take(5)
        .map(|e| e.energy.as_gigawatt_hours())
        .sum::<f64>()
        / total;
    println!(
        "  the five worst events carry {:.1}% of it",
        top_share * 100.0
    );

    let overall_peak = ranked
        .iter()
        .map(|e| e.peak.as_gigawatts())
        .fold(0.0_f64, f64::max);
    println!("  deepest half-hour: {overall_peak:.2} GW short");

    // Set it against the flexibility the pathway declares and we exclude.
    let year = if path.to_string_lossy().contains("2050") {
        "2050"
    } else {
        "2035"
    };
    let flexibility = DECLARED_FLEXIBILITY_GW
        .iter()
        .find(|(y, _)| *y == year)
        .map(|(_, gw)| *gw)
        .unwrap_or(0.0);
    println!(
        "  CCC declares {flexibility:.2} GW of smart demand flexibility at peak, which we exclude:"
    );
    println!(
        "    it exceeds the deepest half-hour ({overall_peak:.2} GW): {}",
        if flexibility > overall_peak {
            "YES — no half-hour is deeper than the flexibility withheld"
        } else {
            "no"
        }
    );
    let covered: f64 = ranked
        .iter()
        .filter(|e| e.peak.as_gigawatts() <= flexibility)
        .map(|e| e.energy.as_gigawatt_hours())
        .sum();
    println!(
        "    events whose every half-hour sits inside it: {:.1} GWh of {:.1} ({:.1}%)",
        covered,
        total,
        100.0 * covered / total
    );
    for hours in [2.0_f64, 4.0, 8.0, 24.0] {
        let budget = flexibility * hours;
        let within: f64 = ranked
            .iter()
            .filter(|e| {
                e.energy.as_gigawatt_hours() <= budget && e.peak.as_gigawatts() <= flexibility
            })
            .map(|e| e.energy.as_gigawatt_hours())
            .sum();
        println!(
            "    shiftable within a {hours:>4.0} h window ({budget:>7.1} GWh per event): \
             {within:>8.1} GWh ({:.1}% of the shortfall)",
            100.0 * within / total
        );
    }
    Ok(())
}

/// Silence the unused-import lint when the helper set changes.
#[allow(dead_code)]
fn _unused(_r: &RunResult) {}
