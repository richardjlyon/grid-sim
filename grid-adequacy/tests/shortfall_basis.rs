//! Every adequacy scenario's shortfall, pinned under both storage rules
//! (`storage-and-must-run-dispatch`): no figure may be quoted under one
//! alone.

#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

#[path = "common/pins.rs"]
mod pins;

use std::path::PathBuf;

use grid_adequacy::{GB_RELIABILITY_STANDARD, load_run_inputs, shortfall_under_both_rules};
use grid_core::scenario::{AvailabilitySpec, Scenario};
use grid_core::units::PerUnit;

const SCENARIOS: [(&str, &str); 8] = [
    ("ccc2035_2024weather", "ccc-cb7-bp-2035"),
    ("ccc2050_2024weather", "ccc-cb7-bp-2050"),
    ("ccc2050_unheated_40y", "ccc-cb7-bp-2050-40y"),
    ("ccc2050_heated_40y", "ccc-cb7-bp-2050-40y-heated"),
    ("fes2035_2024weather", "fes2025-ee-2035"),
    ("fes2050_2024weather", "fes2025-ee-2050"),
    ("cp2030_one_zone_40y", "cp2030-gb-copperplate"),
    ("today_40y", "gb-2024-fleet-40y"),
];

#[test]
fn shortfall_is_pinned_under_both_storage_rules() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    for (name, file) in SCENARIOS {
        let scenario = Scenario::load(&root.join(format!("scenarios/{file}.toml"))).unwrap();
        let inputs = load_run_inputs(&scenario, &root).unwrap();
        let both = shortfall_under_both_rules(&scenario, &inputs).unwrap();
        for (rule, s) in [("surplus_only", both.surplus_only), ("top_up", both.top_up)] {
            let key = |field: &str| format!("shortfall.{name}.{rule}.{field}");
            pins::num(&key("unserved_gwh"), s.unserved.as_gigawatt_hours(), 1e-6);
            pins::num(
                &key("hours_per_year"),
                s.time_short_per_year.as_hours(),
                1e-9,
            );
            pins::num(&key("largest_gw"), s.largest.as_gigawatts(), 1e-9);
        }
        assert!(
            both.top_up.unserved.as_gigawatt_hours()
                <= both.surplus_only.unserved.as_gigawatt_hours() + 1e-6,
            "{name}: topping up made the shortfall worse"
        );
    }
}

/// Every thermal plant in a scenario that answers an adequacy question runs
/// at NESO's published availability, not at 100%
/// (`outages-and-reliability-standard`).
#[test]
fn adequacy_scenarios_use_the_published_availability() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let text =
        std::fs::read_to_string(root.join("data/reference/plant-availability.toml")).unwrap();
    let reference: toml::Table = toml::from_str(&text).unwrap();
    for field in ["publisher", "url", "licence", "sha256"] {
        assert!(
            reference["source"].get(field).is_some(),
            "source lacks {field}"
        );
    }
    assert_eq!(
        reference["standard"]["hours_per_year"].as_float(),
        Some(GB_RELIABILITY_STANDARD.as_hours())
    );
    // Clean Power 2030 keeps its observed 2024 profiles: it is quoted for
    // curtailment and never falls short.
    for (_, file) in SCENARIOS.iter().filter(|(_, f)| !f.starts_with("cp2030")) {
        let scenario = Scenario::load(&root.join(format!("scenarios/{file}.toml"))).unwrap();
        for entry in &scenario.zones[0].fleet {
            let tech = entry.technology.as_str();
            let Some(published) = reference["availability"].get(tech) else {
                assert!(
                    entry.capacity_factor_trace.is_some() || tech == "hydro",
                    "{file}: no published availability for {tech}"
                );
                continue;
            };
            assert_eq!(
                entry.availability,
                Some(AvailabilitySpec::Flat {
                    flat: PerUnit::new(published.as_float().unwrap())
                }),
                "{file}: {tech}"
            );
        }
    }
}
