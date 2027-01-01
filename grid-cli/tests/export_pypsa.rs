//! `grid-cli export pypsa` — the pypsa-benchmark group-2 export surface
//! (openspec/changes/pypsa-benchmark, spec pypsa-cross-validation).
//!
//! Three requirements under test, red-green:
//! - the export emits PyPSA's documented CSV folder layout with every
//!   input quantity present (demand, per-technology capacity factors,
//!   fleet capacities and availabilities, storage parameters,
//!   interconnector limits, fuel and carbon prices via the SRMC
//!   marginal-cost series);
//! - a repeat export is byte-identical, and the metadata records the
//!   scenario hash, data-pack manifest digests and engine git hash;
//! - every exported float is round-trip-exact (parses back to the
//!   identical bits — Rust's shortest-round-trip `Display` for `f64`).
//!
//! The exercised scenario is the committed 2024 reference
//! (`scenarios/gb-2024-reference.toml`); requires the locally built
//! 2024 data pack, like `regression_2024.rs` — fails loudly if absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Fail loudly if the 2024 data pack has not been built locally.
fn require_pack() {
    let probe = repo_root().join("data/packs/2024/processed/demand_2024.parquet");
    assert!(
        probe.exists(),
        "2024 data pack is missing ({}) — build the pack first: run \
         scripts/fetch-2024 (fetch.py, build.py) and scripts/era5-cf \
         (fetch_era5.py, derive_cf.py)",
        probe.display()
    );
}

/// Export the 2024 reference scenario into `out` (a fresh directory).
fn export_into(out: &Path) {
    require_pack();
    if out.exists() {
        std::fs::remove_dir_all(out).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args([
            "export",
            "pypsa",
            "--scenario",
            "scenarios/gb-2024-reference.toml",
            "--out",
            out.to_str().unwrap(),
        ])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// One export per test process, shared read-only by the tests below.
fn exported_dir() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let out = std::env::temp_dir()
            .join("grid-cli-export-pypsa-tests")
            .join("reference");
        export_into(&out);
        out
    })
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name))
        .unwrap_or_else(|e| panic!("export is missing {name}: {e}"))
}

/// Header (first line) and data rows of a CSV file.
fn csv_rows(dir: &Path, name: &str) -> (String, Vec<String>) {
    let text = read(dir, name);
    let mut lines = text.lines().map(str::to_owned);
    let header = lines.next().unwrap_or_else(|| panic!("{name} is empty"));
    (header, lines.collect())
}

/// The value of `name` in a CSV row, by header position.
fn field(header: &str, row: &str, name: &str) -> String {
    let index = header
        .split(',')
        .position(|h| h == name)
        .unwrap_or_else(|| panic!("no column {name:?} in header {header:?}"));
    row.split(',').nth(index).unwrap().to_owned()
}

/// The 2024 horizon: leap year, half-hourly → 366 × 48 periods.
const PERIODS_2024: usize = 17_568;

// --- Task 2.1: layout completeness on the committed 2024 reference ---

