//! BOOKEND: grant the CCC the turbine performance its own pathway implies.
//!
//! Our scenarios drive the 2050 fleet with capacity-factor traces derived
//! from real weather and a 2024-vintage machine. The CCC's own published
//! output implies BETTER machines: offshore 0.4651, onshore 0.3278,
//! solar 0.0993 against what our traces deliver. A 2050 offshore turbine
//! is taller, on a better site, with a different power curve, and the
//! engine has no way to say so
//! (`openspec/changes/turbine-spec/proposal.md`).
//!
//! Building that physics is the largest job on the branch. This is the
//! cheap alternative the register prescribes: hand the pathway the
//! performance it claims, and see whether it still falls short. If it
//! does, the physics never has to be built.
//!
//! TWO SHAPES, IDENTICAL ANNUAL ENERGY. The register records that a flat
//! multiplicative uplift is NOT the generous case, and that the shape
//! sensitivity exceeds the whole benefit. So both are run:
//!
//! - **flat** — `cf' = min(1, k·cf)`. Every hour improves in proportion.
//!   The wrong shape physically: it gives the biggest absolute gain in
//!   the hours that were already windy, which are not the hours that
//!   bind.
//! - **tail-weighted** — `cf' = cf^a`, `a < 1`. Concave, so it lifts LOW
//!   capacity factors proportionally more than high ones, holds 0 at 0
//!   and 1 at 1. This is what a bigger rotor per MW of generator
//!   actually does: more output in light winds, rated power reached
//!   earlier. It is the shape that helps in a lull, and therefore the
//!   genuinely generous case.
//!
//! Both `k` and `a` are solved so the uplifted trace hits the CCC's
//! implied mean capacity factor EXACTLY. The two runs therefore deliver
//! the same annual energy and differ only in when it arrives.
//!
//! Solar is uplifted flat only — a panel has no rotor and no power curve,
//! so the tail argument does not apply to it. Declared, not assumed.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example bookend_turbines
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::{Scenario, TechId};
use grid_core::trace::Trace;
use grid_core::units::{Duration, PerUnit};

/// The capacity factors the CCC's own 2050 output implies
/// (`openspec/changes/turbine-spec/proposal.md`).
const CCC_IMPLIED: [(&str, f64); 3] = [
    ("offshore_wind", 0.4651),
    ("onshore_wind", 0.3278),
    ("solar", 0.0993),
];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");
    let scenario = Scenario::load(&path).expect("scenario loads");
    let base = load_run_inputs(&scenario, &root).expect("inputs load");

    println!("BOOKEND — CCC 2050 fleet granted its own implied turbine performance");
    println!("scenario: {} (heated, losses included)\n", scenario.name);

    println!("  technology        our mean CF   CCC implied   uplift");
    for (tech, target) in CCC_IMPLIED {
        if let Some(trace) = base.capacity_factors.get(&TechId::new(tech)) {
            let mean = mean_cf(trace);
            println!(
                "  {tech:<16} {mean:>11.4} {target:>13.4} {:>8.2}x",
                target / mean
            );
        }
    }

    let baseline = run(&scenario, &base).expect("run completes");
    let dt = Duration::half_hour();
    let baseline_total = baseline.total_unserved().as_gigawatt_hours();
    let baseline_2010: f64 = year_unserved(&baseline, 2010);
    let baseline_years = years_short(&baseline);

    println!(
        "\n  {:<22} {:>14} {:>14} {:>16}",
        "case", "record GWh", "2010 GWh", "years short /40"
    );
    println!(
        "  {:<22} {baseline_total:>14.1} {baseline_2010:>14.1} {baseline_years:>16}",
        "as committed"
    );

    for shape in ["flat", "tail-weighted"] {
        let mut inputs = base.clone();
        let mut factors: BTreeMap<TechId, Trace<PerUnit>> = BTreeMap::new();
        for (tech, target) in CCC_IMPLIED {
            let Some(trace) = base.capacity_factors.get(&TechId::new(tech)) else {
                continue;
            };
            // Solar takes the flat uplift in both cases (no rotor, no
            // power curve — the tail argument is about turbines).
            let uplifted = if shape == "flat" || tech == "solar" {
                flat_uplift(trace, target)
            } else {
                tail_uplift(trace, target)
            };
            factors.insert(TechId::new(tech), uplifted);
        }
        for (tech, trace) in factors {
            inputs.capacity_factors.insert(tech, trace);
        }

        // Energy check: both shapes must deliver the same annual energy,
        // or the comparison is not a comparison.
        let delivered: f64 = CCC_IMPLIED
            .iter()
            .filter_map(|(tech, _)| inputs.capacity_factors.get(&TechId::new(*tech)))
            .map(mean_cf)
            .sum();

        let result = run(&scenario, &inputs).expect("run completes");
        let total = result.total_unserved().as_gigawatt_hours();
        let y2010 = year_unserved(&result, 2010);
        println!(
            "  {shape:<22} {total:>14.1} {y2010:>14.1} {:>16}   (Σ mean CF {delivered:.4})",
            years_short(&result)
        );
        let _ = dt;
    }

    println!(
        "\nThe test this settles: if every one of the forty weather years still falls \
         short with the CCC's own turbine performance granted in BOTH shapes, the \
         turbine-spec physics never has to be built and the finding is robust to it."
    );
}

