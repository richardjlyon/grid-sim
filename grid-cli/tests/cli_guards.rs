//! Small command-line guards from the December 2026 hostile review:
//! m-11 (export names and ratios), m-12 (the emissions label) and N-04
//! (an endless sweep).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grid-cli-guards-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn grid_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap()
}

/// m-11: a store of zero power exported `max_hours = inf`, and two stores
/// of one kind exported the same name, which PyPSA silently merges.
#[test]
fn exported_stores_have_distinct_names_and_finite_hours() {
    let dir = scratch("export");
    let text =
        std::fs::read_to_string(repo_root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let store = |power: &str, order: u32| {
        format!(
            "[[zones.storage]]\nkind = \"battery\"\npower_gw = {power}\nenergy_gwh = 1.0\n\
             round_trip_efficiency = 0.9\ndispatch_order = {order}\n\n"
        )
    };
    let extra = store("0.0", 8) + &store("1.0", 9);
    let at = text.find("\n[[zones.storage]]\n").unwrap();
    let path = dir.join("stores.toml");
    std::fs::write(&path, format!("{}\n{extra}{}", &text[..at], &text[at..])).unwrap();
    let out_dir = dir.join("out");
    let out = grid_cli(&[
        "export",
        "pypsa",
        "--scenario",
        path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let csv = std::fs::read_to_string(out_dir.join("storage_units.csv")).unwrap();
    let names: Vec<&str> = csv
        .lines()
        .skip(1)
        .map(|row| row.split(',').next().unwrap())
        .collect();
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), names.len(), "duplicate names: {names:?}");
    assert!(!csv.contains("inf") && !csv.contains("NaN"), "{csv}");
}

/// m-12: the total covers only plant with a committed emission factor, so
/// the line says which, and the summary carries the same scope.
#[test]
fn the_emissions_total_names_what_it_covers() {
    let dir = scratch("emissions");
    let out = grid_cli(&[
        "run",
        "--no-store-rule-table",
        "--scenario",
        "scenarios/gb-2024-reference.toml",
        "--out",
        dir.to_str().unwrap(),
    ]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.lines().find(|l| l.contains("MtCO2e")).unwrap();
    assert!(line.contains("coal+ccgt+ocgt only"), "{line}");
    let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    let summary: toml::Table = summary.parse().unwrap();
    let scope = summary["results"]["pricing"]["emissions_scope"]
        .as_str()
        .unwrap();
    assert!(scope.contains("coal+ccgt+ocgt only"), "{scope}");
    // F-35 mark 2: what is in it and what is not.
    assert!(scope.contains("imports"), "{scope}");
    assert!(scope.contains("biomass"), "{scope}");
    assert!(scope.contains("biogenic"), "{scope}");
    assert!(scope.contains("other"), "{scope}");
}

/// N-04: `--max-gw inf` turned into an endless list of capacities.
#[test]
fn an_unbounded_sweep_is_refused_at_once() {
    for (flag, value) in [("--max-gw", "inf"), ("--step-gw", "1e-9")] {
        let mut args = vec![
            "sweep",
            "wind-capacity",
            "--scenario",
            "scenarios/gb-2024-reference.toml",
            "--out",
        ];
        let dir = scratch("sweep");
        let dir = dir.to_str().unwrap();
        args.extend([dir, "--min-gw", "25"]);
        for (f, v) in [("--max-gw", "80"), ("--step-gw", "5")] {
            args.extend([f, if f == flag { value } else { v }]);
        }
        let mut child = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
            .args(&args)
            .current_dir(repo_root())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break Some(status);
            }
            if started.elapsed() > Duration::from_secs(5) {
                child.kill().unwrap();
                child.wait().unwrap();
                break None;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(
            status.and_then(|s| s.code()),
            Some(2),
            "{flag} {value} must be refused within 5 s"
        );
    }
}

/// `describe` reads the same file `run` does, so it refuses what `run`
/// refuses. It used to print "NaN GW installed" for a scenario that fails
/// validation (second blind review, F-30).
#[test]
fn describe_refuses_a_scenario_that_fails_validation() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let text = std::fs::read_to_string(root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let broken = format!("{text}\n[solver]\nmode = \"banana\"\n");
    let dir = std::env::temp_dir().join("grid-cli-describe-guard");
    std::fs::create_dir_all(&dir).unwrap();
    let scenario = dir.join("scenario.toml");
    std::fs::write(&scenario, broken).unwrap();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["describe", "--scenario", scenario.to_str().unwrap()])
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(0), "describe accepted it");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("banana"), "stderr was: {stderr}");
}