#[test]
fn export_emits_documented_layout_with_all_input_quantities() {
    let dir = exported_dir();

    // The documented CSV folder layout: one static file per component
    // type, one time-series file per time-dependent attribute, plus the
    // export's own metadata record.
    for name in [
        "snapshots.csv",
        "buses.csv",
        "carriers.csv",
        "loads.csv",
        "loads-p_set.csv",
        "generators.csv",
        "generators-p_max_pu.csv",
        "generators-p_min_pu.csv",
        "generators-marginal_cost.csv",
        "storage_units.csv",
        "links.csv",
        "export-meta.toml",
    ] {
        assert!(dir.join(name).exists(), "export is missing {name}");
    }

    // Snapshots: every half-hourly period, 0.5 h weightings (PyPSA
    // weightings are hours; ours are half-hour periods).
    let (header, rows) = csv_rows(dir, "snapshots.csv");
    assert_eq!(header, "snapshot,objective,generators,stores");
    assert_eq!(rows.len(), PERIODS_2024);
    assert_eq!(rows[0], "2024-01-01T00:00:00Z,0.5,0.5,0.5");

    // Demand: one load on the GB bus, a p_set value every period.
    let (header, rows) = csv_rows(dir, "loads.csv");
    assert_eq!(header, "name,bus");
    assert_eq!(rows, vec!["GB-load,GB"]);
    let (header, rows) = csv_rows(dir, "loads-p_set.csv");
    assert_eq!(header, "snapshot,GB-load");
    assert_eq!(rows.len(), PERIODS_2024);

    // Fleet capacities: one generator per fleet entry, p_nom as
    // declared; plus one fixed (p_min_pu = p_max_pu) generator per
    // exogenous must-take trace.
    let (header, rows) = csv_rows(dir, "generators.csv");
    let names: Vec<String> = rows.iter().map(|r| field(&header, r, "name")).collect();
    for (name, p_nom) in [
        ("GB-ccgt", "30"),
        ("GB-ocgt", "1"),
        ("GB-nuclear", "5.9"),
        ("GB-biomass", "3.5"),
        ("GB-coal", "2"),
        ("GB-hydro", "1.9"),
        ("GB-offshore_wind", "14.7"),
        ("GB-onshore_wind", "14.4"),
        ("GB-solar", "18.7"),
        ("GB-exo-net_imports", "1"),
        ("GB-exo-pumped_storage_net", "1"),
        ("GB-exo-other", "1"),
    ] {
        let row = rows
            .iter()
            .find(|r| field(&header, r, "name") == name)
            .unwrap_or_else(|| panic!("generators.csv has no {name} (rows: {names:?})"));
        assert_eq!(field(&header, row, "p_nom"), p_nom, "{name} p_nom");
        assert_eq!(field(&header, row, "bus"), "GB", "{name} bus");
    }

    // Capacity factors and availabilities: a per-period p_max_pu column
    // for every weather-driven technology (its CF trace), every
    // availability-modelled technology, and every exogenous trace.
    let (header, rows) = csv_rows(dir, "generators-p_max_pu.csv");
    for column in [
        "GB-nuclear",
        "GB-biomass",
        "GB-coal",
        "GB-hydro",
        "GB-offshore_wind",
        "GB-onshore_wind",
        "GB-solar",
        "GB-exo-net_imports",
        "GB-exo-pumped_storage_net",
        "GB-exo-other",
    ] {
        assert!(
            header.split(',').any(|h| h == column),
            "generators-p_max_pu.csv has no {column} column (header: {header})"
        );
    }
    assert_eq!(rows.len(), PERIODS_2024);

    // Must-take exogenous traces are pinned: p_min_pu equals p_max_pu.
    // Plant with a `minimum_output` comes first, in fleet order.
    let (min_header, min_rows) = csv_rows(dir, "generators-p_min_pu.csv");
    assert_eq!(
        min_header, "snapshot,GB-nuclear,GB-exo-net_imports,GB-exo-pumped_storage_net,GB-exo-other",
        "plant with a minimum output, then exogenous traces, in declaration order"
    );
    assert_eq!(min_rows.len(), PERIODS_2024);

    // Nuclear never runs below 96% of what is available (the scenario's
    // `minimum_output`), so the optimiser must be given that floor.
    for (min_row, max_row) in min_rows.iter().zip(&rows) {
        let floor: f64 = field(&min_header, min_row, "GB-nuclear").parse().unwrap();
        let ceiling: f64 = field(&header, max_row, "GB-nuclear").parse().unwrap();
        assert!(ceiling > 0.0, "nuclear is available in every 2024 period");
        assert_eq!(floor, 0.96 * ceiling, "nuclear floor is 96% of its ceiling");
    }
    for (min_row, max_row) in min_rows.iter().zip(&rows).take(100) {
        for name in [
            "GB-exo-net_imports",
            "GB-exo-pumped_storage_net",
            "GB-exo-other",
        ] {
            assert_eq!(
                field(&min_header, min_row, name),
                field(&header, max_row, name),
                "{name}: p_min_pu must pin the must-take trace to p_max_pu"
            );
        }
    }

    // Fuel and carbon prices enter PyPSA as the per-period SRMC
    // marginal-cost series of the priced technologies (fuel/η + carbon
    // — the scenario's [pricing] recipe).
    let (header, rows) = csv_rows(dir, "generators-marginal_cost.csv");
    assert_eq!(header, "snapshot,GB-ccgt,GB-ocgt");
    assert_eq!(rows.len(), PERIODS_2024);

    // Storage parameters: power, duration, √η split (the engine's D4
    // convention), initial SoC (D4 default full), cyclic boundary (the
    // solver-parity convention, = PyPSA's like-for-like).
    let (header, rows) = csv_rows(dir, "storage_units.csv");
    let ph = rows
        .iter()
        .find(|r| field(&header, r, "name") == "GB-pumped_hydro")
        .expect("storage_units.csv has no GB-pumped_hydro");
    assert_eq!(field(&header, ph, "p_nom"), "2.8");
    let max_hours: f64 = field(&header, ph, "max_hours").parse().unwrap();
    assert!((max_hours - 24.0 / 2.8).abs() < 1e-12);
    let eff: f64 = field(&header, ph, "efficiency_store").parse().unwrap();
    assert!((eff - 0.76_f64.sqrt()).abs() < 1e-12);
    assert_eq!(
        field(&header, ph, "efficiency_store"),
        field(&header, ph, "efficiency_dispatch"),
        "the engine splits round-trip efficiency symmetrically (√η)"
    );
    assert_eq!(field(&header, ph, "state_of_charge_initial"), "24");
    assert_eq!(field(&header, ph, "cyclic_state_of_charge"), "True");
    assert!(
        rows.iter()
            .any(|r| field(&header, r, "name") == "GB-battery"),
        "storage_units.csv has no GB-battery"
    );

    // Interconnector limits: two antiparallel one-way links per declared
    // link, so the loss applies in both directions as the engine does.
    // (A single bidirectional lossy PyPSA link applies efficiency only
    // p0→p1 — reverse flow would conjure free energy; adversarial
    // review, 2026-08-04.)
    let (header, rows) = csv_rows(dir, "links.csv");
    assert_eq!(
        rows.len(),
        20,
        "the 2024 reference declares ten links → twenty one-way halves"
    );
    let ifa_fwd = rows
        .iter()
        .find(|r| field(&header, r, "name") == "GB-FR-0-fwd")
        .expect("links.csv has no GB-FR-0-fwd (IFA)");
    assert_eq!(field(&header, ifa_fwd, "bus0"), "GB");
    assert_eq!(field(&header, ifa_fwd, "bus1"), "FR");
    assert_eq!(field(&header, ifa_fwd, "p_nom"), "2");
    assert_eq!(field(&header, ifa_fwd, "p_max_pu"), "0.95");
    assert_eq!(field(&header, ifa_fwd, "p_min_pu"), "0");
    let ifa_rev = rows
        .iter()
        .find(|r| field(&header, r, "name") == "GB-FR-0-rev")
        .expect("links.csv has no GB-FR-0-rev");
    assert_eq!(field(&header, ifa_rev, "bus0"), "FR");
    assert_eq!(field(&header, ifa_rev, "bus1"), "GB");
    assert_eq!(field(&header, ifa_rev, "p_nom"), "2");
    assert_eq!(field(&header, ifa_rev, "p_min_pu"), "0");
    assert_eq!(
        field(&header, ifa_fwd, "efficiency"),
        field(&header, ifa_rev, "efficiency"),
        "loss must apply identically in both directions"
    );

    // Every carrier named by a generator or store exists in carriers.csv.
    let (c_header, c_rows) = csv_rows(dir, "carriers.csv");
    let carriers: Vec<String> = c_rows.iter().map(|r| field(&c_header, r, "name")).collect();
    for carrier in [
        "ccgt",
        "offshore_wind",
        "net_imports",
        "pumped_hydro",
        "battery",
    ] {
        assert!(
            carriers.iter().any(|c| c == carrier),
            "carriers.csv has no {carrier}"
        );
    }

    // Foreign link endpoints appear as buses so the links import cleanly.
    let (b_header, b_rows) = csv_rows(dir, "buses.csv");
    let buses: Vec<String> = b_rows.iter().map(|r| field(&b_header, r, "name")).collect();
    for bus in ["GB", "FR", "NL", "BE", "NO", "DK", "SEM"] {
        assert!(buses.iter().any(|b| b == bus), "buses.csv has no {bus}");
    }
}

