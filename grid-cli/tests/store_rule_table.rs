//! R3-C2, mark 1: no store rule the engine has both cycles daily and holds
//! energy back for a shortage, so a run that is not the recorded year shows
//! the three rules side by side. The table is on unless asked to be off.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

const NOT_THE_RECORDED_YEAR: &str = "scenarios/gb-2024-benign-battery.toml";
const THE_RECORDED_YEAR: &str = "scenarios/gb-2024-reference.toml";

fn run(scenario: &str, name: &str, extra: &[&str]) -> (Output, PathBuf) {
    let out_dir = std::env::temp_dir().join(format!(
        "grid-cli-store-table-{}-{name}",
        std::process::id()
    ));
    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["run", "--scenario", scenario, "--out"])
        .arg(&out_dir)
        .args(extra)
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    (output, out_dir)
}

fn summary(dir: &Path) -> toml::Table {
    std::fs::read_to_string(dir.join("summary.toml"))
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn a_run_that_is_not_the_recorded_year_shows_the_three_store_rules_side_by_side() {
    let (output, dir) = run(NOT_THE_RECORDED_YEAR, "on", &[]);
    let summary = summary(&dir);
    let table = summary["results"]["store_rules"].as_table().unwrap();
    assert_eq!(table["own_rule"].as_str(), Some("rule_based"));
    for rule in ["rule_based", "top_up", "cycling"] {
        let row = table[rule]
            .as_table()
            .unwrap_or_else(|| panic!("no {rule}"));
        for key in ["unserved_twh", "curtailment_twh", "store_output_twh"] {
            assert!(row[key].as_float().is_some(), "{rule} has no {key}");
        }
        assert_eq!(row["is_own_rule"].as_bool(), Some(rule == "rule_based"));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("store rules side by side"), "{text}");
    assert!(text.contains("rule_based (this scenario's rule)"), "{text}");
}

#[test]
fn the_switch_turns_the_table_off() {
    let (output, dir) = run(NOT_THE_RECORDED_YEAR, "off", &["--no-store-rule-table"]);
    assert!(summary(&dir)["results"].get("store_rules").is_none());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("store rules side by side"));
}

#[test]
fn the_recorded_year_carries_no_table() {
    let (_, dir) = run(THE_RECORDED_YEAR, "recorded", &[]);
    assert!(summary(&dir)["results"].get("store_rules").is_none());
}

#[test]
fn a_multi_zone_run_shows_the_table_too_with_every_zone_added_together() {
    let (output, dir) = run("scenarios/gb-2024-2zone.toml", "two-zone", &[]);
    let summary = summary(&dir);
    let table = summary["results"]["store_rules"].as_table().unwrap();
    assert_eq!(table["own_rule"].as_str(), Some("rule_based"));
    for rule in ["rule_based", "top_up", "cycling"] {
        assert!(table[rule]["unserved_twh"].as_float().is_some(), "{rule}");
    }
    assert!(String::from_utf8_lossy(&output.stdout).contains("store rules side by side"));
    let (_, off) = run(
        "scenarios/gb-2024-2zone.toml",
        "two-zone-off",
        &["--no-store-rule-table"],
    );
    assert!(self::summary(&off)["results"].get("store_rules").is_none());
}
