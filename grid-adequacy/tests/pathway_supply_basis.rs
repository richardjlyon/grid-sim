//! Supply basis of the future-fleet scenarios (`pathway-supply-basis`,
//! `future-fleet-cf-decalibration`).
//!
//! 1. No future-fleet scenario may use a trace calibrated to what GB
//!    DELIVERED in 2024: that has 2024's curtailment in it, and the
//!    engine curtails again.
//! 2. A scenario that carries a publisher's name produces that
//!    publisher's own load factor, as the mean over 1985-2024.
//! 3. A wind fleet reaches that load factor by a lift of the wind SPEED
//!    at each site before the turbine curve (`scripts/pathway-wind/`),
//!    never by multiplying its output: so it never runs above the curve's
//!    own ceiling (second hostile review, F-12).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_core::scenario::{Scenario, TraceFiles};
use grid_core::trace::load_per_unit_trace_concat;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scenario(name: &str) -> Scenario {
    Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap()
}

const FUTURE_FLEETS: [&str; 16] = [
    "ccc-cb7-bp-2035",
    "ccc-cb7-bp-2050",
    "ccc-cb7-bp-2050-40y",
    "ccc-cb7-bp-2050-40y-heated",
    "xval-ccc-2050-2010",
    "xval-ccc-2050-2022",
    "xval-ccc-2050-8587",
    "fes2025-ee-2035",
    "fes2025-ee-2050",
    "cp2030-gb-copperplate",
    "cp2030-3zone-2024wire",
    "cp2030-3zone-plannedwire",
    "royal-society-37y",
    "royal-society-37y-mid",
    "royal-society-37y-lean",
    "royal-society-37y-heated",
];

#[test]
fn no_future_fleet_uses_a_trace_calibrated_to_2024_delivery() {
    for name in FUTURE_FLEETS {
        for zone in &scenario(name).zones {
            for entry in &zone.fleet {
                for path in entry
                    .capacity_factor_trace
                    .iter()
                    .flat_map(TraceFiles::paths)
                {
                    assert!(
                        path.contains("-physical/") || path.contains("/cf-pathway/"),
                        "{name}, {}: {path}",
                        entry.technology
                    );
                }
            }
        }
    }
}

/// Publisher load factors: (annual output + stated curtailment, TWh;
/// capacity, GW). Sources in `publisher_reconciliation.rs`; the CP2030
/// capacities are NESO's own (data workbook, sheet ES1, Further Flex),
/// not the DESNZ midpoints the scenario builds.
const CCC_2035: [(f64, f64); 3] = [(260.31, 70.0), (73.39, 28.89), (60.59, 70.01)];
const CCC_2050: [(f64, f64); 3] = [(509.34, 125.0), (107.42, 37.41), (92.59, 106.4)];
const FES_2035: [(f64, f64); 3] = [
    (267.388 + 2.048, 67.5195),
    (82.416 + 12.342, 38.5758),
    (50.393 + 13.042, 62.058),
];
const FES_2050: [(f64, f64); 3] = [
    (368.622 + 20.090, 96.3654),
    (105.753 + 21.564, 50.7156),
    (89.262 + 14.281, 100.9131),
];
const CP2030: [(f64, f64); 3] = [
    (186.665 + 10.801, 50.649_09),
    (57.758 + 12.441, 27.326_37),
    (44.691 + 4.979, 47.353_98),
];

/// The 40-year mean load factor of a technology across a scenario's
/// zones, with each entry's multiplier applied as the engine applies it.
fn record_mean(name: &str, tech: &str) -> f64 {
    const PERIODS: usize = 701_280;
    let (mut energy, mut capacity) = (0.0, 0.0);
    for zone in &scenario(name).zones {
        for entry in zone.fleet.iter().filter(|e| e.technology.as_str() == tech) {
            let first = entry.capacity_factor_trace.as_ref().unwrap().paths()[0].clone();
            let stem = first.rsplit_once('_').unwrap().0;
            let paths: Vec<PathBuf> = (1985..=2024)
                .map(|y| root().join(format!("{stem}_{y}.parquet")))
                .collect();
            let trace = load_per_unit_trace_concat(&paths, "cf", PERIODS).unwrap();
            let scale = entry.capacity_factor_scale.unwrap_or(1.0);
            let sum: f64 = trace
                .values()
                .iter()
                .map(|cf| (scale * cf.value()).min(1.0))
                .sum();
            let gw = entry.capacity_gw.as_gigawatts();
            energy += gw * sum / PERIODS as f64;
            capacity += gw;
        }
    }
    energy / capacity
}

