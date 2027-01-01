//! The citation files describe the 2024 checks in the README's own words
//! (third blind review, R3-M4): closure checks, yearly gas misses by up to
//! 10%, nothing fitted. Neither file may say "validated".

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn neither_citation_file_says_validated() {
    for file in [".zenodo.json", "CITATION.cff"] {
        let text = read(file).to_lowercase();
        assert!(!text.contains("validated"), "{file} says \"validated\"");
    }
}

#[test]
fn the_citation_files_describe_the_2024_checks_in_the_readmes_words() {
    for file in [".zenodo.json", "CITATION.cff"] {
        // Line breaks inside the text do not matter.
        let text = read(file).split_whitespace().collect::<Vec<_>>().join(" ");
        for needle in [
            "closure checks",
            "yearly gas",
            "up to 10%",
            "nothing fitted",
        ] {
            assert!(text.contains(needle), "{file} does not say \"{needle}\"");
        }
    }
}
