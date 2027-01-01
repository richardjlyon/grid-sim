//! F-12's open mark: do the physical wind traces (pack `cf-physical`, no
//! calibration) give the wind a fleet would have made in 2022, 2023 and 2024
//! had none been turned down? The method and the mark were written first, in
//! `docs/notes/publication-gate-results.md` ("F-12's open mark ... the
//! method, fixed before the comparison", 21 December 2026).
//!
//! Model: each year's trace times that year's fixed fleet (the same fleet
//! sizes the held-out test uses). Target: wind the record counted (Elexon
//! metered wind plus NESO embedded wind) plus the curtailed volume cited in
//! `data/reference/wind-outturn-and-curtailment.toml`. Mark: within 10%.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use grid_core::trace::{load_per_unit_trace, load_power_trace_mw};

/// The mark, written before any comparison.
const MARK: f64 = 0.10;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn toml_file(path: &str) -> toml::Value {
    let text = std::fs::read_to_string(root().join(path)).unwrap();
    toml::from_str(&text).unwrap()
}

struct Comparison {
    model_twh: f64,
    offshore_twh: f64,
    onshore_twh: f64,
    recorded_twh: f64,
    curtailed_low_twh: f64,
    curtailed_high_twh: f64,
}

impl Comparison {
    /// Model over (record plus curtailed volume), less 1.
    fn difference(&self, curtailed_twh: f64) -> f64 {
        self.model_twh / (self.recorded_twh + curtailed_twh) - 1.0
    }
}

/// Fleet sizes in GW, offshore then onshore, as the held-out test takes them.
fn fleet(year: u32) -> (f64, f64) {
    if year == 2024 {
        let scenario = toml_file("scenarios/gb-2024-reference.toml");
        let fleet = scenario["zones"][0]["fleet"].as_array().unwrap();
        let gw = |tech: &str| {
            let entry = fleet
                .iter()
                .find(|e| e["technology"].as_str() == Some(tech));
            entry.unwrap()["capacity_gw"].as_float().unwrap()
        };
        return (gw("offshore_wind"), gw("onshore_wind"));
    }
    let record = toml_file("data/reference/held-out-years.toml");
    let record = &record[year.to_string()];
    (
        record["offshore_wind_gw"].as_float().unwrap(),
        record["onshore_wind_gw"].as_float().unwrap(),
    )
}

fn compare(year: u32) -> Comparison {
    let periods = if year.is_multiple_of(4) {
        17_568
    } else {
        17_520
    };
    let energy = |side: &str, gw: f64| -> f64 {
        let path = root().join(format!(
            "data/packs/cf-physical/gb_{side}_cf_{year}.parquet"
        ));
        let cf = load_per_unit_trace(&path, "cf", periods).unwrap();
        cf.values().iter().map(|v| v.value() * gw).sum::<f64>() * 0.5 / 1000.0
    };
    let (offshore_gw, onshore_gw) = fleet(year);
    let (offshore_twh, onshore_twh) = (
        energy("offshore", offshore_gw),
        energy("onshore", onshore_gw),
    );
    let dir = if year == 2024 {
        "2024/processed"
    } else {
        "held-out"
    };
    let recorded = |file: &str, column: &str| -> f64 {
        let path = root().join(format!("data/packs/{dir}/{file}_{year}.parquet"));
        let trace = load_power_trace_mw(&path, column, periods).unwrap();
        trace.values().iter().map(|p| p.as_gigawatts()).sum::<f64>() * 0.5 / 1000.0
    };
    let recorded_twh =
        recorded("generation_by_fuel", "wind") + recorded("demand", "embedded_wind_generation");
    let reference = toml_file("data/reference/wind-outturn-and-curtailment.toml");
    let reference = &reference[year.to_string()];
    Comparison {
        model_twh: offshore_twh + onshore_twh,
        offshore_twh,
        onshore_twh,
        recorded_twh,
        curtailed_low_twh: reference["curtailed_low_twh"].as_float().unwrap(),
        curtailed_high_twh: reference["curtailed_high_twh"].as_float().unwrap(),
    }
}

fn assert_within_mark(year: u32) {
    let c = compare(year);
    for curtailed in [c.curtailed_low_twh, c.curtailed_high_twh] {
        let difference = c.difference(curtailed);
        eprintln!(
            "{year}: model {:.2} TWh, record {:.2}, curtailed {curtailed}, difference {:+.1}%",
            c.model_twh,
            c.recorded_twh,
            difference * 100.0
        );
        assert!(
            difference.abs() <= MARK,
            "{year}: {:+.1}% against a mark of 10%",
            difference * 100.0
        );
    }
}

#[test]
fn physical_wind_2022_is_within_10_percent_of_outturn_plus_curtailed() {
    assert_within_mark(2022);
}

#[test]
fn physical_wind_2023_is_within_10_percent_of_outturn_plus_curtailed() {
    assert_within_mark(2023);
}

#[test]
fn physical_wind_2024_is_within_10_percent_of_outturn_plus_curtailed_at_both_ends() {
    assert_within_mark(2024);
}

/// The numbers the result section quotes.
#[test]
fn physical_wind_comparison_is_pinned() {
    for year in [2022_u32, 2023, 2024] {
        let c = compare(year);
        let key = |what: &str| format!("physical_wind.{year}.{what}");
        pins::num(&key("model_twh"), c.model_twh, 1e-6);
        pins::num(&key("offshore_twh"), c.offshore_twh, 1e-6);
        pins::num(&key("onshore_twh"), c.onshore_twh, 1e-6);
        pins::num(&key("recorded_twh"), c.recorded_twh, 1e-6);
        pins::num(
            &key("difference_low_curtailed"),
            c.difference(c.curtailed_low_twh),
            1e-9,
        );
        pins::num(
            &key("difference_high_curtailed"),
            c.difference(c.curtailed_high_twh),
            1e-9,
        );
    }
}
