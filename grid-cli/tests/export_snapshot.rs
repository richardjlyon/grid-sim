//! F-34: a public copy of the repository is whole. The export checks itself:
//! every relative link in the exported README resolves, and the Clean Power
//! 2030 study's expected files are where its test reads them. Nothing here
//! publishes anything: every export goes to a temporary folder.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grid-export-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn check(dir: &Path) -> Output {
    check_with_excluded(dir, &[])
}

fn check_with_excluded(dir: &Path, excluded: &[&str]) -> Output {
    Command::new("bash")
        .arg(root().join("scripts/check-public-snapshot.sh"))
        .arg(dir)
        .args(excluded)
        .output()
        .unwrap()
}

const EXPECTED: [&str; 2] = [
    "investigations/cp2030-constraint-40y/expected/annual_constrained_energy.csv",
    "investigations/cp2030-constraint-40y/expected/annual_binding_hours.csv",
];

/// A tiny snapshot: a README, one linked file, the study's test and files.
fn tiny_snapshot(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::write(
        dir.join("README.md"),
        "See [the map](docs/map.md) and [web](https://example.org/x).\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("docs/map.md"), "map\n").unwrap();
    std::fs::create_dir_all(dir.join("grid-adequacy/tests")).unwrap();
    std::fs::write(
        dir.join("grid-adequacy/tests/acceptance_cp2030_constraint.rs"),
        format!(
            "const A: &str = \"{}\";\nconst B: &str = \"{}\";\n",
            EXPECTED[0], EXPECTED[1]
        ),
    )
    .unwrap();
    for file in EXPECTED {
        std::fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
        std::fs::write(dir.join(file), "x\n").unwrap();
    }
    dir
}

#[test]
fn a_whole_snapshot_passes_the_check() {
    let dir = tiny_snapshot("whole");
    let out = check(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_readme_link_that_does_not_resolve_fails_the_check_and_is_named() {
    let dir = tiny_snapshot("badlink");
    std::fs::write(
        dir.join("README.md"),
        "See [cite](CITATION.cff) and [map](docs/map.md).\n",
    )
    .unwrap();
    let out = check(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("CITATION.cff"), "{err}");
}

#[test]
fn a_missing_expected_file_of_the_cp2030_study_fails_the_check_and_is_named() {
    let dir = tiny_snapshot("noexpected");
    std::fs::remove_file(dir.join(EXPECTED[1])).unwrap();
    let out = check(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("annual_binding_hours.csv"), "{err}");
}

/// F-34, second pass: a snapshot must not hold a test that runs a file the
/// export leaves out. The check names the file and the line.
#[test]
fn a_test_that_runs_a_path_the_export_leaves_out_fails_the_check_and_is_named() {
    let dir = tiny_snapshot("dependsonexcluded");
    std::fs::write(
        dir.join("grid-adequacy/tests/runs_private_tool.rs"),
        "// scripts/private-tool.sh in a comment is fine\nfn t() {\n    run(\"scripts/private-tool.sh\");\n}\n",
    )
    .unwrap();
    let excluded = ["scripts/private-tool.sh"];
    let out = check_with_excluded(&dir, &excluded);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("runs_private_tool.rs:3"), "{err}");
    assert!(!err.contains("runs_private_tool.rs:1:"), "{err}");
    // And the same snapshot passes when that path is not excluded.
    assert!(check(&dir).status.success());
}

/// The real export of this branch's head, to a temporary folder: it passes
/// its own check, and carries the source commit for builds with no Git.
#[test]
fn the_export_of_this_branch_passes_its_own_check_and_writes_the_engine_version() {
    let dir = scratch("real");
    let out_dir = dir.join("out");
    let output = Command::new("bash")
        .arg(root().join("scripts/export-public-snapshot.sh"))
        .args(["HEAD"])
        .arg(&out_dir)
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root())
        .output()
        .unwrap();
    let head = String::from_utf8(head.stdout).unwrap();
    let written = std::fs::read_to_string(out_dir.join("ENGINE_VERSION")).unwrap();
    assert_eq!(written.trim(), head.trim());
    for file in EXPECTED {
        assert!(out_dir.join(file).exists(), "{file} is not in the export");
    }
}

/// The fourth blind review's reviewer has one job: break a published claim.
/// The export must carry what that needs: both lists, both pages, and a
/// short guide to running one claim with a changed setting.
#[test]
fn the_export_carries_the_claims_lists_the_two_pages_and_the_guide_to_running_a_claim() {
    let dir = scratch("claims");
    let out_dir = dir.join("out");
    let output = Command::new("bash")
        .arg(root().join("scripts/export-public-snapshot.sh"))
        .args(["HEAD"])
        .arg(&out_dir)
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for file in [
        "claims/claims.toml",
        "claims/challenges.toml",
        "claims/README.md",
        "docs/10-limits.md",
        "docs/11-claims.md",
    ] {
        assert!(out_dir.join(file).exists(), "{file} is not in the export");
    }
    let guide = std::fs::read_to_string(out_dir.join("claims/README.md")).unwrap();
    assert!(
        guide.contains("## Running a claim yourself"),
        "claims/README.md has no section 'Running a claim yourself'"
    );
}
