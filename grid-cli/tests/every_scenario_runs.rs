//! M-14: every committed scenario file runs from the command line, and
//! what it writes is readable TOML. `ccc-cb7-bp-2050` used to exit 2 with
//! no output at all, although its dispatch had succeeded: it has unserved
//! energy and no fuel-priced plant, so only its *prices* are undefined.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn run_scenario(scenario: &Path) -> Result<(PathBuf, toml::Table), String> {
    let name = scenario.file_stem().unwrap().to_str().unwrap();
    let out_dir =
        std::env::temp_dir().join(format!("grid-cli-every-{}-{name}", std::process::id()));
    let out = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["run", "--no-store-rule-table", "--scenario"])
        .arg(scenario)
        .arg("--out")
        .arg(&out_dir)
        .current_dir(repo_root())
        .output()
        .unwrap();
    if out.status.code() != Some(0) {
        return Err(format!(
            "{name}: exit {:?}: {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = std::fs::read_to_string(out_dir.join("summary.toml")).unwrap();
    let summary = text
        .parse::<toml::Table>()
        .map_err(|e| format!("{name}: summary.toml is not TOML: {e}"))?;
    Ok((out_dir, summary))
}

#[test]
fn every_committed_scenario_runs_from_the_command_line() {
    let mut scenarios: Vec<PathBuf> = std::fs::read_dir(repo_root().join("scenarios"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    scenarios.sort();
    assert!(scenarios.len() >= 20, "found {}", scenarios.len());

    // Four at a time: the forty-year runs take a few seconds each.
    let queue = Mutex::new(scenarios);
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some(scenario) = queue.lock().unwrap().pop() else {
                        break;
                    };
                    match run_scenario(&scenario) {
                        // These write hundreds of megabytes between them.
                        Ok((dir, _)) => std::fs::remove_dir_all(dir).unwrap(),
                        Err(message) => failures.lock().unwrap().push(message),
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Dispatch results are written; the absence of prices is stated.
#[test]
fn a_run_that_cannot_be_priced_says_so() {
    let (dir, summary) = run_scenario(&repo_root().join("scenarios/ccc-cb7-bp-2050.toml")).unwrap();
    assert!(dir.join("dispatch.csv").exists());
    assert!(!dir.join("prices.csv").exists());
    let results = summary["results"].as_table().unwrap();
    assert!(results["unserved_twh"].as_float().unwrap() > 0.0);
    let reason = results["pricing"]["skipped"].as_str().unwrap();
    assert!(
        reason.contains("no check against outturn exists for this file"),
        "{reason}"
    );
}

/// F-07, F-08, F-09, F-26 (mark 3): no output of a pathway run carries a
/// price or a cost, in the summary or in any file written.
#[test]
fn a_pathway_run_carries_no_price_or_cost() {
    let (dir, summary) = run_scenario(&repo_root().join("scenarios/ccc-cb7-bp-2050.toml")).unwrap();
    fn keys(table: &toml::Table, out: &mut Vec<String>) {
        for (key, value) in table {
            // These tables list the files the run read, whatever their names.
            if ["data_files", "reference_files", "input_manifests"].contains(&key.as_str()) {
                continue;
            }
            out.push(key.clone());
            if let Some(inner) = value.as_table() {
                keys(inner, out);
            }
        }
    }
    let mut all = Vec::new();
    keys(&summary, &mut all);
    for key in &all {
        for word in ["price", "smp", "capture", "cost", "revenue", "gbp"] {
            // The one allowed key is the statement that none was offered.
            if key == "pricing" || key == "skipped" {
                continue;
            }
            assert!(
                !key.contains(word),
                "summary key {key:?} carries a price or cost"
            );
        }
    }
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        for word in ["price", "smp", "capture", "cost", "revenue"] {
            assert!(
                !name.contains(word),
                "output file {name} carries a price or cost"
            );
        }
    }
    let csv = std::fs::read_to_string(dir.join("dispatch.csv")).unwrap();
    let header = csv.lines().find(|l| !l.starts_with('#')).unwrap();
    for word in ["price", "smp", "cost", "gbp"] {
        assert!(
            !header.contains(word),
            "dispatch.csv column carries a price: {header}"
        );
    }
}
