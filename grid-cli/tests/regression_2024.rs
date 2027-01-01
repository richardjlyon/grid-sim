//! Pinned regression tests for the published Stage 1 numbers
//! (CLAUDE.md rule: every published number gets a pinned regression test
//! — scenario file + expected output — before it is quoted anywhere).
//!
//! The pinned run is the Stage 1 honesty-gate run of the 2024 reference
//! scenario, recorded in `docs/notes/stage-1-2024-run-report.md`
//! (implementer-produced, reviewer re-measured, 2026-07-02). Two
//! independent pins, so a change to the digest algorithm or CSV
//! formatting cannot silently orphan the physical number:
//!
//! - the result digest (SHA-256 over the dispatch.csv data section as
//!   `grid-cli run` writes it) — engine-behaviour-stable, sensitive to
//!   any change in dispatch arithmetic, column set/order, or number
//!   formatting;
//! - the annual gas total, 73.45 TWh (CCGT + OCGT; +0.91 % vs the 72.79
//!   TWh actual), pinned to ±0.01 TWh.
//!
//! Any intentional engine change that moves these must update both this
//! test and the run report — that is the point.
//!
//! Requires the locally built 2024 data pack (fetched, not committed);
//! fails loudly if it is absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

// --- Load-bearing exogenous wedges and headline energy balance
// (docs/notes/stage-1-2024-run-report.md §1/§3). These are published
// Stage 1 numbers; the CLAUDE.md rule requires each to carry an
// exact-value pin, not merely transitive digest coverage. Measured from
// the pinned run's summary.toml (2026-07-04); the engine is
// bit-deterministic (ADR-5), so the tolerances catch drift, not noise.

/// The ERA5 one-factor-per-technology calibration constants baked into
/// the CF parquet traces at pack-build time (`scripts/era5-cf`,
/// docs/notes/era5-cf-2024-report.md). There is NO Rust engine path that
/// applies these — the scenario points `capacity_factor_trace` at the
/// already-calibrated parquet — so they are PACK-BUILD-PINNED ONLY: this
/// characterisation test reads them back from the pack's
/// `era5_cf_report_2024.json` and guards against a silent re-derivation.
/// (offshore, onshore, solar), report `technologies.*.calibration_factor`.
const PINNED_CF_FACTORS: [(&str, f64); 3] =
    [("offshore", 0.8975), ("onshore", 1.0395), ("solar", 0.8837)];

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

/// Run the pinned 2024 reference dispatch once per test process and
/// return its summary.toml text.
fn pinned_run_summary() -> &'static str {
    static SUMMARY: OnceLock<String> = OnceLock::new();
    SUMMARY.get_or_init(|| {
        require_pack();
        let out_dir = std::env::temp_dir()
            .join("grid-cli-stage1-tests")
            .join("pinned-regression");
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }
        let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
            .args([
                "run",
                "--scenario",
                "scenarios/gb-2024-reference.toml",
                "--out",
                out_dir.to_str().unwrap(),
            ])
            .current_dir(repo_root())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "pinned run failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::fs::read_to_string(out_dir.join("summary.toml")).unwrap()
    })
}

/// Read a numeric or quoted value from our own summary.toml format.
fn summary_value(summary: &str, key: &str) -> String {
    summary
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_owned())
        })
        .unwrap_or_else(|| panic!("summary.toml has no key {key:?}"))
}

fn summary_f64(summary: &str, key: &str) -> f64 {
    summary_value(summary, key).parse().unwrap()
}

#[test]
fn pinned_2024_reference_result_digest() {
    let summary = pinned_run_summary();
    let digest = summary_value(summary, "result_digest_sha256");
    pins::text("gb2024.result_digest", digest);
}

#[test]
fn pinned_2024_reference_firm_share_mean() {
    let summary = pinned_run_summary();
    let mean: f64 = summary_value(summary, "firm_share_mean").parse().unwrap();
    pins::num("gb2024.firm_share_mean", mean, 1e-9);
}

#[test]
fn pinned_2024_reference_annual_gas_twh() {
    let summary = pinned_run_summary();
    let ccgt: f64 = summary_value(summary, "ccgt").parse().unwrap();
    let ocgt: f64 = summary_value(summary, "ocgt").parse().unwrap();
    let gas = ccgt + ocgt;
    pins::num("gb2024.gas_twh", gas, 0.01);
}