#[test]
fn named_pathways_have_their_publishers_load_factors() {
    let cases = [
        ("ccc-cb7-bp-2035", CCC_2035),
        ("ccc-cb7-bp-2050", CCC_2050),
        ("ccc-cb7-bp-2050-40y", CCC_2050),
        ("ccc-cb7-bp-2050-40y-heated", CCC_2050),
        ("xval-ccc-2050-2010", CCC_2050),
        ("xval-ccc-2050-2022", CCC_2050),
        ("xval-ccc-2050-8587", CCC_2050),
        ("fes2025-ee-2035", FES_2035),
        ("fes2025-ee-2050", FES_2050),
        ("cp2030-gb-copperplate", CP2030),
        ("cp2030-3zone-2024wire", CP2030),
        ("cp2030-3zone-plannedwire", CP2030),
    ];
    for (name, targets) in cases {
        for (tech, (twh, gw)) in ["offshore_wind", "onshore_wind", "solar"]
            .iter()
            .zip(targets)
        {
            let published = twh * 1000.0 / gw / 8766.0;
            let model = record_mean(name, tech);
            assert!(
                (model - published).abs() < 1e-4,
                "{name} {tech}: model {model:.4}, publisher {published:.4}"
            );
        }
    }
}

/// Every scenario file that carries a future fleet, the central cases
/// included.
fn every_future_fleet() -> Vec<&'static str> {
    let mut names = FUTURE_FLEETS.to_vec();
    names.extend([
        "ccc-cb7-bp-2035-central",
        "ccc-cb7-bp-2050-central",
        "ccc-cb7-bp-2050-40y-heated-central",
        "fes2025-ee-2035-central",
        "fes2025-ee-2050-central",
    ]);
    names
}

fn is_wind(tech: &str) -> bool {
    tech == "offshore_wind" || tech == "onshore_wind"
}

#[test]
fn no_wind_fleet_reaches_its_load_factor_by_scaling_its_output() {
    for name in every_future_fleet() {
        for zone in &scenario(name).zones {
            for entry in zone.fleet.iter().filter(|e| is_wind(e.technology.as_str())) {
                assert!(
                    entry.capacity_factor_scale.is_none(),
                    "{name}, {}: output scaled by {:?}",
                    entry.technology,
                    entry.capacity_factor_scale
                );
            }
        }
    }
}

/// The turbine curve's own ceiling: 95% of nameplate in full wind, less
/// 10% for losses (`scripts/era5-cf/derive_cf.py`, `*_PMAX` and
/// `WIND_LOSSES`). A national fleet above it is an artefact.
const CURVE_CEILING: f64 = 0.95 * 0.90;

#[test]
fn no_wind_fleet_runs_above_the_turbine_curves_ceiling() {
    for name in every_future_fleet() {
        for zone in &scenario(name).zones {
            for entry in zone.fleet.iter().filter(|e| is_wind(e.technology.as_str())) {
                let scale = entry.capacity_factor_scale.unwrap_or(1.0);
                for path in entry.capacity_factor_trace.as_ref().unwrap().paths() {
                    let periods = if is_leap(path) { 17_568 } else { 17_520 };
                    let trace =
                        load_per_unit_trace_concat(&[root().join(path)], "cf", periods).unwrap();
                    let highest = trace
                        .values()
                        .iter()
                        .map(|cf| (scale * cf.value()).min(1.0))
                        .fold(0.0, f64::max);
                    assert!(
                        highest <= CURVE_CEILING + 1e-9,
                        "{name}, {}, {path}: runs at {highest:.4} of nameplate",
                        entry.technology
                    );
                }
            }
        }
    }
}

/// Whether a yearly trace file (`..._<year>.parquet`) is a leap year's.
fn is_leap(path: &str) -> bool {
    let year: u32 = path
        .rsplit_once('_')
        .and_then(|(_, tail)| tail.strip_suffix(".parquet"))
        .and_then(|y| y.parse().ok())
        .unwrap();
    year.is_multiple_of(4)
}