// --- Task 2.2: byte-identical repeat; identifiers recorded ---

#[test]
fn repeat_export_is_byte_identical_and_records_identifiers() {
    let first = exported_dir();
    let second = std::env::temp_dir()
        .join("grid-cli-export-pypsa-tests")
        .join("repeat");
    export_into(&second);

    let mut names: Vec<String> = std::fs::read_dir(first)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert!(!names.is_empty());
    for name in &names {
        let a = std::fs::read(first.join(name)).unwrap();
        let b = std::fs::read(second.join(name)).unwrap();
        assert_eq!(
            a, b,
            "{name} differs between two exports of the same scenario + pack"
        );
    }
    // And nothing extra appeared on the repeat.
    let mut repeat_names: Vec<String> = std::fs::read_dir(&second)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    repeat_names.sort();
    assert_eq!(names, repeat_names);

    // The three reproducibility identifiers plus the export's own
    // recorded digest (verified against the files in the pin test).
    let meta = read(first, "export-meta.toml");
    for key in [
        "engine_git_hash = ",
        "scenario_sha256 = ",
        "export_digest_sha256 = ",
        "schema_version = ",
    ] {
        assert!(meta.contains(key), "export-meta.toml is missing {key:?}");
    }
    // Data-pack integrity attribution: every pack file the export read,
    // hashed, and the committed manifest digests that pin them.
    assert!(
        meta.contains("[data_files]"),
        "export-meta.toml has no [data_files] table"
    );
    assert!(
        meta.contains("data/packs/2024/processed/demand_2024.parquet"),
        "export-meta.toml does not attribute the demand trace"
    );
    assert!(
        meta.contains("[input_manifests]"),
        "export-meta.toml has no [input_manifests] table (manifest digests)"
    );
}

