//! R3-C1: a study page quotes only what the model still gives, or says at the
//! top that it is withdrawn.
//!
//! - Every headline figure of a corrected page is in a table under
//!   "What the model gives", each row naming where it comes from: a pinned
//!   value (`pin KEY`), a statistic of a file in the folder's `expected/`
//!   (`csv FILE COLUMN STAT [where K=V]`), or a share of pinned values
//!   (`share A B C`, meaning (A - B) / (A - C) as a percentage). The test
//!   works the figure out and finds it equal, at the precision printed.
//! - Outside that table a page carries no figure at all.
//! - A withdrawn page says so in its first lines and carries no figure.
//! - Each `SHA256SUMS` matches the files beside it.
//!
//! Not covered, and left alone because Report No. 5 reads them:
//! `investigations/geothermal-depth-continuum` and
//! `investigations/three-heating-routes`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use grid_core::integrity::sha256_hex;

const FOLDERS: [&str; 3] = [
    "cp2030-constraint-40y",
    "cfd-wind-cannibalisation",
    "net-zero-hydrogen-backup",
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn folder(name: &str) -> PathBuf {
    root().join("investigations").join(name)
}

fn page(name: &str) -> String {
    std::fs::read_to_string(folder(name).join("README.md")).unwrap()
}

fn is_withdrawn(text: &str) -> bool {
    text.lines().take(12).any(|l| l.contains("Withdrawn"))
}

fn pins() -> BTreeMap<String, f64> {
    let text = std::fs::read_to_string(root().join("grid-adequacy/tests/pins.toml")).unwrap();
    let table: BTreeMap<String, toml::Value> = toml::from_str(&text).unwrap();
    table
        .into_iter()
        .filter_map(|(k, v)| v.as_float().map(|f| (k, f)))
        .collect()
}

/// Rows of a CSV as header-name -> text, skipping `#` comment lines.
fn csv_rows(path: &Path) -> Vec<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            header
                .iter()
                .zip(l.split(','))
                .map(|(h, v)| ((*h).to_owned(), v.to_owned()))
                .collect()
        })
        .collect()
}

/// Work a figure out from its source text. Panics, naming the row, if it
/// cannot.
fn worked_out(source: &str, name: &str, pins: &BTreeMap<String, f64>) -> f64 {
    let words: Vec<&str> = source.split_whitespace().collect();
    let pin = |key: &str| {
        *pins
            .get(key)
            .unwrap_or_else(|| panic!("{name}: no pin named {key}"))
    };
    match words.as_slice() {
        ["pin", key] => pin(key),
        ["pin", key, divisor] => pin(key) / divisor.trim_start_matches('/').parse::<f64>().unwrap(),
        ["share", a, b, c] => 100.0 * (pin(a) - pin(b)) / (pin(a) - pin(c)),
        ["csv", file, column, stat, rest @ ..] => {
            let mut rows = csv_rows(&folder(name).join("expected").join(file));
            if let ["where", condition] = rest {
                let (k, v) = condition.split_once('=').unwrap();
                rows.retain(|r| r.get(k).is_some_and(|x| x == v));
            }
            let mut values: Vec<f64> = rows
                .iter()
                .map(|r| r[*column].parse::<f64>().unwrap())
                .collect();
            assert!(!values.is_empty(), "{name}: no rows for {source}");
            values.sort_by(f64::total_cmp);
            let n = values.len();
            match *stat {
                "min" => values[0],
                "max" => values[n - 1],
                "mean" => values.iter().sum::<f64>() / n as f64,
                "sum" => values.iter().sum(),
                "median" => {
                    if n.is_multiple_of(2) {
                        (values[n / 2 - 1] + values[n / 2]) / 2.0
                    } else {
                        values[n / 2]
                    }
                }
                other => panic!("{name}: unknown statistic {other}"),
            }
        }
        _ => panic!("{name}: cannot read the source {source:?}"),
    }
}

/// The first number in a table cell, as printed (commas removed).
fn printed_number(cell: &str) -> String {
    let cleaned: String = cell.chars().filter(|c| *c != ',').collect();
    let mut number = String::new();
    for c in cleaned.chars() {
        if c.is_ascii_digit() || (c == '.' && !number.is_empty()) {
            number.push(c);
        } else if !number.is_empty() {
            break;
        }
    }
    assert!(!number.is_empty(), "no number in {cell:?}");
    number
}

/// The lines of the headline table's data rows.
fn headline_rows(text: &str) -> Vec<Vec<String>> {
    let mut inside = false;
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line.starts_with("## What the model gives");
            continue;
        }
        if inside && line.starts_with('|') {
            let cells: Vec<String> = line
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_owned())
                .collect();
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
            {
                continue;
            }
            rows.push(cells);
        }
    }
    // The first row is the header.
    rows.into_iter().skip(1).collect()
}

/// Text outside the headline table, code blocks and inline code.
fn prose(text: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    let mut in_table = false;
    for line in text.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if line.starts_with("## ") {
            in_table = line.starts_with("## What the model gives");
        }
        if in_table && line.starts_with('|') {
            continue;
        }
        let mut plain = String::new();
        let mut ticks = false;
        for c in line.chars() {
            if c == '`' {
                ticks = !ticks;
            } else if !ticks {
                plain.push(c);
            }
        }
        out.push_str(&plain);
        out.push('\n');
    }
    out
}