/// `storage-cycling`: a run under the `cycling` store policy says in its
/// summary that its own unserved energy is not an adequacy figure, and
/// still reports the shortfall under the two adequacy rules.
#[test]
fn a_cycling_run_says_its_unserved_energy_is_not_an_adequacy_figure() {
    let dir = scratch("cycling");
    let text =
        std::fs::read_to_string(repo_root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let cycled = text.replacen("policy = \"rule_based\"", "policy = \"cycling\"", 1);
    assert_ne!(cycled, text);
    let scenario = dir.join("scenario.toml");
    std::fs::write(&scenario, cycled).unwrap();
    let out = grid_cli(&[
        "run",
        "--no-store-rule-table",
        "--scenario",
        scenario.to_str().unwrap(),
        "--base-dir",
        repo_root().to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    let summary: toml::Table = summary.parse().unwrap();
    let shortfall = summary["results"]["shortfall"].as_table().unwrap();
    assert_eq!(shortfall["run_policy"].as_str(), Some("cycling"));
    let note = shortfall["run_policy_note"].as_str().unwrap();
    assert!(note.contains("not an adequacy figure"), "{note}");
    assert!(shortfall.contains_key("surplus_only"));
    assert!(shortfall.contains_key("top_up"));
}

/// `border-optimiser`, requirement "The old rules say they are
/// order-dependent": a multi-zone run that is not settled jointly says in
/// its summary that its flows depend on the order or names of its zones.
/// A run under `joint` carries no such note.
#[test]
fn a_run_under_an_old_border_rule_says_its_flows_depend_on_zone_order() {
    let text = std::fs::read_to_string(repo_root().join("scenarios/gb-2024-3zone.toml")).unwrap();
    for (case, rule, noted) in [("old", "scarcity", true), ("joint", "joint", false)] {
        let dir = scratch(&format!("border-rule-{case}"));
        let mut scenario: toml::Table = text.parse().unwrap();
        scenario["dispatch"]
            .as_table_mut()
            .unwrap()
            .insert("flow_signal".into(), rule.into());
        let path = dir.join("scenario.toml");
        std::fs::write(&path, toml::to_string(&scenario).unwrap()).unwrap();
        let out = grid_cli(&[
            "run",
            "--no-store-rule-table",
            "--scenario",
            path.to_str().unwrap(),
            "--base-dir",
            repo_root().to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
        let summary: toml::Table = summary.parse().unwrap();
        let flows = summary["results"]["link_flows"].as_table().unwrap();
        assert_eq!(flows["flow_rule"].as_str(), Some(rule));
        let note = flows.get("flow_rule_note").and_then(|n| n.as_str());
        assert_eq!(note.is_some(), noted, "{case}: {note:?}");
        if let Some(note) = note {
            assert!(note.contains("order"), "{note}");
        }
    }
}

/// F-32: a capacity-factor file named as the demand trace used to load
/// with exit code 0 (its 0-to-1 fractions read as megawatts). The file
/// declares its own value column (`cf`, or `wind_cf` in the old pack), so
/// the run is refused on that declaration: exit code 2, the file and the
/// reason named.
#[test]
fn a_capacity_factor_file_named_as_demand_is_refused_with_exit_code_two() {
    let dir = scratch("cf-as-demand");
    let text =
        std::fs::read_to_string(repo_root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let wrong = "data/packs/2024/processed/gb_onshore_cf_2024.parquet";
    let broken = text
        .replacen(
            "base_profile = \"data/packs/2024/processed/demand_2024.parquet\"",
            &format!("base_profile = \"{wrong}\""),
            1,
        )
        .replacen("column = \"underlying_demand\"", "column = \"cf\"", 1);
    assert_ne!(broken, text);
    let scenario = dir.join("cf-as-demand.toml");
    std::fs::write(&scenario, broken).unwrap();

    let out = grid_cli(&[
        "run",
        "--no-store-rule-table",
        "--scenario",
        scenario.to_str().unwrap(),
        "--out",
        dir.join("out").to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(stderr.contains("gb_onshore_cf_2024.parquet"), "{stderr}");
    assert!(stderr.contains("capacity-factor"), "{stderr}");
    assert!(stderr.contains("demand"), "{stderr}");
}
