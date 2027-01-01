//! F-39: three meanings of "no unserved energy", each defined once, with
//! its reason; and a store size shown only as precisely as the search.
//!
//! The three thresholds live in `grid_adequacy::thresholds`. No other
//! file in `grid-adequacy/src` may carry a literal for them (checked by
//! reading the source tree: a structural test, because a literal that
//! has been copied somewhere else cannot be seen from the outside).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use grid_adequacy::solve::{SolveOptions, effective_tolerance, round_to_search_tolerance};
use grid_adequacy::thresholds::{BACKUP_SEARCH_ZERO_LOSS, HALF_HOUR_SHORT, STORE_SEARCH_UNSERVED};
use grid_core::units::Energy;

fn src_files() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

/// Code lines only: comment lines (`//`, `///`, `//!`) are dropped.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with("//"))
}

#[test]
fn the_three_thresholds_keep_their_old_values() {
    assert_eq!(STORE_SEARCH_UNSERVED.as_gigawatt_hours(), 1e-9);
    assert_eq!(HALF_HOUR_SHORT.as_gigawatts(), 1e-6);
    assert_eq!(BACKUP_SEARCH_ZERO_LOSS.as_gigawatt_hours(), 0.5);
}

#[test]
fn no_other_source_file_holds_a_literal_for_them() {
    let patterns = [
        "unserved.as_gigawatt_hours() <= 1e-9",
        "gigawatts(1e-6)",
        "gigawatt_hours(0.5)",
        "gigawatt_hours(1e-9)",
    ];
    for (name, text) in src_files() {
        if name == "thresholds.rs" {
            continue;
        }
        for line in code_lines(&text) {
            for pattern in patterns {
                assert!(
                    !line.contains(pattern),
                    "{name} holds a threshold literal ({pattern}): {line}"
                );
            }
        }
    }
}

#[test]
fn each_threshold_is_documented_with_its_reason() {
    let (_, text) = src_files()
        .into_iter()
        .find(|(n, _)| n == "thresholds.rs")
        .expect("thresholds.rs exists");
    for name in [
        "STORE_SEARCH_UNSERVED",
        "HALF_HOUR_SHORT",
        "BACKUP_SEARCH_ZERO_LOSS",
    ] {
        let lines: Vec<&str> = text.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.contains(&format!("pub const {name}")))
            .unwrap_or_else(|| panic!("{name} is not defined in thresholds.rs"));
        let doc: Vec<&&str> = lines[..at]
            .iter()
            .rev()
            .take_while(|l| l.trim_start().starts_with("///"))
            .collect();
        assert!(
            doc.len() >= 3 && doc.iter().any(|l| l.contains("Why")),
            "{name} needs a doc comment of its own saying why it differs"
        );
    }
}

#[test]
fn a_store_size_is_rounded_up_to_the_step_the_search_resolves() {
    let options = SolveOptions::default();
    // Small store: the 0.1 GWh floor binds, so tenths of a GWh.
    let small = Energy::gigawatt_hours(20.3456);
    assert_eq!(
        effective_tolerance(small, &options).as_gigawatt_hours(),
        0.1
    );
    assert_eq!(
        round_to_search_tolerance(small, &options).as_gigawatt_hours(),
        20.4
    );
    // Large store: 0.1% of 45,123.456 is 45.1 GWh, so tens of GWh.
    let large = Energy::gigawatt_hours(45_123.456);
    assert!((effective_tolerance(large, &options).as_gigawatt_hours() - 45.123_456).abs() < 1e-9);
    assert_eq!(
        round_to_search_tolerance(large, &options).as_gigawatt_hours(),
        45_130.0
    );
    // Never rounds down: the figure shown is still a feasible size.
    let exact = Energy::gigawatt_hours(20.4);
    assert_eq!(
        round_to_search_tolerance(exact, &options).as_gigawatt_hours(),
        20.4
    );
}
