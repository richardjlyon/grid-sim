//! F-10, mark 9: nothing on the branch still calls the average-availability
//! measure "the GB standard" (`reliability-with-breakdowns`).
//!
//! The old measure is hours short in one run with every plant at its
//! average availability. It is now called "three hours short a year, plant
//! at average availability". The name "the GB standard" belongs to the
//! measure with unit breakdowns.
//!
//! The search covers code, tests, pins, scenario files and current docs.
//! It leaves out the dated records, which keep the wording they were
//! written in:
//! - `docs/notes/publication-gate-results.md`: the dated gate record.
//! - `docs/notes/pin-changes.md`: the record of every pin move, old keys included.
//! - `docs/notes/independent-check.md`: a dated check by an outside reader.
//! - `openspec/changes/`: proposals, specs and tasks, dated by their status lines.
//! - this file, which has to spell out the old names to look for them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

const EXCEPTED: [&str; 5] = [
    "docs/notes/publication-gate-results.md",
    "docs/notes/pin-changes.md",
    "docs/notes/independent-check.md",
    "openspec/changes/",
    "grid-adequacy/tests/reliability_naming.rs",
];

const SKIPPED_DIRS: [&str; 6] = [
    "target",
    ".git",
    "packs",
    "private",
    "node_modules",
    "investigations",
];

const EXTENSIONS: [&str; 7] = ["rs", "toml", "md", "typ", "py", "sh", "txt"];

/// Spellings that only the old measure used. The new measure's names
/// must avoid them.
const OLD_NAMES: [&str; 3] = [
    "at_gb_standard",
    "meets_gb_standard",
    "gb_standard_hours_per_year",
];

/// Phrases that name a measure as "the GB standard". Allowed only where
/// the lines around them (four either side) say "counting unit breakdowns"
/// or "with breakdowns".
const PHRASES: [&str; 3] = [
    "at the gb standard",
    "at gb standard",
    "meets the gb standard",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !SKIPPED_DIRS.contains(&name.as_str()) {
                files(&path, out);
            }
        } else if path
            .extension()
            .is_some_and(|e| EXTENSIONS.contains(&e.to_string_lossy().as_ref()))
        {
            out.push(path);
        }
    }
}

/// The one-based numbers of the lines of `text` that use an old name, or
/// name a measure "the GB standard" without saying, within four lines either
/// side, "counting unit breakdowns" or "with breakdowns".
fn misuses(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let lower = line.to_lowercase();
        let old_name = OLD_NAMES.iter().any(|n| line.contains(n));
        let bare = PHRASES.iter().any(|p| lower.contains(p)) && {
            let from = i.saturating_sub(4);
            let to = (i + 5).min(lines.len());
            let near = lines[from..to].join(" ").to_lowercase();
            !(near.contains("counting unit breakdowns") || near.contains("with breakdowns"))
        };
        if old_name || bare {
            found.push(i + 1);
        }
    }
    found
}

#[test]
fn nothing_calls_the_average_availability_measure_the_gb_standard() {
    let root = root().canonicalize().unwrap();
    let mut all = Vec::new();
    files(&root, &mut all);
    assert!(all.len() > 100, "the search found only {} files", all.len());
    let mut found = Vec::new();
    for path in all {
        let rel = path
            .canonicalize()
            .unwrap()
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if EXCEPTED.iter().any(|e| rel.starts_with(e)) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for line_number in misuses(&text) {
            let line = text.lines().nth(line_number - 1).unwrap_or_default();
            found.push(format!("{rel}:{line_number}: {}", line.trim()));
        }
    }
    assert!(
        found.is_empty(),
        "{} places still call the average-availability measure the GB standard:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn the_matcher_flags_a_standard_that_ignores_breakdowns() {
    assert_eq!(
        misuses("Fleets at the GB standard, ignoring breakdowns, are smaller."),
        vec![1]
    );
    assert_eq!(
        misuses("at the GB standard (no breakdowns counted)"),
        vec![1]
    );
}

#[test]
fn the_matcher_passes_a_standard_that_counts_breakdowns() {
    assert!(misuses("at the GB standard, counting unit breakdowns").is_empty());
    assert!(misuses("at the GB standard, with breakdowns").is_empty());
    // The words may sit a few lines away, as in a table caption.
    assert!(misuses("a\nb\nat the GB standard\nc\nwith breakdowns").is_empty());
}

#[test]
fn the_matcher_flags_the_old_names_and_a_bare_standard() {
    assert_eq!(misuses("x\nlet at_gb_standard = 1;"), vec![2]);
    assert_eq!(misuses("meets the GB standard"), vec![1]);
    assert_eq!(
        misuses("a\n\n\n\n\n\n\n\n\n\nat the GB standard\n\n\n\n\n\n\n\n\nwith breakdowns"),
        vec![11]
    );
}
