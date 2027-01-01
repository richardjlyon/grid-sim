//! F-07, F-08, F-09: the wind-capacity sweep offers a price only for a
//! scenario with a check against 2024 prices, and only at the scenario's own
//! wind capacity. Everywhere else it gives hours with gas off, a dispatch
//! quantity.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(args)
        .current_dir(root())
        .output()
        .unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "grid-cli-sweep-guard-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Run the single-zone sweep and return (header, rows of optional numbers).
fn sweep(
    scenario: &str,
    min: &str,
    max: &str,
    step: &str,
    name: &str,
) -> (Vec<String>, Vec<Vec<Option<f64>>>) {
    let dir = scratch(name);
    let out = cli(&[
        "sweep",
        "wind-capacity",
        "--scenario",
        scenario,
        "--out",
        dir.to_str().unwrap(),
        "--min-gw",
        min,
        "--max-gw",
        max,
        "--step-gw",
        step,
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let csv = std::fs::read_to_string(dir.join("module1_gas_marginal_vs_wind.csv")).unwrap();
    let mut lines = csv.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<String> = lines
        .next()
        .unwrap()
        .split(',')
        .map(str::to_owned)
        .collect();
    let rows = lines
        .map(|l| l.split(',').map(|v| v.parse::<f64>().ok()).collect())
        .collect();
    (header, rows)
}

fn col(header: &[String], name: &str) -> usize {
    header
        .iter()
        .position(|c| c == name)
        .unwrap_or_else(|| panic!("no column {name}"))
}

const PRICE_COLUMNS: [&str; 8] = [
    "pct_periods_gas_price_setting",
    "mean_smp_gbp_per_mwh",
    "wind_capture_ratio",
    "wind_capture_ratio_delivered",
    "wind_capture_ratio_imports_zero",
    "wind_capture_ratio_delivered_imports_zero",
    "wind_capture_ratio_imports_export",
    "wind_capture_ratio_delivered_imports_export",
];

fn reference_wind_gw() -> f64 {
    let scenario =
        grid_core::scenario::Scenario::load(&root().join("scenarios/gb-2024-reference.toml"))
            .unwrap();
    scenario.zones[0]
        .fleet
        .iter()
        .filter(|e| matches!(e.technology.as_str(), "onshore_wind" | "offshore_wind"))
        .map(|e| e.capacity_gw.as_gigawatts())
        .sum()
}

#[test]
fn away_from_the_calibrated_point_no_price_is_given_and_hours_gas_off_are() {
    let (header, rows) = sweep("scenarios/gb-2024-reference.toml", "25", "30", "5", "away");
    assert_eq!(rows.len(), 2);
    for row in &rows {
        for name in PRICE_COLUMNS {
            assert_eq!(
                row[col(&header, name)],
                None,
                "{name} must be empty away from the calibrated point"
            );
        }
    }
    for (row, gw) in rows.iter().zip([25.0, 30.0]) {
        let hours = row[col(&header, "hours_gas_off")].expect("hours_gas_off is a number");
        assert!((0.0..=8784.0).contains(&hours), "{hours}");
        pins::num(
            &format!("gb2024.wind_sweep.{gw}gw.hours_gas_off"),
            hours,
            1e-9,
        );
    }
}

#[test]
fn at_the_calibrated_point_the_price_is_given_and_matches_the_run() {
    let gw = reference_wind_gw();
    let text = format!("{gw}");
    let (header, rows) = sweep("scenarios/gb-2024-reference.toml", &text, &text, "1", "at");
    assert_eq!(rows.len(), 1);
    let ratio =
        rows[0][col(&header, "wind_capture_ratio")].expect("a price at the calibrated point");
    pins::num("gb2024.wind_capture_ratio", ratio, 1e-7);
    assert!(rows[0][col(&header, "mean_smp_gbp_per_mwh")].is_some());
}

#[test]
fn a_file_not_on_the_list_gets_no_price_even_at_its_own_wind_capacity() {
    let dir = scratch("renamed");
    std::fs::create_dir_all(&dir).unwrap();
    let text = std::fs::read_to_string(root().join("scenarios/gb-2024-reference.toml"))
        .unwrap()
        .replace(
            "name = \"GB-2024-reference\"",
            "name = \"GB-2024-reference-copy\"",
        );
    assert!(text.contains("GB-2024-reference-copy"));
    let path = dir.join("copy.toml");
    std::fs::write(&path, text).unwrap();
    let gw = format!("{}", reference_wind_gw());
    let (header, rows) = sweep(path.to_str().unwrap(), &gw, &gw, "1", "copy");
    for name in PRICE_COLUMNS {
        assert_eq!(
            rows[0][col(&header, name)],
            None,
            "{name} must be empty for a file not on the list"
        );
    }
}

#[test]
fn the_zonal_sweep_is_refused_for_a_file_with_no_check() {
    let dir = scratch("zonal");
    let out = cli(&[
        "sweep",
        "wind-capacity-zonal",
        "--scenario",
        "scenarios/gb-2024-3zone.toml",
        "--out",
        dir.to_str().unwrap(),
        "--zone",
        "NSCO",
        "--min-gw",
        "10",
        "--max-gw",
        "10",
        "--step-gw",
        "5",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no check against outturn exists for this file"),
        "{err}"
    );
    assert!(!dir.exists());
}
