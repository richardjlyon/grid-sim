//! R3-M11: a changed file under `data/reference/` is refused, as a changed
//! trace file is. Shown on `data/reference/heating-cop.toml` with the heated
//! 2010 run. The same run on the untouched files goes through.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "grid-cli-refmanifest-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A base directory that links to the repository's `data` folder, except
/// that `heating-cop.toml` is the text given.
fn mirror_with_cop(dir: &Path, cop_text: &str) {
    let data = dir.join("data");
    let reference = data.join("reference");
    std::fs::create_dir_all(&reference).unwrap();
    for entry in std::fs::read_dir(root().join("data")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "reference" {
            std::os::unix::fs::symlink(entry.path(), data.join(entry.file_name())).unwrap();
        }
    }
    for entry in std::fs::read_dir(root().join("data/reference")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "heating-cop.toml" {
            std::os::unix::fs::symlink(entry.path(), reference.join(entry.file_name())).unwrap();
        }
    }
    std::fs::write(reference.join("heating-cop.toml"), cop_text).unwrap();
}

fn run_heated_2010(base_dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "run",
            "--no-store-rule-table",
            "--scenario",
            "scenarios/xval-ccc-2050-2010.toml",
            "--base-dir",
            base_dir.to_str().unwrap(),
            "--out",
            base_dir.join("out").to_str().unwrap(),
        ])
        .current_dir(root())
        .output()
        .unwrap()
}

#[test]
fn a_run_on_the_untouched_reference_files_goes_through() {
    let dir = scratch("untouched");
    let text = std::fs::read_to_string(root().join("data/reference/heating-cop.toml")).unwrap();
    mirror_with_cop(&dir, &text);
    let output = run_heated_2010(&dir);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_run_with_one_number_changed_in_heating_cop_is_refused() {
    let dir = scratch("changed");
    let text = std::fs::read_to_string(root().join("data/reference/heating-cop.toml")).unwrap();
    let changed = text.replacen("cop_curve = [6.08", "cop_curve = [9.08", 1);
    assert_ne!(changed, text, "the COP line moved; fix this test");
    mirror_with_cop(&dir, &changed);
    let output = run_heated_2010(&dir);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_ne!(output.status.code(), Some(0), "the run went through");
    assert!(stderr.contains("heating-cop.toml"), "{stderr}");
    assert!(stderr.contains("does not match"), "{stderr}");
    assert!(
        stderr.contains("update-reference-manifest.sh"),
        "the refusal does not say how to change a file on purpose: {stderr}"
    );
    assert!(!dir.join("out").join("summary.toml").exists());
}
