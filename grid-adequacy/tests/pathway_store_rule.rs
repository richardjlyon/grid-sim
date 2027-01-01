//! R3-C2, mark 2: the three Clean Power 2030 files name `cycling` as their own
//! store rule, the rule the published wind-thrown-away figures already use.
//! Under `rule_based` their batteries never move, so a figure quoted from the
//! file's own rule would be the idle-store figure by accident.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_core::scenario::{DispatchPolicyKind, Scenario};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
fn the_clean_power_2030_files_are_found() {
    assert_eq!(cp2030_files().len(), 3);
}

fn cp2030_files() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root().join("scenarios"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("cp2030-") && n.ends_with(".toml"))
        })
        .collect();
    found.sort();
    found
}

#[test]
fn every_clean_power_2030_file_names_cycling_as_its_own_store_rule() {
    let mut wrong = Vec::new();
    for path in cp2030_files() {
        let scenario = Scenario::load(&path).unwrap();
        if scenario.dispatch.policy != DispatchPolicyKind::Cycling {
            wrong.push(format!(
                "{}: {}",
                path.file_name().unwrap().to_string_lossy(),
                scenario.dispatch.policy.as_str()
            ));
        }
    }
    assert!(wrong.is_empty(), "not cycling: {wrong:#?}");
}