// --- Task 2.5: the pinned 2024 reference export digest ---

/// The pinned export digest of the 2024 reference scenario: SHA-256
/// over every exported CSV, sorted by file name (name, NUL, bytes) —
/// the regression pin the cross-validation harness's inputs rest on
/// (style of `regression_2024.rs`). First pinned 2026-08-03 against
/// the schema-v9 scenario and the verified 2024 pack.
///
/// Any intentional change to the export layout, float formatting,
/// component naming or the underlying pack must update this pin
/// consciously — that is the point.
///
/// Re-pinned 2026-08-04 (was 997e4c5c…9636): links.csv changed from one
/// bidirectional lossy link per interconnector to two antiparallel
/// one-way links, because PyPSA applies `efficiency` only in the
/// p0→p1 direction — reverse flow through the old form conjured free
/// energy on the PyPSA side. Latent in Tier 1 (single-zone); caught by
/// adversarial review before any multizone comparison ran.
///
/// Re-pinned 2026-12-20 (was c498bbf7…71e0): `generators-p_min_pu.csv`
/// gained a `GB-nuclear` column, 96% of its ceiling, because the 2024
/// scenario gives nuclear a `minimum_output` and the export handed
/// PyPSA no floor for it (aios-harness#327, step 3).
const PINNED_EXPORT_DIGEST: &str =
    "ceeed6b82d6d2f4a3ea204eb9f195ae865bc00f3e3a1ca96a529805abc16cabd";

#[test]
fn pinned_2024_reference_export_digest() {
    let dir = exported_dir();

    // Recompute the digest independently from the files on disk, in
    // the recorded scheme, so the meta file's claim is verified rather
    // than trusted.
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".csv"))
        .collect();
    names.sort();
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for name in &names {
        hasher.update(name.as_bytes());
        hasher.update([0u8]);
        hasher.update(std::fs::read(dir.join(name)).unwrap());
    }
    let recomputed = format!("{:x}", hasher.finalize());

    let meta = read(dir, "export-meta.toml");
    let recorded = meta
        .lines()
        .find_map(|l| l.strip_prefix("export_digest_sha256 = \""))
        .map(|v| v.trim_end_matches('"').to_owned())
        .expect("export-meta.toml records no export_digest_sha256");

    assert_eq!(
        recomputed, recorded,
        "the recorded digest does not match the exported files"
    );
    assert_eq!(
        recorded, PINNED_EXPORT_DIGEST,
        "the 2024 reference export digest moved — if the change is \
         intentional (layout, naming, formatting or pack), update this \
         pin consciously; the cross-validation harness's inputs are \
         pinned by it"
    );
}

// --- Task 2.3: every exported float parses back bit-identical ---

/// Rust's `Display` for `f64` writes the shortest decimal that parses
/// back to the identical bits. Every numeric field in every exported
/// CSV must therefore survive parse → re-format unchanged: string
/// identity proves the parsed bits are exactly the written value's.
#[test]
fn every_exported_float_parses_back_bit_identical() {
    let dir = exported_dir();
    let mut checked = 0usize;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "csv") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for row in text.lines().skip(1) {
            for token in row.split(',') {
                // Numeric fields only: names, timestamps and booleans
                // do not parse as f64. `parse` accepts "inf"/"NaN",
                // which must never appear in an export.
                let Ok(value) = token.parse::<f64>() else {
                    continue;
                };
                assert!(value.is_finite(), "non-finite value {token:?} in {path:?}");
                assert_eq!(
                    format!("{value}"),
                    token,
                    "float {token:?} in {} does not round-trip",
                    path.display()
                );
                checked += 1;
            }
        }
    }
    assert!(
        checked > 100_000,
        "expected to check hundreds of thousands of floats, checked {checked} — \
         the walk is not seeing the export"
    );
}
