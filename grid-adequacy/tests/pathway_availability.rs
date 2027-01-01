//! R3-M3 (one part): in every pathway file, a plant that has a NESO
//! availability figure carries that figure. A plant left without one is
//! read as available 100% of the time. That once gave the Clean Power 2030
//! files 3.3 GW more gas than the other pathway files had.
//!
//! "Pathway files" are the Future Energy Scenarios files, the Climate
//! Change Committee files (and their cross-check variants) and the three
//! Clean Power 2030 files. The 2024 files are outturn checks and are not
//! held to this.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn pathway_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(repo_root().join("scenarios"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            name.ends_with(".toml")
                && ["fes2025-", "ccc-cb7-", "xval-ccc-", "cp2030-"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix))
        })
        .collect();
    files.sort();
    files
}

fn neso_figures() -> toml::Table {
    let text = std::fs::read_to_string(repo_root().join("data/reference/plant-availability.toml"))
        .unwrap();
    text.parse::<toml::Table>().unwrap()["availability"]
        .as_table()
        .unwrap()
        .clone()
}

#[test]
fn the_pathway_files_are_found() {
    let names: Vec<String> = pathway_files()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for expected in [
        "cp2030-gb-copperplate.toml",
        "cp2030-3zone-2024wire.toml",
        "cp2030-3zone-plannedwire.toml",
        "fes2025-ee-2050.toml",
        "ccc-cb7-bp-2050.toml",
    ] {
        assert!(names.iter().any(|n| n == expected), "{expected} missing");
    }
}

#[test]
fn every_plant_with_a_neso_figure_carries_it_in_every_pathway_file() {
    let neso = neso_figures();
    let mut faults = Vec::new();
    for path in pathway_files() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let scenario = std::fs::read_to_string(&path)
            .unwrap()
            .parse::<toml::Table>()
            .unwrap();
        for zone in scenario["zones"].as_array().unwrap() {
            let zone_id = zone["id"].as_str().unwrap();
            for entry in zone["fleet"].as_array().unwrap() {
                let tech = entry["technology"].as_str().unwrap();
                let Some(figure) = neso.get(tech).and_then(toml::Value::as_float) else {
                    continue;
                };
                let carried = entry
                    .get("availability")
                    .and_then(|a| a.get("flat"))
                    .and_then(toml::Value::as_float);
                if carried != Some(figure) {
                    faults.push(format!(
                        "{name}, zone {zone_id}, {tech}: carries {carried:?}, NESO figure {figure}"
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
