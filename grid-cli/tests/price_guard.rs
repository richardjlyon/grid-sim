//! F-07, F-08, F-09, F-26: no command reaches the unvalidated price and cost
//! arithmetic. That arithmetic is for the library's own tests.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_command_reaches_the_unvalidated_price_or_cost_arithmetic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    // The public copy has no game crate, so there is nothing there to reach
    // the names; here it is scanned when it exists.
    let crates = ["grid-cli", "grid-game"]; // snapshot-check: allow, skipped if absent
    for krate in crates {
        let src = root.join(krate).join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    assert!(files.len() > 5, "the scan found only {} files", files.len());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            !text.contains("_unvalidated"),
            "{} reaches an unvalidated price or cost function",
            file.display()
        );
    }
}
