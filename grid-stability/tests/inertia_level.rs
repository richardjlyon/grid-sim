//! The inertia method's LEVEL against NESO's series, in 2024 and in two years
//! it took nothing from (`inertia-level`). Unit loadings are 2024's.
//!
//! The band and the correlation floor were fixed before the 2022 and 2023
//! results were seen. Each has a control that must fail it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::PathBuf;

use grid_core::trace::load_power_trace_mw;
use grid_core::units::Inertia;
use grid_stability::{correlate, inertia_from_generation};

const LEVEL: std::ops::RangeInclusive<f64> = 0.75..=1.25;
const LEAST_CORRELATION: f64 = 0.9;

struct Year {
    fuels: Vec<(String, Vec<f64>)>,
    demand: Vec<f64>,
    neso: Vec<Inertia>,
}

fn year(year: u32) -> Year {
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/packs");
    let dir = if year == 2024 {
        "2024/processed"
    } else {
        "held-out"
    };
    let column = |file: &str, column: &str| -> Vec<f64> {
        let path = packs.join(dir).join(format!("{file}_{year}.parquet"));
        let periods = if year.is_multiple_of(4) {
            17_568
        } else {
            17_520
        };
        load_power_trace_mw(&path, column, periods)
            .unwrap_or_else(|e| panic!("build scripts/held-out-years: {e}"))
            .values()
            .iter()
            .map(|p| p.as_gigawatts() * 1e3)
            .collect()
    };
    let fuels = [
        ("ccgt", "ccgt"),
        ("ocgt", "ocgt"),
        ("nuclear", "nuclear"),
        ("biomass", "biomass"),
        ("coal", "coal"),
        ("npshyd", "hydro"),
        ("oil", "oil"),
        ("ps", "pumped_storage"),
    ]
    .map(|(fuel, tech)| (tech.to_owned(), column("generation_by_fuel", fuel)))
    .to_vec();
    Year {
        fuels,
        demand: column("demand", "underlying_demand"),
        neso: column("inertia_outturn", "outturn_inertia_gva_s")
            .into_iter()
            .map(Inertia::gigavolt_ampere_seconds)
            .collect(),
    }
}

#[test]
fn inertia_level_and_shape_match_neso_in_years_it_never_saw() {
    for y in [2022, 2023, 2024] {
        let data = year(y);
        let ours = inertia_from_generation(&data.fuels, &data.demand).unwrap();
        let fit = correlate(&ours, &data.neso).unwrap();
        eprintln!(
            "{y}: NESO/ours {:.3}, r {:.3}",
            fit.median_ratio, fit.pearson_r
        );
        assert!(
            LEVEL.contains(&fit.median_ratio),
            "{y}: {}",
            fit.median_ratio
        );
        assert!(fit.pearson_r >= LEAST_CORRELATION, "{y}: {}", fit.pearson_r);
        pins::num(
            &format!("inertia.{y}.neso_over_ours"),
            fit.median_ratio,
            1e-9,
        );
        pins::num(&format!("inertia.{y}.correlation"), fit.pearson_r, 1e-9);
    }
}

/// Plant alone is too low, and a constant has no shape.
#[test]
fn leaving_demand_out_fails_the_level_and_a_constant_fails_the_shape() {
    for y in [2022, 2023, 2024] {
        let data = year(y);
        let plant = inertia_from_generation(&data.fuels, &[]).unwrap();
        let fit = correlate(&plant, &data.neso).unwrap();
        assert!(
            !LEVEL.contains(&fit.median_ratio),
            "{y}: {}",
            fit.median_ratio
        );
        let flat = vec![Inertia::gigavolt_ampere_seconds(170.0); data.neso.len()];
        assert!(correlate(&flat, &data.neso).is_err());
    }
}
