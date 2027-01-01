//! Pinned characterisation tests for the capture-wedge figure rows
//! (Module 1 sweep, 2024 reference scenario; quoted in the CfD
//! cannibalisation essay and destined for the book figure P-Q10).
//!
//! Published-number rule (CLAUDE.md): every quoted number gets a pinned
//! regression test before it is quoted anywhere. The quoted rows are
//! the 25, 30, 60 and 80 GW points of
//! `sweep wind-capacity --scenario scenarios/gb-2024-reference.toml`
//! (frozen import convention, unsuffixed columns, POTENTIAL capture
//! basis): mean SMP, potential capture ratio, curtailment, and the
//! 80 GW curtailment share of renewable potential. The downstream
//! capture price (ratio × mean SMP) and the £91-strike wedge are
//! derived in the figure repo, so pinning these columns pins them.
//!
//! Re-pinned 2026-07-07 on a clean engine (the first measurement ran
//! on a dirty tree whose hash did not survive the 2026-07-07 history
//! rewrite; the clean re-run reproduced every data row bit-for-bit).
//! Scenario sha256 c4dbdd44…, 60 GW row identical to the Package A/B
//! pins in `regression_imports_bracket_2024.rs`.
//!
//! Interpretation caveats travel with the figure, not this test: the
//! £0 SMP floor understates cannibalisation but overstates the AR4+
//! top-up in floored hours, and the 2024-frozen fleet overstates it
//! (sweep CSV assumption block; grid-core pricing conventions).
//!
//! Requires the locally built 2024 data pack; fails loudly if absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

/// The quoted wind capacities, GW. Values in `pins.toml`.
const QUOTED_GW: [f64; 4] = [25.0, 30.0, 60.0, 80.0];

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn require_pack() {
    let probe = repo_root().join("data/packs/2024/processed/demand_2024.parquet");
    assert!(
        probe.exists(),
        "2024 data pack is missing ({}) — build the pack first",
        probe.display()
    );
}

/// Run one sweep covering the given range and return the CSV text,
/// cached per (min, max, step) for the test process.
fn sweep_csv(
    min_gw: &str,
    max_gw: &str,
    step_gw: &str,
    cache: &'static OnceLock<String>,
) -> &'static str {
    cache.get_or_init(|| {
        require_pack();
        let out_dir = std::env::temp_dir()
            .join("grid-cli-capture-wedge-tests")
            .join(format!("pinned-{min_gw}-{max_gw}-{step_gw}"));
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }
        let output = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
            .args([
                "sweep",
                "wind-capacity",
                "--scenario",
                "scenarios/gb-2024-reference.toml",
                "--out",
                out_dir.to_str().unwrap(),
                "--min-gw",
                min_gw,
                "--max-gw",
                max_gw,
                "--step-gw",
                step_gw,
            ])
            .current_dir(repo_root())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "capture-wedge pin sweep failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::fs::read_to_string(out_dir.join("module1_gas_marginal_vs_wind.csv")).unwrap()
    })
}

/// The shelf points (25, 30 GW) and the deep-penetration points
/// (60, 80 GW), two 2-point sweeps rather than one 12-point sweep.
fn shelf_csv() -> &'static str {
    static CSV: OnceLock<String> = OnceLock::new();
    sweep_csv("25", "30", "5", &CSV)
}

fn deep_csv() -> &'static str {
    static CSV: OnceLock<String> = OnceLock::new();
    sweep_csv("60", "80", "20", &CSV)
}

/// Parse the CSV into (header, data rows).
fn table(csv: &str) -> (Vec<&str>, Vec<Vec<f64>>) {
    let mut lines = csv.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let rows = lines
        .map(|l| {
            l.split(',')
                .map(|v| v.parse::<f64>().unwrap_or(f64::NAN))
                .collect()
        })
        .collect();
    (header, rows)
}

fn column(header: &[&str], rows: &[Vec<f64>], name: &str, wind_gw: f64) -> f64 {
    let col = header
        .iter()
        .position(|c| *c == name)
        .unwrap_or_else(|| panic!("CSV has no column {name:?}"));
    let wind_col = header
        .iter()
        .position(|c| *c == "wind_capacity_gw")
        .unwrap();
    rows.iter()
        .find(|r| r[wind_col] == wind_gw)
        .unwrap_or_else(|| panic!("no row at {wind_gw} GW"))[col]
}

fn row_csv(wind_gw: f64) -> &'static str {
    if wind_gw < 60.0 {
        shelf_csv()
    } else {
        deep_csv()
    }
}

const TWH_TOL: f64 = 1e-6;
const PCT_TOL: f64 = 1e-6;

/// The quoted rows' curtailment. Their mean SMP and capture ratio are no
/// longer given by the command away from the scenario's own wind capacity
/// (F-07, F-08, F-09); those pins are checked as arithmetic in
/// `grid-adequacy/tests/sweep_price_arithmetic.rs`.
#[test]
fn quoted_capture_wedge_rows_are_pinned() {
    for gw in QUOTED_GW {
        let (header, rows) = table(row_csv(gw));
        pins::num(
            &format!("gb2024.wind_sweep.{gw}gw.curtailment_twh"),
            column(&header, &rows, "curtailment_twh", gw),
            TWH_TOL,
        );
        for price_column in ["mean_smp_gbp_per_mwh", "wind_capture_ratio"] {
            assert!(
                column(&header, &rows, price_column, gw).is_nan(),
                "{price_column} must be empty at {gw} GW: no price is offered away from the calibrated point"
            );
        }
    }
}

/// The prose claim "58.6 TWh is 24% of renewable potential" at 80 GW.
#[test]
fn curtailment_share_of_potential_at_80_gw_is_pinned() {
    let (header, rows) = table(deep_csv());
    pins::num(
        "gb2024.wind_sweep.80gw.curtailment_pct_of_potential",
        column(
            &header,
            &rows,
            "curtailment_pct_of_renewable_potential",
            80.0,
        ),
        PCT_TOL,
    );
}
