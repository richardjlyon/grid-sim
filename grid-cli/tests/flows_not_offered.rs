//! R3-C3, mark 1: on a network with a loop, the rule that settles one border at
//! a time gives flows that change with the order the zones are listed in. So a
//! run on such a network prints no flow, no import and no constrained-wind
//! figure, says they are not offered, and names the limit. A network without
//! a loop is unchanged.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn run(scenario: &str, name: &str) -> (Output, PathBuf) {
    let out_dir = std::env::temp_dir().join(format!(
        "grid-cli-flows-offered-{}-{name}",
        std::process::id()
    ));
    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["run", "--scenario", scenario, "--out"])
        .arg(&out_dir)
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

#[test]
fn the_eight_zone_run_offers_no_flow_import_or_constrained_wind_figure() {
    let (output, dir) = run("scenarios/gb-2024-8zone.toml", "eight");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("not offered"), "{stdout}");
    assert!(stdout.contains("loop"), "{stdout}");
    assert!(stdout.contains("10-limits.md"), "{stdout}");
    for line in stdout.lines() {
        assert!(
            !line.trim_start().starts_with("link "),
            "stdout still carries a link line: {line}"
        );
        if line.contains("TWh") {
            for word in ["net imports", "net into", "unserved", "curtail"] {
                assert!(!line.contains(word), "stdout still carries {word}: {line}");
            }
        }
    }

    let text = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    let summary: toml::Table = text.parse().unwrap();
    let flows = summary["results"]["flows"].as_table().unwrap();
    assert_eq!(flows["offered"].as_bool(), Some(false));
    assert!(flows["reason"].as_str().unwrap().contains("loop"));
    for key in [
        "net_home_twh",
        "net_imports_twh",
        "curtailment_twh",
        "unserved_twh",
        "curtailment_twh_by_import_rule",
        "link_flows",
    ] {
        assert!(!text.contains(key), "the summary still carries {key}");
    }
    for file in ["links.csv", "links.parquet"] {
        assert!(!dir.join(file).exists(), "{file} was written");
    }
    // No store-rule table either: its curtailment column would be the
    // constrained-wind figure that is not offered.
    assert!(!text.contains("store_rules"));
}

#[test]
fn a_network_without_a_loop_still_prints_its_flows() {
    let (output, dir) = run("scenarios/gb-2024-2zone.toml", "two");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("net into"), "{stdout}");
    let text = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    assert!(text.contains("net_home_twh"));
    assert!(!text.contains("[results.flows]"));
    assert!(dir.join("links.csv").exists());
}