/// The three load-bearing exogenous wedges (§3) and the imports/curtailment
/// balance (§1), each pinned to its exact 2024-run value.
#[test]
fn pinned_2024_reference_exogenous_wedges_and_balance() {
    let summary = pinned_run_summary();

    let other = summary_f64(summary, "other");
    pins::num("gb2024.other_twh", other, 1e-3);

    let ps = summary_f64(summary, "pumped_storage_net");
    pins::num("gb2024.pumped_storage_net_twh", ps, 1e-3);

    let imports = summary_f64(summary, "net_imports");
    pins::num("gb2024.net_imports_twh", imports, 1e-3);

    let curtailment = summary_f64(summary, "curtailment_twh");
    pins::num("gb2024.curtailment_twh", curtailment, 1e-6);
    // Never quoted without what trade could make of it.
    assert!(summary.contains("[results.curtailment_twh_by_import_rule]"));
    assert_eq!(summary_f64(summary, "frozen"), curtailment);
    for rule in ["stop_in_surplus", "export_in_surplus"] {
        let value = summary_f64(summary, rule);
        pins::num(&format!("gb2024.curtailment_twh.{rule}"), value, 1e-6);
    }
}

/// Per-fuel annual energies (§1), pinned exactly. Wind is the offshore +
/// onshore total (the D3 headline); OCGT is pinned separately from the
/// CCGT+OCGT gas gate.
#[test]
fn pinned_2024_reference_per_fuel_annual_energies() {
    let summary = pinned_run_summary();
    let wind = summary_f64(summary, "offshore_wind") + summary_f64(summary, "onshore_wind");
    pins::num("gb2024.wind_twh", wind, 1e-3);
    for (fuel, tolerance) in [
        ("solar", 1e-3),
        ("nuclear", 1e-3),
        ("biomass", 1e-3),
        ("hydro", 1e-3),
        ("coal", 1e-3),
        ("ocgt", 1e-5),
    ] {
        pins::num(
            &format!("gb2024.{fuel}_twh"),
            summary_f64(summary, fuel),
            tolerance,
        );
    }
}

/// Characterisation: the ERA5 one-factor-per-technology calibration
/// constants baked into the CF traces at pack-build time. No Rust engine
/// path applies these (the scenario consumes the already-calibrated
/// parquet), so this reads them back from the pack's committed derivation
/// report and pins them — pack-build-pinned only.
#[test]
fn pinned_2024_cf_calibration_factors_are_pack_build_pinned() {
    require_pack();
    let report_path = repo_root().join("data/packs/2024/processed/era5_cf_report_2024.json");
    let json = std::fs::read_to_string(&report_path).unwrap();
    // Minimal targeted extraction from the machine-generated report: for
    // each technology block, read its `calibration_factor` number. Kept
    // dependency-free deliberately (this is a pack-provenance guard). The
    // tech names (offshore/onshore/solar) also appear as keys in earlier
    // sections (monthly_r/monthly_twh), so anchor the search inside the
    // `technologies` block first.
    let tech_block_start = json
        .find("\"technologies\"")
        .expect("era5 report has a technologies block");
    let tech_block = &json[tech_block_start..];
    let factor = |tech: &str| -> f64 {
        let anchor = format!("\"{tech}\":");
        let from = tech_block
            .find(&anchor)
            .unwrap_or_else(|| panic!("no \"{tech}\" block in {}", report_path.display()));
        let needle = "\"calibration_factor\":";
        let at = tech_block[from..]
            .find(needle)
            .unwrap_or_else(|| panic!("no calibration_factor for {tech}"))
            + from
            + needle.len();
        let end = tech_block[at..].find(',').unwrap() + at;
        tech_block[at..end].trim().parse().unwrap()
    };
    for (tech, pinned) in PINNED_CF_FACTORS {
        let f = factor(tech);
        assert!(
            (f - pinned).abs() <= 1e-6,
            "{tech} ERA5 calibration factor {f} differs from the pinned \
             {pinned} (±1e-6) — a re-derivation of the pack moved it; update \
             this pin AND docs/notes/era5-cf-2024-report.md together"
        );
    }
}
