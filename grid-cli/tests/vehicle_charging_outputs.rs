//! `vehicle-charging-sweep`: what `grid-cli run` says about vehicle
//! charging in `summary.toml`. A run names the pattern each segment
//! follows and its source, marks a test shape as one, and states a
//! managed share as a limit case, not a forecast.
//!
//! Requires the data packs of `scenarios/xval-ccc-2050-2010.toml`; fails
//! loudly if absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::Command;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Run the Committee's 2010-weather file with its vehicle block edited by
/// `edit`, and return the `[results.vehicle_charging]` part of the summary.
fn vehicle_section(name: &str, edit: impl Fn(&str) -> String) -> toml::Value {
    let out_dir = std::env::temp_dir()
        .join("grid-cli-vehicle-charging-tests")
        .join(name);
    if out_dir.exists() {
        std::fs::remove_dir_all(&out_dir).unwrap();
    }
    std::fs::create_dir_all(&out_dir).unwrap();
    let text =
        std::fs::read_to_string(repo_root().join("scenarios/xval-ccc-2050-2010.toml")).unwrap();
    let edited = edit(&text);
    assert_ne!(edited, text, "the edit did not find its place in the file");
    let scenario = out_dir.join("scenario.toml");
    std::fs::write(&scenario, edited).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "run",
            "--no-store-rule-table",
            "--scenario",
            scenario.to_str().unwrap(),
            "--base-dir",
            repo_root().to_str().unwrap(),
            "--out",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let summary: toml::Value =
        toml::from_str(&std::fs::read_to_string(out_dir.join("summary.toml")).unwrap()).unwrap();
    summary["results"]["vehicle_charging"].clone()
}

const SEGMENT: &str = "[[zones.demand.ev.segments]]\nshare = 1.0\n";

/// "Outputs call it a limit", and a flat segment is labelled a test shape.
#[test]
fn a_run_states_the_managed_share_as_a_limit_and_marks_a_test_shape() {
    let section = vehicle_section("managed-and-flat", |text| {
        text.replace(
            "[zones.demand.ev]\n",
            "[zones.demand.ev]\nmanaged_share = 0.5\n",
        )
        .replace(
            SEGMENT,
            "[[zones.demand.ev.segments]]\nshare = 0.25\nprofile = \"flat\"\n\n\
             [[zones.demand.ev.segments]]\nshare = 0.75\n",
        )
    });
    assert_eq!(section["managed_share"].as_float(), Some(0.5));
    let note = section["managed_share_note"].as_str().unwrap();
    assert!(note.contains("limit case, not a forecast"), "{note}");

    // Segment shares are of ALL vehicle energy: the unmanaged half, split
    // a quarter flat and three-quarters on the measured home pattern.
    let segments = section["segments"].as_array().unwrap();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0]["profile"].as_str(), Some("flat"));
    assert_eq!(segments[0]["test_shape"].as_bool(), Some(true));
    assert!((segments[0]["share"].as_float().unwrap() - 0.125).abs() < 1e-12);
    assert!(segments[0].get("source").is_none());
    assert_eq!(segments[1]["profile"].as_str(), Some("published"));
    assert_eq!(segments[1]["test_shape"].as_bool(), Some(false));
    assert!((segments[1]["share"].as_float().unwrap() - 0.375).abs() < 1e-12);
    let source = segments[1]["source"].as_str().unwrap();
    assert!(source.contains("Department for Transport"), "{source}");
}

/// With nothing managed the summary says so and carries no limit-case note.
#[test]
fn an_unmanaged_run_names_its_pattern_and_source_only() {
    let section = vehicle_section("unmanaged", |text| {
        text.replace(SEGMENT, "[[zones.demand.ev.segments]]\nshare = 1.00\n")
    });
    assert_eq!(section["managed_share"].as_float(), Some(0.0));
    assert!(section.get("managed_share_note").is_none());
    let segments = section["segments"].as_array().unwrap();
    assert_eq!(segments.len(), 1);
    assert!(segments[0].get("pattern").is_none(), "no pattern was named");
    let source = segments[0]["source"].as_str().unwrap();
    assert!(source.contains("Department for Transport"), "{source}");
}
