//! Stage 0 CLI behaviour: subcommand stubs, the `validate` demo artefact,
//! and the docs/06 exit codes (0 success, 2 usage/scenario error).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::{Command, Output};

/// Repo root — the CLI resolves scenario-referenced trace paths against
/// the working directory, and scenario files reference `data/...`
/// relative to the repo root.
fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn grid_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const REFERENCE: &str = "scenarios/gb-2024-reference.toml";

#[test]
fn validate_parses_the_reference_scenario_and_exits_zero() {
    let out = grid_cli(&["validate", "--scenario", REFERENCE]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("GB-2024-reference"), "stdout: {text}");
    assert!(text.contains("schema"), "stdout: {text}");
}

// Stage 0 demo artefact: scenario summary plus trace statistics.
#[test]
fn validate_summary_prints_scenario_and_trace_statistics() {
    let out = grid_cli(&[
        "validate",
        "--scenario",
        REFERENCE,
        "--summary",
        "--trace",
        "data/packs/2024/processed/wind_cf_2024.parquet:wind_cf",
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);

    // Scenario summary: name, zones, fleet capacities, storage, links.
    assert!(text.contains("GB-2024-reference"), "stdout: {text}");
    assert!(text.contains("GB"), "stdout: {text}");
    assert!(text.contains("ccgt"), "stdout: {text}");
    assert!(text.contains("30.0"), "stdout: {text}"); // ccgt GW
    assert!(text.contains("pumped_hydro"), "stdout: {text}");
    assert!(text.contains("rule_based"), "stdout: {text}");
    assert!(text.contains("GB -> FR"), "stdout: {text}");
    assert!(text.contains("17568"), "stdout: {text}"); // horizon periods

    // Trace statistics for the demand base profile and the extra trace:
    // period count, mean/min/max.
    assert!(text.contains("underlying_demand"), "stdout: {text}");
    assert!(text.contains("wind_cf"), "stdout: {text}");
    assert!(text.contains("mean"), "stdout: {text}");
    assert!(text.contains("min"), "stdout: {text}");
    assert!(text.contains("max"), "stdout: {text}");

    // The scenario's per-technology CF traces exist (ERA5-derived, Phase A);
    // the summary reports them present without loading them (column
    // convention is pinned in Stage 1).
    assert!(
        text.contains("gb_offshore_cf_2024.parquet"),
        "stdout: {text}"
    );
    assert!(text.contains("present"), "stdout: {text}");
    assert!(!text.contains("not found"), "stdout: {text}");
}

#[test]
fn validate_with_missing_scenario_file_exits_two() {
    let out = grid_cli(&["validate", "--scenario", "scenarios/no-such.toml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("no-such.toml"));
}

#[test]
fn validate_with_broken_scenario_exits_two_with_context() {
    let dir = std::env::temp_dir().join("grid-cli-broken.toml");
    std::fs::write(&dir, "name = \"broken\"\n").unwrap();
    let out = grid_cli(&["validate", "--scenario", dir.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("schema_version"),
        "stderr: {}",
        stderr(&out)
    );
}

// The generic sweep runner exists since Stage 4: bare `sweep` is a
// usage error (exit 2) listing the available sweep subcommands.
#[test]
fn bare_sweep_lists_its_subcommands() {
    let out = grid_cli(&["sweep"]);
    assert_eq!(out.status.code(), Some(2));
    let text = stderr(&out);
    for subcommand in ["grid", "per-year", "wind-capacity"] {
        assert!(text.contains(subcommand), "stderr: {text}");
    }
}

// `fetch-data` is implemented (the data-pack builder port); `--out` is
// deliberately required so a rebuild into the canonical, manifest-pinned
// pack directory is always explicit.
#[test]
fn fetch_data_requires_an_explicit_out_directory() {
    let out = grid_cli(&["fetch-data"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("--out"), "stderr: {}", stderr(&out));
}

// Unpinned years are refused with a structured message, not guessed URLs.
#[test]
fn fetch_data_refuses_years_without_pinned_sources() {
    let out = grid_cli(&["fetch-data", "--year", "2023", "--out", "target/tmp/nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("no pinned data sources for year 2023"),
        "stderr: {}",
        stderr(&out)
    );
}

#[test]
fn unknown_subcommand_exits_two() {
    let out = grid_cli(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
}

// ---------------------------------------------------------------------
// Stage 1: `run` — chronological dispatch with CSV + Parquet + summary
// outputs carrying the docs/06 metadata header.
// ---------------------------------------------------------------------

/// Fail loudly if the 2024 pack has not been built (fetched, not
/// committed).
fn require_pack() {
    let probe = repo_root().join("data/packs/2024/processed/demand_2024.parquet");
    assert!(
        probe.exists(),
        "2024 data pack is missing — build the pack first (scripts/fetch-2024, scripts/era5-cf)"
    );
}

fn run_to(out_dir: &Path) -> Output {
    grid_cli(&[
        "run",
        "--scenario",
        REFERENCE,
        "--out",
        out_dir.to_str().unwrap(),
    ])
}

fn fresh_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join("grid-cli-stage1-tests")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    dir
}

#[test]
fn run_writes_dispatch_outputs_with_metadata_header() {
    require_pack();
    let dir = fresh_dir("run-outputs");
    let out = run_to(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    // Stage 3: storage is active; the run reports per-store series.
    let text = stdout(&out);
    assert!(
        text.contains("pumped_hydro_charge") && text.contains("battery_discharge"),
        "stdout should report per-store series: {text}"
    );

    // CSV and Parquet, both, always (docs/06).
    let csv = std::fs::read_to_string(dir.join("dispatch.csv")).unwrap();
    assert!(dir.join("dispatch.parquet").exists());
    assert!(dir.join("monthly_mix.csv").exists());

    // Metadata header block (docs/06): engine git hash, scenario hash,
    // data-pack checksums, schema version, timestamp.
    for needle in [
        "engine_git_hash",
        "scenario_sha256",
        "schema_version",
        "created_utc",
    ] {
        assert!(csv.contains(needle), "dispatch.csv lacks {needle}");
    }
    assert!(
        !csv.contains("run_inputs"),
        "schema v2 runs have no run-inputs file; dispatch.csv still mentions one"
    );

    // Data rows: one per 2024 half-hourly period plus one header row.
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(data_lines.len(), 17_568 + 1);
    let header = data_lines[0];
    for column in [
        "utc_start",
        "demand_gw",
        "offshore_wind_gw",
        "onshore_wind_gw",
        "solar_gw",
        "net_imports_gw",
        "pumped_storage_net_gw",
        "other_gw",
        "nuclear_gw",
        "biomass_gw",
        "hydro_gw",
        "coal_gw",
        "ccgt_gw",
        "ocgt_gw",
        "pumped_hydro_charge_gw",
        "pumped_hydro_discharge_gw",
        "battery_charge_gw",
        "battery_discharge_gw",
        "curtailment_gw",
        "unserved_gw",
        "pumped_hydro_soc_gwh",
        "battery_soc_gwh",
        "firm_supply_gw",
        "variable_supply_gw",
        "storage_discharge_gw",
        "firm_share",
    ] {
        assert!(header.contains(column), "header lacks {column}: {header}");
    }

    // The run summary repeats the metadata and carries the headline
    // aggregates and the deterministic result digest.
    let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    for needle in [
        "engine_git_hash",
        "scenario_sha256",
        "data_files",
        "result_digest_sha256",
        "unserved_twh",
        "curtailment_twh",
        "net_imports_twh",
        "[results.storage.pumped_hydro]",
        "[results.storage.battery]",
        "min_soc_gwh",
        "[results.reliability]",
        "firm_share_mean",
        "periods_firm_share_below_0_5",
        "[results.reliability.classification]",
    ] {
        assert!(summary.contains(needle), "summary.toml lacks {needle}");
    }
}

#[test]
fn run_is_deterministic_across_invocations() {
    require_pack();
    let dir_a = fresh_dir("determinism-a");
    let dir_b = fresh_dir("determinism-b");
    assert_eq!(run_to(&dir_a).status.code(), Some(0));
    assert_eq!(run_to(&dir_b).status.code(), Some(0));

    let digest = |dir: &Path| -> String {
        let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
        summary
            .lines()
            .find(|l| l.starts_with("result_digest_sha256"))
            .unwrap()
            .to_owned()
    };
    assert_eq!(digest(&dir_a), digest(&dir_b), "output hashes differ");

    // And the CSV data itself is byte-identical (the '#' metadata header
    // may differ by timestamp only).
    let data = |dir: &Path| -> String {
        std::fs::read_to_string(dir.join("dispatch.csv"))
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(data(&dir_a), data(&dir_b));
}

#[test]
fn run_with_a_v1_scenario_exits_two_with_the_migration_message() {
    let dir = fresh_dir("v1-scenario");
    let out = grid_cli(&[
        "run",
        "--scenario",
        "grid-core/tests/fixtures/v1-gb-2024-reference.toml",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    let text = stderr(&out);
    assert!(text.contains("schema_version 1"), "stderr: {text}");
    assert!(text.contains("run-inputs"), "stderr: {text}");
    assert!(text.contains("docs/03-domain-model.md"), "stderr: {text}");
}

// ---------------------------------------------------------------------
// Stage 2: pricing outputs — prices.csv + prices.parquet with the
// docs/06 metadata header, and the [results.pricing] summary block
// carrying the acceptance-relevant aggregates including the reported
// (not gated) realism statistics (docs/04 Stage 2 test 3).
// ---------------------------------------------------------------------

#[test]
fn run_with_pricing_writes_price_outputs_and_summary_block() {
    require_pack();
    let dir = fresh_dir("run-pricing");
    let out = run_to(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    // CSV and Parquet, both, always (docs/06).
    let csv = std::fs::read_to_string(dir.join("prices.csv")).unwrap();
    assert!(dir.join("prices.parquet").exists());
    for needle in ["engine_git_hash", "scenario_sha256"] {
        assert!(csv.contains(needle), "prices.csv lacks {needle}");
    }
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(data_lines.len(), 17_568 + 1);
    let header = data_lines[0];
    for column in [
        "utc_start",
        "smp_gbp_per_mwh",
        "price_setter",
        "srmc_ccgt_gbp_per_mwh",
        "srmc_ocgt_gbp_per_mwh",
    ] {
        assert!(header.contains(column), "header lacks {column}: {header}");
    }

    // The pricing hashes cover the price inputs too.
    for needle in [
        "gas_sap_daily_2024.parquet",
        "market_index_2024.parquet",
        "prices-2024.toml",
    ] {
        assert!(csv.contains(needle), "prices.csv metadata lacks {needle}");
    }

    // Summary block: SMP aggregates, both gas-marginal framings
    // (behavioural flag + price-consistency vs observed), wind capture,
    // emissions in both labelled bases, realism stats, digest.
    let summary = std::fs::read_to_string(dir.join("summary.toml")).unwrap();
    for needle in [
        "[results.pricing]",
        "smp_time_weighted_mean_gbp_per_mwh",
        "pct_periods_gas_price_setting",
        "pct_periods_must_take_only",
        "pct_observed_price_within_20pct_of_ccgt_srmc",
        "wind_capture_price_gbp_per_mwh",
        "wind_capture_ratio",
        "total_co2_mt",
        "total_co2e_mt",
        "median_model_smp_over_observed_mid",
        "monthly_corr_model_smp_vs_observed_mid",
        "prices_digest_sha256",
        "[results.pricing.technologies.offshore_wind]",
        "[results.pricing.technologies.ccgt]",
        "[results.pricing.emissions.ccgt]",
    ] {
        assert!(summary.contains(needle), "summary.toml lacks {needle}");
    }
}

// ---------------------------------------------------------------------
// Stage 2 demo artefact (Module 1): % of periods gas-marginal vs
// installed wind capacity — `sweep wind-capacity` writes a CSV table and
// a PNG chart with the docs/06 hash metadata. (The generic sweep runner
// remains Stage 4; bare `sweep` still says so — tested above.)
// ---------------------------------------------------------------------

#[test]
fn sweep_wind_capacity_writes_module1_table_and_chart() {
    require_pack();
    let dir = fresh_dir("sweep-module1");
    let out = grid_cli(&[
        "sweep",
        "wind-capacity",
        "--scenario",
        REFERENCE,
        "--out",
        dir.to_str().unwrap(),
        "--min-gw",
        "20",
        "--max-gw",
        "40",
        "--step-gw",
        "10",
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    let csv = std::fs::read_to_string(dir.join("module1_gas_marginal_vs_wind.csv")).unwrap();
    // Metadata + documented sweep assumptions, with per-data-file hashes
    // (docs/06 metadata parity with the run outputs).
    for needle in [
        "engine_git_hash",
        "scenario_sha256",
        "assumption",
        "data_file",
        "gas_sap_daily_2024.parquet",
        "prices-2024.toml",
        "demand_2024.parquet",
    ] {
        assert!(csv.contains(needle), "sweep CSV lacks {needle}");
    }
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(data_lines.len(), 3 + 1, "3 sweep points + header");
    let header = data_lines[0];
    for column in [
        "wind_capacity_gw",
        "pct_periods_gas_price_setting",
        "curtailment_twh",
        "curtailment_pct_of_renewable_potential",
        "gas_twh",
        "hours_gas_off",
        "wind_capture_ratio",
        // Package A: the delivered basis is ADDED after the existing
        // columns — old columns keep their names and positions.
        "wind_capture_ratio_delivered",
        // Package B: the import-convention bracket columns, appended
        // after the frozen-convention (unsuffixed) columns.
        "curtailment_twh_imports_zero",
        "wind_capture_ratio_imports_zero",
        "wind_capture_ratio_delivered_imports_zero",
        "curtailment_twh_imports_export",
        "wind_capture_ratio_imports_export",
        "wind_capture_ratio_delivered_imports_export",
    ] {
        assert!(header.contains(column), "header lacks {column}: {header}");
    }
    // F-07/F-08/F-09: away from the scenario's own wind capacity no price is
    // given; the hours with gas off, a dispatch quantity, rise with wind.
    let field = |line: &str, index: usize| -> Option<f64> {
        line.split(',').nth(index).unwrap().parse().ok()
    };
    let col = |name: &str| header.split(',').position(|c| c == name).unwrap();
    for line in &data_lines[1..] {
        for name in [
            "pct_periods_gas_price_setting",
            "mean_smp_gbp_per_mwh",
            "wind_capture_ratio",
            "wind_capture_ratio_delivered",
        ] {
            assert_eq!(field(line, col(name)), None, "{name} must be empty: {line}");
        }
    }
    let hours: Vec<f64> = data_lines[1..]
        .iter()
        .map(|l| field(l, col("hours_gas_off")).unwrap())
        .collect();
    assert!(
        hours[0] <= hours[1] && hours[1] <= hours[2] && hours[0] < hours[2],
        "hours with gas off should rise with wind capacity: {hours:?}"
    );

    let png = std::fs::read(dir.join("module1_gas_marginal_vs_wind.png")).unwrap();
    assert!(png.len() > 10_000, "PNG suspiciously small: {}", png.len());
    assert_eq!(&png[1..4], b"PNG");
}

/// Pinned regression for the Module 1 60 GW-wind headline row (the
/// high-penetration cannibalisation point quoted for Q10/Q2). The
/// audit found the three cells published from this row unpinned — only
/// the capture-ratio and curtailment columns were guarded. This pins
/// the frozen-imports-convention (default) row exactly (measured
/// 2026-07-04; docs/notes/stage-2-2024-run-report.md §3).
#[test]
fn sweep_wind_capacity_pins_the_60gw_frozen_row() {
    require_pack();
    let dir = fresh_dir("sweep-module1-60gw");
    let out = grid_cli(&[
        "sweep",
        "wind-capacity",
        "--scenario",
        REFERENCE,
        "--out",
        dir.to_str().unwrap(),
        "--min-gw",
        "60",
        "--max-gw",
        "60",
        "--step-gw",
        "10",
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    let csv = std::fs::read_to_string(dir.join("module1_gas_marginal_vs_wind.csv")).unwrap();
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(data_lines.len(), 1 + 1, "1 sweep point + header");
    let header = data_lines[0];
    let row = data_lines[1];
    let col = |name: &str| header.split(',').position(|c| c == name).unwrap();
    let cell = |name: &str| -> f64 { row.split(',').nth(col(name)).unwrap().parse().unwrap() };

    // Sanity: this really is the 60 GW row.
    assert!((cell("wind_capacity_gw") - 60.0).abs() < 1e-9);

    // The two price cells of this row are no longer given (nothing offers a
    // price at 60 GW); their arithmetic is pinned in
    // `grid-adequacy/tests/sweep_price_arithmetic.rs`. The gas burn is a
    // dispatch quantity and stays pinned here.
    for name in ["pct_periods_gas_price_setting", "mean_smp_gbp_per_mwh"] {
        assert!(
            row.split(',').nth(col(name)).unwrap().is_empty(),
            "{name} must be empty"
        );
    }
    {
        let (name, pinned, tol) = ("gas_twh", 33.2128204430285, 1e-3);
        let value = cell(name);
        assert!(
            (value - pinned).abs() <= tol,
            "60 GW sweep {name} = {value} differs from the pinned {pinned} \
             (±{tol}) — if the change is intentional, update this pin AND \
             docs/notes/stage-2-2024-run-report.md §3 together"
        );
    }
}

/// Package B, no silent default: a scenario without interconnector
/// links must refuse the sweep unless `--export-capacity-gw` is given
/// (the export-in-surplus bracket has no capability to use otherwise).
#[test]
fn sweep_wind_capacity_without_links_requires_explicit_export_capacity() {
    require_pack();
    let dir = fresh_dir("sweep-no-links");
    // The reference scenario with its `[[links]]` block stripped (the
    // block sits between the interconnectors comment and [dispatch]).
    let text = std::fs::read_to_string(repo_root().join(REFERENCE)).unwrap();
    let start = text
        .find("# --- Interconnectors")
        .expect("reference scenario carries the interconnectors block");
    let end = text[start..]
        .find("[dispatch]")
        .expect("[dispatch] follows the links block")
        + start;
    let stripped = format!("{}{}", &text[..start], &text[end..]);
    std::fs::create_dir_all(&dir).unwrap();
    let scenario_path = dir.join("no-links.toml");
    std::fs::write(&scenario_path, stripped).unwrap();

    let out = grid_cli(&[
        "sweep",
        "wind-capacity",
        "--scenario",
        scenario_path.to_str().unwrap(),
        "--out",
        dir.join("out").to_str().unwrap(),
        "--min-gw",
        "30",
        "--max-gw",
        "30",
        "--step-gw",
        "5",
    ]);
    assert_ne!(
        out.status.code(),
        Some(0),
        "a link-less scenario without --export-capacity-gw must fail"
    );
    let err = stderr(&out);
    assert!(
        err.contains("--export-capacity-gw") && err.contains("no silent default"),
        "error must name the missing parameter and the no-silent-default rule: {err}"
    );
}

// ---------------------------------------------------------------------
// Stage 1 demo artefact: modelled vs. actual monthly generation stack.
// ---------------------------------------------------------------------

#[test]
fn plot_renders_the_monthly_mix_chart_with_footer_metadata() {
    require_pack();
    let dir = fresh_dir("plot-run");
    assert_eq!(run_to(&dir).status.code(), Some(0));

    let png = dir.join("monthly_mix_2024.png");
    let out = grid_cli(&[
        "plot",
        "monthly-mix",
        "--run",
        dir.to_str().unwrap(),
        "--actual",
        "data/packs/2024/processed/monthly_generation_2024.csv",
        "--out",
        png.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let bytes = std::fs::read(&png).unwrap();
    assert!(
        bytes.len() > 10_000,
        "PNG suspiciously small: {} bytes",
        bytes.len()
    );
    assert_eq!(&bytes[1..4], b"PNG");
}

// ---------------------------------------------------------------------
// Stage 3 demo artefact: `plot soc-trace` — store state of charge over
// the run horizon (PNG + CSV, docs/06 hash footers). On the 40-year RS
// run this is the multi-week-drawdown / multi-year-recharge picture;
// the test drives it with the benign-battery run (any run with stores).
// ---------------------------------------------------------------------

#[test]
fn plot_soc_trace_writes_png_and_csv_with_metadata() {
    require_pack();
    let dir = fresh_dir("plot-soc-trace");
    let out = grid_cli(&[
        "run",
        "--no-store-rule-table",
        "--scenario",
        BENIGN,
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    let png = dir.join("soc_trace.png");
    let out = grid_cli(&[
        "plot",
        "soc-trace",
        "--run",
        dir.to_str().unwrap(),
        "--out",
        png.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    // The PNG (docs/06: hashes in a footer caption).
    let bytes = std::fs::read(&png).unwrap();
    assert!(
        bytes.len() > 10_000,
        "PNG suspiciously small: {} bytes",
        bytes.len()
    );
    assert_eq!(&bytes[1..4], b"PNG");

    // The companion CSV: the SoC series alone, with the docs/06
    // metadata header, one row per period, one column per store.
    let csv = std::fs::read_to_string(dir.join("soc_trace.csv")).unwrap();
    for needle in [
        "engine_git_hash",
        "scenario_sha256",
        "schema_version",
        "created_utc",
    ] {
        assert!(csv.contains(needle), "soc_trace.csv lacks {needle}");
    }
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(data_lines.len(), 17_568 + 1);
    assert_eq!(data_lines[0], "utc_start,battery_soc_gwh");
    assert!(data_lines[1].starts_with("2024-01-01T00:00:00Z,"));
}

#[test]
fn plot_soc_trace_on_a_storageless_run_exits_two() {
    require_pack();
    let dir = fresh_dir("plot-soc-trace-storageless");
    // A run of the benign scenario with its storage table stripped (cut
    // from the storage table to the dispatch table).
    let full = std::fs::read_to_string(repo_root().join(BENIGN)).unwrap();
    let start = full.find("[[zones.storage]]").unwrap();
    let end = full.find("[dispatch]").unwrap();
    let scenario_path = dir.join("no-storage.toml");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        &scenario_path,
        format!("{}{}", &full[..start], &full[end..]),
    )
    .unwrap();
    let out = grid_cli(&[
        "run",
        "--no-store-rule-table",
        "--scenario",
        scenario_path.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    let out = grid_cli(&[
        "plot",
        "soc-trace",
        "--run",
        dir.to_str().unwrap(),
        "--out",
        dir.join("soc.png").to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2), "stderr: {}", stderr(&out));
    assert!(
        stderr(&out).contains("soc"),
        "the error should say there are no SoC columns: {}",
        stderr(&out)
    );
}

// ---------------------------------------------------------------------
// Stage 3: `solve` — min_storage_for_zero_unserved bisection (ADR-10),
// replacing the Stage 0 stub. Exit codes: 0 solved, 1 model
// infeasibility, 2 usage errors (docs/06).
// ---------------------------------------------------------------------

const BENIGN: &str = "scenarios/gb-2024-benign-battery.toml";

#[test]
fn solve_writes_the_bisection_trace_and_summary() {
    require_pack();
    let dir = fresh_dir("solve-benign");
    let out = grid_cli(&[
        "solve",
        "--scenario",
        BENIGN,
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    // CSV + Parquet, both, always (docs/06), with the metadata block.
    let csv = std::fs::read_to_string(dir.join("solve.csv")).unwrap();
    assert!(dir.join("solve.parquet").exists());
    for needle in ["engine_git_hash", "scenario_sha256", "data_file"] {
        assert!(csv.contains(needle), "solve.csv lacks {needle}");
    }
    let data_lines: Vec<&str> = csv.lines().filter(|l| !l.starts_with('#')).collect();
    assert!(data_lines[0].contains("phase,iteration,energy_gwh,unserved_gwh,drained_gwh,feasible"));
    assert!(data_lines.len() > 5, "full bisection trace expected");
    // The first evaluation is zero capacity, infeasible (the benign
    // fleet runs short without its battery).
    assert!(data_lines[1].starts_with("naive,0,0,"), "{}", data_lines[1]);
    assert!(data_lines[1].ends_with("false"), "{}", data_lines[1]);

    let summary = std::fs::read_to_string(dir.join("solve_summary.toml")).unwrap();
    for needle in [
        "mode = \"min_storage_for_zero_unserved\"",
        "store = \"battery\"",
        "requirement_gwh",
        "min_soc_gwh",
        "initial_condition_sensitive",
    ] {
        assert!(
            summary.contains(needle),
            "solve_summary.toml lacks {needle}"
        );
    }

    // The requirement is a sane figure for the measured 2024 shortfall
    // (19.1 GWh delivered, √0.88 discharge leg): well under the
    // scenario's 36 GWh, well over the delivered energy of the deepest
    // spell.
    let requirement: f64 = summary
        .lines()
        .find_map(|l| l.strip_prefix("requirement_gwh = "))
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        requirement > 5.0 && requirement < 36.0,
        "requirement {requirement} GWh outside the plausible band"
    );
}

#[test]
fn solve_prints_the_store_size_only_as_precisely_as_the_search() {
    require_pack();
    let dir = fresh_dir("solve-precision");
    let out = grid_cli(&[
        "solve",
        "--scenario",
        BENIGN,
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    let line = text
        .lines()
        .find(|l| l.starts_with("requirement: "))
        .unwrap_or_else(|| panic!("no requirement line in {text}"));
    // "requirement: 20.4 GWh of battery energy ... (search tolerance 0.1 GWh)"
    let shown = line
        .strip_prefix("requirement: ")
        .and_then(|r| r.split(' ').next())
        .unwrap();
    assert!(
        line.contains("search tolerance 0.1 GWh"),
        "the tolerance should be printed beside the figure: {line}"
    );
    let decimals = shown.split('.').nth(1).map_or(0, str::len);
    assert_eq!(
        decimals, 1,
        "a 0.1 GWh search gives one decimal place: {line}"
    );
    // The summary file keeps the full-precision number.
    let summary = std::fs::read_to_string(dir.join("solve_summary.toml")).unwrap();
    let full: f64 = summary
        .lines()
        .find_map(|l| l.strip_prefix("requirement_gwh = "))
        .unwrap()
        .parse()
        .unwrap();
    let shown: f64 = shown.parse().unwrap();
    assert!(shown >= full && shown - full < 0.1, "{shown} vs {full}");
}

/// A two-store file: the lean Royal Society fleet, 2010 weather alone,
/// wind and solar at 0.8, and a 60,000 GWh battery with the given dispatch
/// order (2 puts it behind the hydrogen store: unserved energy then rises
/// with the hydrogen store's size).
fn two_store_file(name: &str, battery_order: u8) -> std::path::PathBuf {
    use grid_core::scenario::{Scenario, StorageKind};
    use grid_core::units::{Energy, PerUnit, Power};
    let base = Scenario::load(&repo_root().join("scenarios/royal-society-37y-lean.toml")).unwrap();
    let mut s = grid_adequacy::scenario_for_year(&base, 2010).unwrap();
    for entry in &mut s.zones[0].fleet {
        entry.capacity_gw = entry.capacity_gw * 0.8;
    }
    let mut battery = s.zones[0].storage[0].clone();
    battery.kind = StorageKind::Battery;
    battery.power_gw = Power::gigawatts(100.0);
    battery.energy_gwh = Energy::gigawatt_hours(60_000.0);
    battery.round_trip_efficiency = PerUnit::new(0.88);
    battery.dispatch_order = battery_order;
    if battery_order == 1 {
        s.zones[0].storage[0].dispatch_order = 2;
    }
    s.zones[0].storage.push(battery);
    let dir = fresh_dir(name);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("two-store.toml");
    std::fs::write(&path, s.to_toml_string().unwrap()).unwrap();
    path
}

#[test]
fn solve_refuses_a_two_store_file_where_unserved_energy_rises_with_store_size() {
    let file = two_store_file("solve-two-store-rises", 2);
    let dir = fresh_dir("solve-two-store-rises-out");
    let out = grid_cli(&[
        "solve",
        "--scenario",
        file.to_str().unwrap(),
        "--store",
        "hydrogen",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", stdout(&out));
    let text = stderr(&out);
    assert!(text.contains("unserved energy rises"), "stderr: {text}");
    assert!(text.contains("between"), "stderr: {text}");
}

#[test]
fn solve_says_a_passed_two_store_check_was_a_scan_not_a_proof() {
    let file = two_store_file("solve-two-store-passes", 1);
    let dir = fresh_dir("solve-two-store-passes-out");
    let out = grid_cli(&[
        "solve",
        "--scenario",
        file.to_str().unwrap(),
        "--store",
        "hydrogen",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("scan at"), "stdout: {text}");
    assert!(text.contains("not a proof"), "stdout: {text}");
    let summary = std::fs::read_to_string(dir.join("solve_summary.toml")).unwrap();
    assert!(summary.contains("monotone_scan_sizes = "), "{summary}");
}

/// F-17: the timescale split is printed and written against its windows:
/// each band carries the window lengths that define it, and one sentence
/// says the split follows the windows chosen. The lean fleet, 2010 weather
/// alone, so the run is short.
#[test]
fn the_decomposition_carries_each_bands_windows_and_the_sentence() {
    use grid_core::scenario::Scenario;
    let base = Scenario::load(&repo_root().join("scenarios/royal-society-37y-lean.toml")).unwrap();
    let year = grid_adequacy::scenario_for_year(&base, 2010).unwrap();
    let dir = fresh_dir("decomposition-windows");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("lean-2010.toml");
    std::fs::write(&file, year.to_toml_string().unwrap()).unwrap();
    let out_dir = dir.join("out");
    let out = grid_cli(&[
        "plot",
        "decomposition",
        "--scenario",
        file.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let console = stdout(&out);
    let sentence = grid_adequacy::SPLIT_FOLLOWS_WINDOWS;
    assert!(
        console.contains(sentence),
        "console lacks the sentence: {console}"
    );
    for window in [
        "faster than 24 h",
        "24 h to 14 d",
        "14 d to 365 d",
        "slower than 365 d",
    ] {
        assert!(
            console.contains(window),
            "console lacks {window}: {console}"
        );
    }

    let csv = std::fs::read_to_string(out_dir.join("decomposition.csv")).unwrap();
    assert!(csv.contains(sentence), "csv lacks the sentence");
    assert!(
        csv.contains("band,band_window,requirement_gwh,share_of_total"),
        "{csv}"
    );
    for (band, window) in [
        ("diurnal", "faster than 24 h"),
        ("synoptic", "24 h to 14 d"),
        ("seasonal", "14 d to 365 d"),
        ("inter_annual", "slower than 365 d"),
    ] {
        assert!(
            csv.lines()
                .any(|l| l.starts_with(&format!("{band},{window},"))),
            "csv row for {band} lacks its window: {csv}"
        );
    }
    // The parquet carries the same column and the sentence in its metadata.
    let bytes = std::fs::read(out_dir.join("decomposition.parquet")).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("band_window"),
        "parquet lacks the band_window column"
    );
    assert!(
        text.contains(sentence),
        "parquet metadata lacks the sentence"
    );
}

#[test]
fn solve_with_an_undersized_store_power_exits_one() {
    require_pack();
    let dir = fresh_dir("solve-infeasible");
    // The benign fleet's deepest post-stack deficit is ≈ 2.5 GW; a
    // 0.5 GW store can never cover it, whatever its energy capacity.
    let toml = std::fs::read_to_string(repo_root().join(BENIGN))
        .unwrap()
        .replace("power_gw = 3.0", "power_gw = 0.5");
    let scenario_path = dir.join("undersized.toml");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&scenario_path, toml).unwrap();
    let out = grid_cli(&[
        "solve",
        "--scenario",
        scenario_path.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "model infeasibility is exit 1 (docs/06); stderr: {}",
        stderr(&out)
    );
    assert!(stderr(&out).contains("infeasible"), "{}", stderr(&out));
}

#[test]
fn solve_with_an_unknown_store_exits_two() {
    let dir = fresh_dir("solve-bad-store");
    let out = grid_cli(&[
        "solve",
        "--scenario",
        BENIGN,
        "--store",
        "flywheel",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    let text = stderr(&out);
    assert!(text.contains("flywheel"), "stderr: {text}");
    assert!(
        text.contains("battery"),
        "stderr should list the stores: {text}"
    );
}
