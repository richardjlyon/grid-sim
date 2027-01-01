//! `grid-cli stability` integration tests (Stage 6): the event runner
//! produces the docs/06 artefact set with the pinned anchor values in
//! its report; the inertia finder reproduces the pinned minimum and
//! offers no count of hours below a floor (F-24; the counting arithmetic
//! is pinned in grid-stability/tests/inertia_sum.rs); the Q8 pathway
//! runner (Stage 6 part 2) produces the largest-survivable-loss artefact
//! set from a pathway spec.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn grid_cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap()
}

fn out_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join("grid-cli-stage6-tests")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    dir
}

/// Read a numeric or quoted value from our own report.toml format.
fn report_value(report: &str, key: &str) -> String {
    report
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_owned())
        })
        .unwrap_or_else(|| panic!("report has no key {key:?}"))
}

#[test]
fn event_runner_writes_the_docs06_artefact_set_with_anchor_values() {
    let out = out_dir("event");
    let output = grid_cli(&[
        "stability",
        "event",
        "--event",
        "scenarios/events/gb-2019-08-09.toml",
        "--out",
        out.to_str().unwrap(),
        "--measured",
        "data/reference/neso-frequency-2019-08-09-event-window.csv",
        "--measured-t0",
        "2019-08-09T15:52:33.490Z",
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // CSV + Parquet, both, always (docs/06), plus report and chart.
    for name in [
        "frequency_trace.csv",
        "frequency_trace.parquet",
        "report.toml",
        "frequency.png",
    ] {
        assert!(out.join(name).exists(), "{name} missing");
    }
    // Metadata header on the CSV.
    let csv = std::fs::read_to_string(out.join("frequency_trace.csv")).unwrap();
    assert!(csv.starts_with("# grid-sim output"));
    assert!(csv.contains("# engine_git_hash = "));
    assert!(csv.contains("# event_spec_sha256 = "));
    // The report carries the T1 anchor inside the protection band and
    // exactly one LFDD action (stage 1).
    let report = std::fs::read_to_string(out.join("report.toml")).unwrap();
    let nadir: f64 = report_value(&report, "nadir_hz").parse().unwrap();
    assert!(48.75 < nadir && nadir <= 48.80, "nadir {nadir}");
    assert_eq!(report.matches("[[results.lfdd_actions]]").count(), 1);
    assert!(report.contains("stage = 1"));
    // Era limits (2019 spec): the event's steepest RoCoF exceeded the
    // 0.125 Hz/s relay limit; the statutory floor was breached.
    assert_eq!(report_value(&report, "rocof_relay_exceeded"), "true");
    assert_eq!(report_value(&report, "statutory_floor_breached"), "true");
}

#[test]
fn event_runner_is_deterministic_across_runs() {
    let out_a = out_dir("event-det-a");
    let out_b = out_dir("event-det-b");
    for out in [&out_a, &out_b] {
        let output = grid_cli(&[
            "stability",
            "event",
            "--event",
            "scenarios/events/gb-2019-08-09.toml",
            "--inertia-gva-s",
            "219.632",
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let digest = |dir: &Path| {
        let report = std::fs::read_to_string(dir.join("report.toml")).unwrap();
        report_value(&report, "result_digest_sha256")
    };
    assert_eq!(digest(&out_a), digest(&out_b));
}

// ---------------------------------------------------------------------
// Q8 pathway runner (Stage 6 part 2).
// ---------------------------------------------------------------------

#[test]
fn pathway_runner_writes_the_docs06_artefact_set() {
    let out = out_dir("pathway");
    let output = grid_cli(&[
        "stability",
        "pathway",
        "--pathway",
        "grid-cli/tests/fixtures/fes-pathway-hand.toml",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // CSV + Parquet, both, always (docs/06), plus report and chart.
    for name in [
        "pathway.csv",
        "pathway.parquet",
        "report.toml",
        "pathway.png",
    ] {
        assert!(out.join(name).exists(), "{name} missing");
    }
    let csv = std::fs::read_to_string(out.join("pathway.csv")).unwrap();
    assert!(csv.starts_with("# grid-sim output"));
    assert!(csv.contains("# engine_git_hash = "));
    assert!(csv.contains("# pathway_spec_sha256 = "));
    // 3 years × 2 default dispatch conditions (min/mean) = 6 rows.
    let rows: Vec<&str> = csv
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("year") && !l.trim().is_empty())
        .collect();
    assert_eq!(rows.len(), 6, "rows: {rows:?}");

    let report = std::fs::read_to_string(out.join("report.toml")).unwrap();
    // The 2019-era defaults were used and must be flagged, not silent.
    assert_eq!(report_value(&report, "responses_defaulted_to_2019"), "true");
    assert_eq!(report_value(&report, "load_damping_defaulted"), "true");
    assert_eq!(
        report_value(&report, "dispatch_conditions_defaulted"),
        "true"
    );
    // The band caveat (market-only lower edge is zero) must be carried
    // in the artefact itself.
    assert!(report.contains("UNCONSTRAINED"), "band caveat missing");
    // The secured-loss reference lines with their cited defaults.
    assert!(report.contains("sqss_infrequent_infeed_loss"));
    assert!(report.contains("1800"));
    assert!(report.contains("sqss_normal_infeed_loss"));
    assert!(report.contains("1320"));
    // The zero-inertia year (2036: wind + solar + battery + hydrogen)
    // reads survivable loss 0 with the zero_inertia finding flag.
    assert!(
        report.contains("zero_inertia = true"),
        "zero-inertia finding missing from report"
    );
    // Crossing years are stated per condition and reference loss, in
    // BOTH directions (the FES 2025 result rises over the pathway, so
    // the readable date can be the recovery year, not the failure
    // year).
    assert!(
        report.contains("first_year_below"),
        "crossing-year keys missing"
    );
    assert!(
        report.contains("first_year_at_or_above"),
        "recovery-year keys missing"
    );
    // Console: the FINDING line fires for the zero-inertia year.
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("FINDING"), "stdout: {stdout}");
    assert!(stdout.contains("2036"), "stdout: {stdout}");
}

/// The columns of a pathway CSV as rows of name to text.
fn pathway_rows(csv: &str) -> Vec<std::collections::BTreeMap<String, String>> {
    let mut lines = csv.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            header
                .iter()
                .map(|h| (*h).to_owned())
                .zip(line.split(',').map(str::to_owned))
                .collect()
        })
        .collect()
}

fn run_pathway_csv(name: &str, spec: &str) -> Vec<std::collections::BTreeMap<String, String>> {
    let out = out_dir(name);
    let output = grid_cli(&[
        "stability",
        "pathway",
        "--pathway",
        spec,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    pathway_rows(&std::fs::read_to_string(out.join("pathway.csv")).unwrap())
}

/// F-22: every row says which demand the damping was taken on: the lesser
/// of demand and 29 GW, the figure demand's inertia is capped at.
#[test]
fn every_pathway_row_gives_the_damping_base_as_demand_capped_at_29_gw() {
    let rows = run_pathway_csv(
        "pathway-damping-base",
        "grid-cli/tests/fixtures/fes-pathway-hand.toml",
    );
    assert_eq!(rows.len(), 6);
    for row in &rows {
        let demand: f64 = row["demand_gw"].parse().unwrap();
        let base: f64 = row["damping_base_gw"].parse().unwrap();
        assert_eq!(
            base,
            demand.min(29.0),
            "row {} {}",
            row["year"],
            row["condition"]
        );
    }
}

/// Every pathway file the repo commits, as (test name, spec path).
const COMMITTED_PATHWAYS: [(&str, &str); 5] = [
    ("fes-pathway", "data/reference/fes-pathway.toml"),
    (
        "current-holdings",
        "data/reference/fes-pathway-current-holdings.toml",
    ),
    (
        "current-holdings-df090",
        "data/reference/fes-pathway-current-holdings-df090.toml",
    ),
    (
        "current-holdings-2019-speed",
        "data/reference/fes-pathway-current-holdings-2019-speed.toml",
    ),
    (
        "hand-fixture",
        "grid-cli/tests/fixtures/fes-pathway-hand.toml",
    ),
];

/// F-25: every row gives the largest survivable loss at 48.8, 49.2 and 49.5
/// Hz; the 48.8 figure is bit for bit the single-floor column that was
/// already there; the figure never rises as the floor rises. Every
/// committed pathway file.
#[test]
fn every_row_of_every_pathway_gives_the_loss_at_three_floors() {
    for (name, spec) in COMMITTED_PATHWAYS {
        let rows = run_pathway_csv(&format!("pathway-floors-{name}"), spec);
        assert!(!rows.is_empty());
        for row in &rows {
            let at = |column: &str| -> f64 { row[column].parse().unwrap() };
            let (a, b, c) = (
                at("largest_loss_at_48_8_hz_mw"),
                at("largest_loss_at_49_2_hz_mw"),
                at("largest_loss_at_49_5_hz_mw"),
            );
            let where_ = format!("{name} {} {}", row["year"], row["condition"]);
            assert_eq!(
                row["largest_loss_at_48_8_hz_mw"], row["largest_survivable_loss_mw"],
                "{where_}"
            );
            assert!(a >= b && b >= c, "{where_}: {a} {b} {c}");
        }
    }
}

/// F-25 mark 4: every row says whether the rate-of-change limit binds. Where
/// it binds in no row of a file, the report says so, with the reason, and the
/// reason is checked here against the file's own numbers: in every row, the
/// loss that would first fall at 1 Hz a second is above the largest loss
/// survived at 48.8 Hz.
#[test]
fn the_rate_of_change_limit_is_stated_for_every_row_and_its_reason_is_true() {
    for (name, spec) in COMMITTED_PATHWAYS {
        let out = out_dir(&format!("pathway-rocof-{name}"));
        let output = grid_cli(&[
            "stability",
            "pathway",
            "--pathway",
            spec,
            "--out",
            out.to_str().unwrap(),
        ]);
        assert!(output.status.success());
        let rows = pathway_rows(&std::fs::read_to_string(out.join("pathway.csv")).unwrap());
        let binds = rows.iter().any(|r| r["rocof_limit_binds"] == "true");
        for row in &rows {
            assert!(["true", "false"].contains(&row["rocof_limit_binds"].as_str()));
            let inertia: f64 = row["inertia_gva_s"].parse().unwrap();
            if inertia > 0.0 {
                // Loss that first changes frequency at 1 Hz/s: 2 E x 1 / 50.
                let first_mw = 2.0 * inertia * 1.0 / 50.0 * 1000.0;
                let survived: f64 = row["largest_loss_at_48_8_hz_mw"].parse().unwrap();
                assert!(
                    survived < first_mw,
                    "{name} {} {}",
                    row["year"],
                    row["condition"]
                );
            }
        }
        let report = std::fs::read_to_string(out.join("report.toml")).unwrap();
        assert_eq!(
            report_value(&report, "rocof_limit_binds_in_any_row"),
            binds.to_string()
        );
        if !binds {
            let note = report_value(&report, "rocof_limit_note");
            assert!(note.contains("binds in no row"), "{note}");
            assert!(note.contains("because"), "{note}");
            assert!(String::from_utf8_lossy(&output.stdout).contains("binds in no row"));
        }
    }
}

#[test]
fn pathway_runner_is_deterministic_across_runs() {
    let out_a = out_dir("pathway-det-a");
    let out_b = out_dir("pathway-det-b");
    for out in [&out_a, &out_b] {
        let output = grid_cli(&[
            "stability",
            "pathway",
            "--pathway",
            "grid-cli/tests/fixtures/fes-pathway-hand.toml",
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let digest = |dir: &Path| {
        let report = std::fs::read_to_string(dir.join("report.toml")).unwrap();
        report_value(&report, "result_digest_sha256")
    };
    assert_eq!(digest(&out_a), digest(&out_b));
}

/// The FES 2025 fleet year by year, with four sets of response (pin before
/// quote): the largest loss it survives in 2024, 2030, 2035, 2040 and 2050,
/// and when it crosses the two secured-loss standards. The runs: 2019's
/// response; what NESO buys now; the same at 90% delivery; and today's
/// volumes at 2019's speed, which no one ever bought and which is here only to
/// separate speed from volume. NOT QUOTABLE.
#[test]
fn q8_pathway_results_are_pinned() {
    for (name, file, defaulted) in [
        ("2019-holdings", "fes-pathway", true),
        ("current-holdings", "fes-pathway-current-holdings", false),
        (
            "current-holdings-df090",
            "fes-pathway-current-holdings-df090",
            false,
        ),
        (
            "current-holdings-2019-speed",
            "fes-pathway-current-holdings-2019-speed",
            false,
        ),
    ] {
        let out = out_dir(&format!("pathway-pin-{name}"));
        let spec = format!("data/reference/{file}.toml");
        let output = grid_cli(&[
            "stability",
            "pathway",
            "--pathway",
            &spec,
            "--out",
            out.to_str().unwrap(),
        ]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = std::fs::read_to_string(out.join("report.toml")).unwrap();
        assert_eq!(
            report_value(&text, "responses_defaulted_to_2019"),
            defaulted.to_string()
        );
        assert_eq!(report_value(&text, "load_damping_defaulted"), "true");
        let report: toml::Value = toml::from_str(&text).unwrap();
        let results = &report["results"];
        for point in results["points"].as_array().unwrap() {
            let year = point["year"].as_integer().unwrap();
            if ![2024, 2030, 2035, 2040, 2050].contains(&year) {
                continue;
            }
            let key = format!("q8.{name}.{year}.{}", point["condition"].as_str().unwrap());
            for (what, field) in [
                ("inertia_gva_s", "inertia_gva_s"),
                ("largest_loss_mw", "largest_survivable_loss_mw"),
                ("loss_at_2024_demand_mw", "loss_at_first_year_demand_mw"),
                ("loss_at_low_damping_mw", "loss_at_low_damping_mw"),
                ("loss_at_high_damping_mw", "loss_at_high_damping_mw"),
                ("damping_base_gw", "damping_base_gw"),
                ("loss_at_48_8_hz_mw", "largest_loss_at_48_8_hz_mw"),
                ("loss_at_49_2_hz_mw", "largest_loss_at_49_2_hz_mw"),
                ("loss_at_49_5_hz_mw", "largest_loss_at_49_5_hz_mw"),
            ] {
                pins::num(&format!("{key}.{what}"), number(&point[field]), 1e-6);
            }
            pins::text(
                &format!("{key}.limited_by_rocof"),
                &point["limited_by_rocof"],
            );
        }
        for crossing in results["crossings"].as_array().unwrap() {
            let key = format!(
                "q8.{name}.{}.{}",
                crossing["condition"].as_str().unwrap(),
                crossing["reference"].as_str().unwrap()
            );
            for field in ["first_year_below", "first_year_at_or_above"] {
                let year = &crossing[field];
                let year = year
                    .as_str()
                    .map_or_else(|| year.to_string(), str::to_owned);
                pins::text(&format!("{key}.{field}"), year);
            }
        }
    }
}

/// A TOML number, written with or without a decimal point.
fn number(value: &toml::Value) -> f64 {
    value
        .as_float()
        .unwrap_or_else(|| value.as_integer().unwrap() as f64)
}

/// Pinned regression on the Q8 §3 HELD-VOLUME headlines
/// (q8-current-holdings-run-report.md §3): the FY2025 dynamic
/// low-frequency suite is **2,055 MW held** (DC-L 1,178 + DM-L 416 +
/// DR-L 461), of which **1,594 MW** (DC-L + DM-L) reaches full output
/// within 1 s; the 2019 baseline held **2,336 MW**, **1,896 MW
/// effective** after measured delivery factors. These are the
/// "speed-not-volume" comparison's load-bearing numbers and lived only
/// as committed constants in `data/reference/response-holdings-2025.toml`
/// (the three service volumes are drift-guarded in grid-stability's
/// `pathway.rs`; the comparison/total scalars were unpinned). Pinned
/// here against the committed record so they cannot drift silently.
///
/// PUBLICATION RULE (beta-audit requalification + §6.8): the held-volume
/// comparison is NOMINAL — on the effective (delivery-factor) basis the
/// engine consumes, dynamic LF volume ROSE (1,896 → 2,055 MW). Quote
/// "2,336 → 2,055 MW held" only with the effective-basis caveat; the
/// held-MW fall is not a capability fall.
#[test]
fn q8_held_volume_headlines_match_the_committed_holdings_record() {
    let text =
        std::fs::read_to_string(repo_root().join("data/reference/response-holdings-2025.toml"))
            .unwrap();
    // A single unique integer scalar (value taken before any comment).
    let scalar = |key: &str| -> i64 {
        text.lines()
            .find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == key)
                    .then(|| v.split('#').next().unwrap().trim().parse::<i64>().unwrap())
            })
            .unwrap_or_else(|| panic!("holdings record has no scalar {key}"))
    };
    // Per-service FY2025 mean cleared volume: the first `mw =` line
    // inside each [[services]] block, keyed by that block's name.
    let service_mw = |name: &str| -> i64 {
        text.split("[[services]]")
            .find(|block| block.contains(&format!("name = \"{name}\"")))
            .unwrap_or_else(|| panic!("no [[services]] block named {name}"))
            .lines()
            .find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == "mw")
                    .then(|| v.split('#').next().unwrap().trim().parse::<i64>().unwrap())
            })
            .unwrap_or_else(|| panic!("service {name} has no mw line"))
    };

    let dc = service_mw("dynamic_containment_lf");
    let dm = service_mw("dynamic_moderation_lf");
    let dr = service_mw("dynamic_regulation_lf");
    assert_eq!(
        (dc, dm, dr),
        (1178, 416, 461),
        "FY2025 dynamic LF service volumes moved"
    );
    // 1,594 MW full-at-1s = DC-L + DM-L (the sub-second envelope pair).
    assert_eq!(dc + dm, 1594, "full-at-1s (DC-L + DM-L) headline moved");
    // 2,055 MW held total = all three; must equal the record's [totals].
    assert_eq!(dc + dm + dr, 2055, "held-total arithmetic moved");
    assert_eq!(
        scalar("lf_dynamic_mean_mw"),
        2055,
        "lf_dynamic held-total headline moved"
    );
    // The 2019 baseline comparison figures.
    assert_eq!(
        scalar("comparison_2019_held_mw"),
        2336,
        "2019 held-volume headline moved"
    );
    assert_eq!(
        scalar("comparison_2019_effective_mw"),
        1896,
        "2019 effective-volume headline moved"
    );
}

#[test]
fn pathway_runner_rejects_a_bad_spec_with_exit_2() {
    let dir = out_dir("pathway-bad");
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.toml");
    std::fs::write(
        &bad,
        "schema = \"fes-pathway-v9\"\nname = \"x\"\nfes_edition = \"y\"\n",
    )
    .unwrap();
    let output = grid_cli(&[
        "stability",
        "pathway",
        "--pathway",
        bad.to_str().unwrap(),
        "--out",
        dir.join("out").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("fes-pathway-v1"), "stderr: {stderr}");
}

/// The Module 6 first cut through the CLI: the minimum and zero-period
/// pins must match the grid-stability acceptance pins (inertia_sum.rs).
/// It prints no count of hours below a floor (R3-M7, F-24). Needs the
/// locally built 2024 data pack.
#[test]
fn inertia_finder_reproduces_the_pinned_2024_first_cut_and_prints_no_floor_count() {
    let probe = repo_root().join("data/packs/2024/processed/demand_2024.parquet");
    assert!(
        probe.exists(),
        "2024 data pack is missing ({}) — build the pack first",
        probe.display()
    );
    let out = out_dir("inertia");
    let output = grid_cli(&[
        "stability",
        "inertia",
        "--scenario",
        "scenarios/gb-2024-reference.toml",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in ["inertia.csv", "inertia.parquet", "report.toml"] {
        assert!(out.join(name).exists(), "{name} missing");
    }
    let report = std::fs::read_to_string(out.join("report.toml")).unwrap();
    // The pinned Module 6 numbers (grid-stability/tests/inertia_sum.rs).
    let number = |key: &str| report_value(&report, key).parse::<f64>().unwrap();
    pins::num(
        "gb2024.inertia.min_gva_s",
        number("min_inertia_gva_s"),
        1e-9,
    );
    pins::text(
        "gb2024.inertia.min_at",
        report_value(&report, "min_inertia_at"),
    );
    pins::text(
        "gb2024.inertia.zero_periods",
        report_value(&report, "zero_inertia_periods"),
    );
    // R3-M7 / F-24: counts of hours below an inertia floor are not offered.
    // The same arithmetic is pinned at the library seam
    // (grid-stability/tests/inertia_sum.rs).
    assert!(!report.contains("floor_gva_s"), "report has a floor count");
    assert!(!report.contains("periods_below"), "report has a count");
    assert!(!report.contains("hours_below"), "report has a count");
    let console = String::from_utf8_lossy(&output.stdout);
    assert!(!console.contains("below"), "console has a count: {console}");
    // The unconstrained-dispatch caveat must be carried in the artefact
    // itself, not just the docs.
    assert!(report.contains("UNCONSTRAINED"), "caveat missing");
    // 2024 has synchronous provision; the RS finding line must NOT fire.
    assert_eq!(report_value(&report, "has_synchronous_provision"), "true");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("FINDING"), "stdout: {stdout}");
}

/// F-24: asked for a count of hours below an inertia floor, the command says
/// the count is not offered and names the limit. Both ways of asking.
#[test]
fn asked_for_a_floor_count_the_command_says_it_is_not_offered() {
    for extra in [
        vec!["--floor", "120"],
        vec!["--renewable-scale", "0.5,1.0,2.0"],
    ] {
        let out = out_dir("inertia-refused");
        let mut args = vec![
            "stability",
            "inertia",
            "--scenario",
            "scenarios/gb-2024-reference.toml",
            "--out",
            out.to_str().unwrap(),
        ];
        args.extend(extra.iter().copied());
        let output = grid_cli(&args);
        assert_eq!(output.status.code(), Some(2), "{extra:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("not offered"), "{extra:?}: {stderr}");
        assert!(stderr.contains("F-24"), "{extra:?}: {stderr}");
        assert!(
            !out.join("module6_hours_below_vs_share.csv").exists(),
            "{extra:?}: a sweep file was written"
        );
    }
}
