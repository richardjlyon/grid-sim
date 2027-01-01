//! Pinned regression tests for the Stage 6 NESO enrichment inertia
//! characterisation (CLAUDE.md rule: every published number gets a pinned
//! regression test before it is quoted anywhere).
//!
//! `inertia_method_tracks_neso_2024` pins the Task 7 full-year 2024 run of
//! `grid-cli stability validate-inertia`, correlating the bottom-up
//! `grid_stability::inertia_from_generation` estimate against the NESO
//! System Inertia outturn series, recorded in
//! `docs/notes/stage-6-inertia-validation-run-report.md` §1.
//!
//! `engine_inertia_tracks_neso_2024` pins the Task 9 full-year 2024 run of
//! `grid-cli stability inertia --reference <neso parquet>`, correlating the
//! engine's own dispatch-derived `inertia_series` (the canonical
//! `scenarios/gb-2024-reference.toml` scenario) against the same NESO
//! outturn series, recorded in
//! `docs/notes/stage-6-inertia-validation-run-report.md` §5.
//!
//! Both hold the level too (0.75 to 1.25 of NESO's) since December 2026
//! (`inertia-level`): the old method gave less than half.
//!
//! Any intentional engine change that moves these must update both this
//! test and the run report — that is the point.
//!
//! Requires the locally built 2024 data pack (fetched, not committed);
//! fails loudly if it is absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::Path;
use std::process::Command;

/// Both series cover the whole of 2024, so every period matches.
const PERIODS: usize = 17568;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Fail loudly if the 2024 data pack has not been built locally.
fn require_pack() {
    let probe = repo_root().join("data/packs/2024/processed/generation_by_fuel_2024.parquet");
    assert!(
        probe.exists(),
        "2024 data pack is missing ({}) — build the pack first: run \
         scripts/fetch-2024 (fetch.py, build.py)",
        probe.display()
    );
}

/// Read a numeric or quoted value from our own report.toml format.
fn report_value(report: &str, key: &str) -> String {
    report
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_owned())
        })
        .unwrap_or_else(|| panic!("report.toml has no key {key:?}"))
}

#[test]
fn inertia_method_tracks_neso_2024() {
    require_pack();
    let out_path = std::env::temp_dir()
        .join("grid-cli-stability-tests")
        .join("regression-validate-inertia-2024.toml");
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    if out_path.exists() {
        std::fs::remove_file(&out_path).unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "stability",
            "validate-inertia",
            "--base-dir",
            ".",
            "--out",
            out_path.to_str().unwrap(),
        ])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "validate-inertia failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report = std::fs::read_to_string(&out_path).unwrap();

    let number = |key: &str| -> f64 { report_value(&report, key).parse().unwrap() };
    assert_eq!(number("n") as usize, PERIODS);
    for key in ["pearson_r", "slope", "intercept", "median_ratio"] {
        pins::num(&format!("gb2024.inertia_method.{key}"), number(key), 1e-6);
    }
}

/// Task 9: the engine's own dispatch-derived `inertia_series` (the
/// canonical 2024 reference scenario) vs the NESO System Inertia
/// outturn series, via `grid-cli stability inertia --reference`.
#[test]
fn engine_inertia_tracks_neso_2024() {
    require_pack();
    let out_dir = std::env::temp_dir()
        .join("grid-cli-stability-tests")
        .join("regression-engine-inertia-2024");
    if out_dir.exists() {
        std::fs::remove_dir_all(&out_dir).unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "stability",
            "inertia",
            "--scenario",
            "scenarios/gb-2024-reference.toml",
            "--base-dir",
            ".",
            "--out",
            out_dir.to_str().unwrap(),
            "--reference",
            "data/packs/2024/processed/inertia_outturn_2024.parquet",
        ])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stability inertia --reference failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report = std::fs::read_to_string(out_dir.join("report.toml")).unwrap();

    let number = |key: &str| -> f64 { report_value(&report, key).parse().unwrap() };
    assert_eq!(number("n") as usize, PERIODS);
    pins::num("gb2024.inertia_engine.pearson_r", number("pearson_r"), 1e-6);
    let ratio = number("median_ratio");
    pins::num("gb2024.inertia_engine.median_ratio", ratio, 1e-6);
    assert!((0.75..=1.25).contains(&ratio), "{ratio}");
}

/// A level gate at ±25%, stated before any fix. Not a tolerance to tune.
#[test]
fn outturn_gate_inertia_level() {
    require_pack();
    let out = std::env::temp_dir().join("grid-cli-stability-tests-inertia-level.toml");
    let status = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["stability", "validate-inertia", "--base-dir", ".", "--out"])
        .arg(&out)
        .current_dir(repo_root())
        .status()
        .unwrap();
    assert!(status.success());
    let report = std::fs::read_to_string(&out).unwrap();
    let ratio: f64 = report_value(&report, "median_ratio").parse().unwrap();
    assert!(
        (0.75..=1.25).contains(&ratio),
        "NESO's inertia is {ratio:.2} times the model's at the median (gate 0.75 to 1.25)"
    );
}
