//! `sweep wind-capacity-zonal` — CLI exposure of the priced multi-zone
//! wind sweep (docs/notes/wind-capacity-zonal-work-order.md): sweep a
//! zone's installed wind on the priced 3-zone engine (NSCO -> B4 ->
//! SSCO -> B6 -> RGB) and record that zone's Module 1 metrics with
//! imports ENDOGENOUS — the locational counterpart of the copper-plate
//! `sweep wind-capacity` (cli.rs precedent:
//! `sweep_wind_capacity_writes_module1_table_and_chart`).
//!
//! Requires the locally built 2024 + cf-gb2/cf-gb3 + b4/b6 data packs;
//! fails loudly with build instructions if absent (regression_3zone.rs
//! precedent).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::{Command, Output};

use grid_core::scenario::{FlowSignal, Scenario};

const SCENARIO: &str = "scenarios/gb-2024-3zone.toml";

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

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn fresh_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join("grid-cli-zonal-sweep-tests")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    dir
}

// ---------------------------------------------------------------------
// Step 0 gate (work order): the 3-zone scenario must PRICE — every zone
// carries a [zones.pricing] block, so the schema-v7 priced-ladder
// validation gate (grid-core scenario.rs) passes and the zonal sweep
// has an SRMC chain per swept zone. SSCO carries the block with NO SRMC
// recipe (no gas plant south of B4 and north of B6): it prices at the
// GBP 0 must-take floor by design — that IS the cannibalisation signal.
// ---------------------------------------------------------------------

#[test]
fn three_zone_scenario_carries_zone_pricing_for_the_priced_gate() {
    let mut scenario = Scenario::load(&repo_root().join(SCENARIO)).unwrap();
    scenario.dispatch.flow_signal = FlowSignal::PricedLadder;
    scenario.validate().expect(
        "the 3-zone scenario must carry [zones.pricing] on every zone (the schema-v7 \
         priced gate) so the zonal wind sweep can price the swept zone",
    );

    let pricing = |id: &str| {
        scenario
            .zones
            .iter()
            .find(|z| z.id.as_str() == id)
            .unwrap_or_else(|| panic!("no zone {id}"))
            .pricing
            .as_ref()
            .unwrap_or_else(|| panic!("zone {id} has no [zones.pricing] block"))
    };
    // Gas SRMC only where there is gas plant: Peterhead CCGT in NSCO,
    // the E+W CCGT+OCGT fleet in RGB.
    assert!(pricing("NSCO").srmc.contains_key("ccgt"));
    assert!(pricing("RGB").srmc.contains_key("ccgt"));
    assert!(pricing("RGB").srmc.contains_key("ocgt"));
    // SSCO has no gas: the block is present (the gate) but names no
    // SRMC recipe — every technology prices at the GBP 0 must-take
    // floor by design.
    assert!(
        pricing("SSCO").srmc.is_empty(),
        "SSCO carries no gas plant; an SRMC recipe here would be an authoring error"
    );
}

// ---------------------------------------------------------------------
// The subcommand (work order Steps 1–3), mirroring
// `sweep_wind_capacity_writes_module1_table_and_chart` on the 3-zone
// scenario: CSV + PNG written, exact column header, provenance +
// assumption blocks, and the swept zone's capture ratio declining
// across the sweep (the locational cannibalisation signal). Coarse
// steps keep the multi-zone re-dispatches within CI time.
// ---------------------------------------------------------------------

/// F-07, F-08, F-09: every column of the zonal sweep is a price, or a share of
/// priced half-hours, at a wind capacity nobody has checked. The 3-zone file
/// has no check against outturn, so the command refuses it, for one zone and
/// for a group, and writes nothing. (The two tests that read its table and
/// chart, and the capture-ratio decline they checked, are retired with it:
/// they had no pin in `pins.toml`.)
#[test]
fn sweep_wind_capacity_zonal_is_refused_for_a_file_with_no_check() {
    for (name, zones) in [
        ("zonal-nsco", vec!["NSCO"]),
        ("zonal-group", vec!["NSCO", "SSCO"]),
    ] {
        let dir = fresh_dir(name);
        let mut args = vec![
            "sweep",
            "wind-capacity-zonal",
            "--scenario",
            SCENARIO,
            "--out",
            dir.to_str().unwrap(),
        ];
        for zone in &zones {
            args.extend(["--zone", zone]);
        }
        args.extend(["--min-gw", "10", "--max-gw", "10", "--step-gw", "5"]);
        let out = grid_cli(&args);
        assert_eq!(out.status.code(), Some(2), "stderr: {}", stderr(&out));
        assert!(
            stderr(&out).contains("no check against outturn exists for this file"),
            "stderr: {}",
            stderr(&out)
        );
        assert!(
            !dir.join(format!(
                "module1_zonal_capture_vs_wind_{}.csv",
                zones.join("+")
            ))
            .exists()
        );
    }
}