/// Words that are figures: a number with a decimal point, a percentage, or a
/// pound sign before a number. A year (2024) or a plain whole number is not.
fn figures(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| ",;:()*_\"'".contains(c)))
        .filter(|w| !w.contains("](") && !w.contains(".md"))
        .filter(|w| {
            let digits = w.chars().any(|c| c.is_ascii_digit());
            let bytes = w.as_bytes();
            let decimal = bytes
                .windows(3)
                .any(|b| b[0].is_ascii_digit() && b[1] == b'.' && b[2].is_ascii_digit());
            digits && (decimal || w.ends_with('%') || w.starts_with('£'))
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_headline_figure_is_equal_to_a_pinned_value_or_the_expected_files() {
    let pins = pins();
    for name in FOLDERS {
        let text = page(name);
        if is_withdrawn(&text) {
            continue;
        }
        let rows = headline_rows(&text);
        assert!(rows.len() >= 4, "{name}: too few headline rows");
        for row in rows {
            assert!(
                row.len() >= 3,
                "{name}: a headline row needs a source: {row:?}"
            );
            let printed = printed_number(&row[1]);
            let decimals = printed.split_once('.').map_or(0, |(_, d)| d.len());
            let source = row[2].trim_matches('`');
            let value = worked_out(source, name, &pins);
            assert_eq!(
                format!("{value:.decimals$}"),
                printed,
                "{name}: {} prints {printed} but {source} gives {value}",
                row[0]
            );
        }
    }
}

#[test]
fn outside_the_headline_table_a_page_carries_no_figure() {
    for name in FOLDERS {
        let found = figures(&prose(&page(name)));
        assert!(
            found.is_empty(),
            "{name}: figures outside the table: {found:?}"
        );
    }
}

#[test]
fn no_page_carries_a_figure_under_a_do_not_quote_banner_or_an_old_body() {
    for name in FOLDERS {
        let text = page(name).to_lowercase();
        for phrase in [
            "do not quote",
            "quote it",
            "corrected, 19 december",
            "july 2026",
        ] {
            assert!(!text.contains(phrase), "{name} still says {phrase:?}");
        }
    }
}

#[test]
fn the_wind_subsidy_page_is_withdrawn_at_the_top_because_the_model_no_longer_gives_its_prices() {
    let text = page("cfd-wind-cannibalisation");
    assert!(
        is_withdrawn(&text),
        "not marked withdrawn in its first lines"
    );
    assert!(
        text.lines().take(12).any(|l| l.contains("price")),
        "the withdrawal does not say it is about the prices"
    );
}

#[test]
fn each_sha256sums_matches_the_files_beside_it() {
    for name in FOLDERS {
        let expected = folder(name).join("expected");
        let sums = expected.join("SHA256SUMS");
        if !sums.exists() {
            // Nothing is kept beside a page that has nothing to check.
            assert!(
                std::fs::read_dir(&expected)
                    .map(|d| d.count() == 0)
                    .unwrap_or(true),
                "{name}: files in expected/ and no SHA256SUMS"
            );
            continue;
        }
        let mut listed = Vec::new();
        for line in std::fs::read_to_string(&sums).unwrap().lines() {
            let Some((hash, path)) = line.split_once("  ") else {
                continue;
            };
            let file = root().join(path.trim());
            assert_eq!(
                sha256_hex(&file).unwrap(),
                hash,
                "{name}: {path} has changed since SHA256SUMS was written"
            );
            listed.push(file.file_name().unwrap().to_owned());
        }
        for entry in std::fs::read_dir(&expected).unwrap() {
            let file = entry.unwrap().file_name();
            if file != "SHA256SUMS" {
                assert!(
                    listed.contains(&file),
                    "{name}: {file:?} is not in SHA256SUMS"
                );
            }
        }
    }
}

/// R3-C2, mark 2: the Clean Power 2030 files name `cycling`, so the page
/// leads with the cycling figures and keeps the idle-store figures as rows,
/// each one saying that its stores are idle.
#[test]
fn the_clean_power_2030_page_leads_with_the_cycling_figures_and_keeps_the_idle_store_rows() {
    let text = page("cp2030-constraint-40y");
    let rows = headline_rows(&text);
    let sources: Vec<&str> = rows.iter().map(|r| r[2].trim_matches('`')).collect();
    let first_idle = sources
        .iter()
        .position(|s| s.starts_with("pin cp2030.") && !s.contains(".cycling."))
        .expect("the idle-store rows are kept");
    let last_cycling = sources
        .iter()
        .rposition(|s| s.contains(".cycling.curtailment_twh"))
        .expect("the cycling rows are there");
    assert!(
        last_cycling < first_idle,
        "the cycling rows come first: last cycling row {last_cycling}, first idle row {first_idle}"
    );
    assert!(
        sources[0].contains(".cycling."),
        "the page opens with a cycling figure: {}",
        sources[0]
    );
    for (row, source) in rows.iter().zip(&sources) {
        let idle = source.starts_with("pin cp2030.") && !source.contains(".cycling.");
        if idle {
            assert!(
                row[0].contains("stores idle"),
                "an idle-store row says so: {}",
                row[0]
            );
        }
    }
}
