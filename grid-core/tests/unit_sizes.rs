//! The unit sizes of `reliability-with-breakdowns`: one entry for every
//! dispatchable technology in `plant-availability.toml`, each with a source
//! or an assumption, and a loader that refuses an entry with neither.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_core::unit_sizes::{UNIT_SIZES_REFERENCE_PATH, UnitSizes};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed() -> UnitSizes {
    UnitSizes::load(&root().join(UNIT_SIZES_REFERENCE_PATH)).unwrap()
}

#[test]
fn every_dispatchable_technology_has_a_unit_size() {
    let availability: toml::Table =
        std::fs::read_to_string(root().join("data/reference/plant-availability.toml"))
            .unwrap()
            .parse()
            .unwrap();
    let sizes = committed();
    for tech in availability["availability"].as_table().unwrap().keys() {
        // The Committee's backup fleet has no published unit size: it is the
        // swept assumption, passed in by the caller.
        if tech == "low_carbon_dispatchable" {
            assert!(
                sizes.get(tech).is_none(),
                "the swept fleet is not in the file"
            );
            continue;
        }
        let entry = sizes
            .get(tech)
            .unwrap_or_else(|| panic!("no unit size for {tech}"));
        let mw = entry.size.as_gigawatts() * 1000.0;
        assert!(
            mw > 0.0 && (mw - mw.round()).abs() < 1e-6,
            "{tech}: {mw} MW"
        );
        assert!(!entry.basis.trim().is_empty(), "{tech}");
    }
    assert_eq!(sizes.get("nuclear").unwrap().size.as_gigawatts(), 1.63);
    assert_eq!(sizes.get("beccs").unwrap().size.as_gigawatts(), 0.645);
    assert!(
        sizes
            .get("nuclear")
            .unwrap()
            .basis
            .contains("edfenergy.com")
    );
    assert!(sizes.get("waste").unwrap().basis.contains("assumption"));
}

#[test]
fn an_entry_with_neither_a_source_nor_an_assumption_is_refused() {
    let text =
        |entry: &str| format!("schema = \"unit-sizes-v1\"\n[units.ccgt]\nunit_gw = 0.45\n{entry}");
    assert!(UnitSizes::from_toml_str(&text("")).is_err());
    assert!(
        UnitSizes::from_toml_str(&text("basis = \"assumption\"\n")).is_err(),
        "no reason"
    );
    assert!(
        UnitSizes::from_toml_str(&text("basis = \"assumption\"\nreason = \"typical\"\n")).is_ok()
    );
    let source = "[units.ccgt.source]\npublisher = \"P\"\ntitle = \"T\"\nurl = \"https://x\"\nretrieved = \"2026-12-21\"\n";
    assert!(UnitSizes::from_toml_str(&text(source)).is_ok());
    let thin = "[units.ccgt.source]\npublisher = \"P\"\ntitle = \"\"\nurl = \"https://x\"\nretrieved = \"2026-12-21\"\n";
    assert!(UnitSizes::from_toml_str(&text(thin)).is_err());
    // Both a source and an assumption is two answers.
    let both = format!("basis = \"assumption\"\nreason = \"r\"\n{source}");
    assert!(UnitSizes::from_toml_str(&text(&both)).is_err());
}

#[test]
fn a_wrong_schema_or_size_is_refused() {
    let ok = "basis = \"assumption\"\nreason = \"r\"\n";
    assert!(
        UnitSizes::from_toml_str(&format!("schema = \"x\"\n[units.a]\nunit_gw = 1.0\n{ok}"))
            .is_err()
    );
    for size in ["0.0", "-1.0"] {
        let t = format!("schema = \"unit-sizes-v1\"\n[units.a]\nunit_gw = {size}\n{ok}");
        assert!(UnitSizes::from_toml_str(&t).is_err(), "{size}");
    }
}
