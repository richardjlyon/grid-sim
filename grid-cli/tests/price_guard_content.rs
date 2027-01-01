//! R3-M10: the price guard knows a scenario by its content, and its list is
//! built into the program. A copy of the 2024 file with one capacity changed
//! and the name kept is refused a price, and a list placed in `--base-dir`
//! changes nothing. The untouched file is still given its price.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "grid-cli-price-content-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A base directory that links to every file of the repository's `data`
/// folder except the price list, which is written fresh by the caller.
fn mirror_base_dir(dir: &Path, list_text: &str) {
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
        if entry.file_name() != "price-checked-scenarios.toml" {
            std::os::unix::fs::symlink(entry.path(), reference.join(entry.file_name())).unwrap();
        }
    }
    std::fs::write(reference.join("price-checked-scenarios.toml"), list_text).unwrap();
}

fn run(scenario: &Path, base_dir: &Path, out: &Path) -> (Output, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "run",
            "--no-store-rule-table",
            "--scenario",
            scenario.to_str().unwrap(),
            "--base-dir",
            base_dir.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .current_dir(root())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output, text)
}

fn edited_copy(dir: &Path) -> PathBuf {
    let text = std::fs::read_to_string(root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let edited = text.replacen("capacity_gw = 14.7", "capacity_gw = 15.7", 1);
    assert_ne!(edited, text, "the capacity line moved; fix this test");
    let path = dir.join("edited.toml");
    std::fs::write(&path, edited).unwrap();
    path
}

#[test]
fn an_edited_copy_with_the_name_kept_is_refused_a_price_and_a_placed_list_changes_nothing() {
    let dir = scratch("edited");
    // A list in the base directory that names the edited copy's own digest.
    let edited = edited_copy(&dir);
    let digest = grid_core::scenario::Scenario::load(&edited)
        .unwrap()
        .content_sha256()
        .unwrap();
    let placed = format!(
        "schema = \"price-checked-scenarios-v1\"\n\n[[scenario]]\nname = \"GB-2024-reference\"\n\
         content_sha256 = \"{digest}\"\ncheck = \"x\"\nwhat_it_checks = \"x\"\n"
    );
    mirror_base_dir(&dir, &placed);
    let (output, text) = run(&edited, &dir, &dir.join("out"));
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        text.contains("no prices, captures or emissions were computed"),
        "{text}"
    );
    assert!(!text.contains("mean SMP"), "{text}");
}

#[test]
fn the_untouched_2024_file_is_still_given_its_price() {
    let dir = scratch("untouched");
    // The list in the base directory is empty: the built-in list is what counts.
    mirror_base_dir(
        &dir,
        "schema = \"price-checked-scenarios-v1\"\nscenario = []\n",
    );
    let (output, text) = run(
        &root().join("scenarios/gb-2024-reference.toml"),
        &dir,
        &dir.join("out"),
    );
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("mean SMP"), "{text}");
}
