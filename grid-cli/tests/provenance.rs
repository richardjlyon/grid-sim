//! M-13: both halves of the reproducibility identity are checked, not
//! assumed. Inputs no manifest pins are refused unless the caller says
//! otherwise, and then stamped; the engine hash is a real commit.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The 2024 reference scenario with its demand file copied outside the
/// pack tree: same bytes, but nothing pins them.
fn unpinned_scenario(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let demand = dir.join("demand.parquet");
    let pinned = "data/packs/2024/processed/demand_2024.parquet";
    std::fs::copy(repo_root().join(pinned), &demand).unwrap();
    let text = std::fs::read_to_string(repo_root().join("scenarios/gb-2024-reference.toml"))
        .unwrap()
        .replace(pinned, demand.to_str().unwrap());
    let path = dir.join("unpinned.toml");
    std::fs::write(&path, text).unwrap();
    path
}

fn run_scenario(scenario: &Path, out: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grid-cli"))
        .args(["run", "--no-store-rule-table", "--scenario"])
        .arg(scenario)
        .arg("--out")
        .arg(out)
        .args(extra)
        .current_dir(repo_root())
        .output()
        .unwrap()
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("grid-cli-provenance-{}-{name}", std::process::id()))
}

#[test]
fn an_input_no_manifest_pins_is_refused() {
    let dir = scratch("refused");
    let scenario = unpinned_scenario(&dir);
    let out_dir = dir.join("out");
    let out = run_scenario(&scenario, &out_dir, &[]);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "stderr: {err}");
    assert!(err.contains("demand.parquet"), "{err}");
    assert!(err.contains("--allow-unpinned-inputs"), "{err}");
    assert!(!out_dir.exists(), "a refused run must write nothing");
}

#[test]
fn an_allowed_unpinned_input_is_stamped_in_the_artefacts() {
    let dir = scratch("stamped");
    let scenario = unpinned_scenario(&dir);
    let out_dir = dir.join("out");
    let out = run_scenario(&scenario, &out_dir, &["--allow-unpinned-inputs"]);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "stderr: {err}");
    assert!(err.contains("demand.parquet"), "warning missing: {err}");
    for artefact in ["summary.toml", "dispatch.csv"] {
        let text = std::fs::read_to_string(out_dir.join(artefact)).unwrap();
        let line = text.lines().find(|l| l.contains("demand.parquet")).unwrap();
        assert!(line.contains("UNPINNED"), "{artefact}: {line}");
    }
}

/// A heated-and-electrified scenario reads the vehicle reference file and
/// temperature trace; both belong in the list of inputs.
#[test]
fn vehicle_inputs_are_in_the_data_file_list() {
    let scenario = repo_root().join("scenarios/royal-society-37y-heated.toml");
    let text = std::fs::read_to_string(&scenario).unwrap();
    let dir = scratch("ev");
    std::fs::create_dir_all(&dir).unwrap();
    // One weather year is enough to see the header.
    let with_ev = text.replacen(
        "\n[zones.demand.heating] ",
        "\n[zones.demand.ev]\nannual_energy_twh = 10.0\n\
         temperature_trace = { path = \"data/weather/gb_t2m_pop.parquet\", column = \"t2m_pop\" }\n\
         segments = [{ share = 1.0, profile = \"dumb\" }]\n\n[zones.demand.heating] ",
        1,
    );
    assert!(with_ev != text, "fixture anchor moved");
    let path = dir.join("ev.toml");
    std::fs::write(&path, with_ev).unwrap();
    let out_dir = dir.join("out");
    let out = run_scenario(&path, &out_dir, &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let summary = std::fs::read_to_string(out_dir.join("summary.toml")).unwrap();
    assert!(
        summary.contains(grid_core::ev::EV_FLEET_REFERENCE_PATH),
        "vehicle reference missing from the recorded inputs"
    );
}

/// The embedded engine hash is a 40-character commit, optionally marked
/// dirty; never the `unknown` fallback.
#[test]
fn the_engine_hash_is_a_commit() {
    let hash = env!("GRID_ENGINE_GIT_HASH");
    let commit = hash.strip_suffix("-dirty").unwrap_or(hash);
    assert!(
        commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()),
        "engine_git_hash is {hash:?}: git failed when this binary was built"
    );
}

/// F-36: the stamp is rebuilt when the locked dependencies or a reference
/// file change, and a copy with no Git can name its version from a file.
#[test]
fn the_build_stamp_is_rebuilt_when_the_lock_or_a_reference_file_changes() {
    let script =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("build.rs")).unwrap();
    for watched in ["../Cargo.lock", "../data/reference", "../ENGINE_VERSION"] {
        let line = format!("cargo:rerun-if-changed={watched}");
        assert!(script.contains(&line), "build.rs does not watch {watched}");
    }
}

/// F-36: a run's summary gives a SHA-256 for each reference file it read,
/// in a table of their own.
#[test]
fn the_summary_records_a_digest_for_each_reference_file_the_run_read() {
    let dir = scratch("reffiles");
    std::fs::create_dir_all(&dir).unwrap();
    let out_dir = dir.join("out");
    let scenario = repo_root().join("scenarios/gb-2024-reference.toml");
    let out = run_scenario(&scenario, &out_dir, &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let summary: toml::Table =
        toml::from_str(&std::fs::read_to_string(out_dir.join("summary.toml")).unwrap()).unwrap();
    let table = summary["metadata"]["reference_files"].as_table().unwrap();
    let prices = std::fs::read(repo_root().join("data/reference/prices-2024.toml")).unwrap();
    let expected = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&prices));
    assert_eq!(
        table["data/reference/prices-2024.toml"].as_str(),
        Some(expected.as_str())
    );
    // Only reference files, and only those the run read.
    assert!(
        table.keys().all(|k| k.starts_with("data/reference/")),
        "{table:?}"
    );
    assert!(
        !table.contains_key("data/reference/costs-gb.toml"),
        "{table:?}"
    );
}