/// Mean capacity factor over the whole trace.
fn mean_cf(trace: &Trace<PerUnit>) -> f64 {
    let values = trace.values();
    values.iter().map(|v| v.value()).sum::<f64>() / values.len() as f64
}

/// `cf' = min(1, k·cf)`, with `k` solved so the mean hits `target`.
/// Bisected because the cap makes it non-linear in `k`.
fn flat_uplift(trace: &Trace<PerUnit>, target: f64) -> Trace<PerUnit> {
    let apply = |k: f64| -> f64 {
        trace
            .values()
            .iter()
            .map(|v| (k * v.value()).min(1.0))
            .sum::<f64>()
            / trace.values().len() as f64
    };
    let k = bisect(1.0, 100.0, target, apply);
    let values: Vec<PerUnit> = trace
        .values()
        .iter()
        .map(|v| PerUnit::new((k * v.value()).min(1.0)))
        .collect();
    Trace::from_parts(trace.start(), values).expect("uplifted trace")
}

/// `cf' = cf^a`, `a < 1`, with `a` solved so the mean hits `target`.
/// Concave: lifts light-wind hours proportionally more than windy ones,
/// fixes 0 at 0 and 1 at 1 — a bigger rotor per MW of generator.
fn tail_uplift(trace: &Trace<PerUnit>, target: f64) -> Trace<PerUnit> {
    let apply = |a: f64| -> f64 {
        trace
            .values()
            .iter()
            .map(|v| v.value().powf(a))
            .sum::<f64>()
            / trace.values().len() as f64
    };
    // Smaller exponent => larger mean, so the search runs downward.
    let a = bisect_decreasing(0.01, 1.0, target, apply);
    let values: Vec<PerUnit> = trace
        .values()
        .iter()
        .map(|v| PerUnit::new(v.value().powf(a).min(1.0)))
        .collect();
    Trace::from_parts(trace.start(), values).expect("uplifted trace")
}

/// Bisect an increasing function to hit `target`.
fn bisect(mut lo: f64, mut hi: f64, target: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Bisect a decreasing function to hit `target`.
fn bisect_decreasing(mut lo: f64, mut hi: f64, target: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn year_unserved(result: &grid_adequacy::RunResult, year: i64) -> f64 {
    let dt = Duration::half_hour();
    result
        .unserved
        .iter()
        .enumerate()
        .filter(|(index, _)| result.timestamp_at(*index).civil_date().0 == year)
        .map(|(_, &p)| (p * dt).as_gigawatt_hours())
        .sum()
}

fn years_short(result: &grid_adequacy::RunResult) -> usize {
    let mut short: BTreeMap<i64, bool> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let year = result.timestamp_at(index).civil_date().0;
        let entry = short.entry(year).or_insert(false);
        if power.as_gigawatts() > 0.0 {
            *entry = true;
        }
    }
    short.values().filter(|v| **v).count()
}
