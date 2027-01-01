//! R3-m3 and R3-n2: rounding dust. A sum that should be zero can come out
//! as -1e-14 GW. That must not be written as energy not served below zero,
//! and must not print as "-0.000 TWh".

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Run one committed scenario; give back its standard output and the
/// unserved column of `dispatch.csv`.
fn run(name: &str) -> (String, Vec<f64>) {
    let n = RUNS.fetch_add(1, Ordering::SeqCst);
    let out_dir =
        std::env::temp_dir().join(format!("grid-cli-dust-{}-{n}-{name}", std::process::id()));
    let out = Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["run", "--no-store-rule-table", "--scenario"])
        .arg(repo_root().join("scenarios").join(format!("{name}.toml")))
        .arg("--out")
        .arg(&out_dir)
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{name}");
    let text = std::fs::read_to_string(out_dir.join("dispatch.csv")).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let at = header.iter().position(|h| *h == "unserved_gw").unwrap();
    let unserved = lines
        .map(|l| l.split(',').nth(at).unwrap().parse::<f64>().unwrap())
        .collect();
    std::fs::remove_dir_all(out_dir).unwrap();
    (String::from_utf8_lossy(&out.stdout).into_owned(), unserved)
}

#[test]
fn no_output_file_carries_energy_not_served_below_zero() {
    for name in ["fes2025-ee-2050", "fes2025-ee-2050-central"] {
        let (_, unserved) = run(name);
        let below: Vec<f64> = unserved.iter().copied().filter(|u| *u < 0.0).collect();
        assert!(
            below.is_empty(),
            "{name}: {} half-hours below zero, the lowest {:?}",
            below.len(),
            below.iter().copied().fold(0.0_f64, f64::min)
        );
    }
}

#[test]
fn no_summary_prints_minus_zero_point_zero_zero_zero() {
    for name in ["fes2025-ee-2050", "fes2025-ee-2050-central"] {
        let (stdout, _) = run(name);
        assert!(!stdout.contains("-0.000"), "{name}:\n{stdout}");
    }
}
