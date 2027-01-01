//! M-17: the order in which a scenario lists its `[[links]]` is not
//! physics, so it must not move a result. Reversing the five-zone list
//! used to move GB net imports by 2.3 TWh and flip the sign of the
//! GB-Ireland flow.
//!
//! Every committed multi-zone scenario is run as written, with its links
//! reversed, and with them rotated by one. Results must agree to a watt-
//! hour-scale tolerance (parallel links are summed in list order, so the
//! last bits may differ).
//!
//! What this does NOT show: that the clearing order is right. Borders are
//! still cleared one after another, now in an order fixed by the zones.
//! Joint clearing is a method change (openspec, C-05 and C-06).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use grid_adequacy::{MultiZoneRunResult, RunResult, load_multi_zone_inputs, run_multi};
use grid_core::scenario::Scenario;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Annual figures in TWh, keyed by what they are.
fn totals(result: &MultiZoneRunResult) -> BTreeMap<String, f64> {
    let twh = |gwh: f64| gwh / 1000.0;
    let mut out = BTreeMap::new();
    for zone in &result.zones {
        let r = &zone.result;
        out.insert(
            format!("{} unserved", zone.id),
            twh(r.total_unserved().as_gigawatt_hours()),
        );
        out.insert(
            format!("{} curtailment", zone.id),
            twh(r.total_curtailment().as_gigawatt_hours()),
        );
        for series in &r.thermal {
            out.insert(
                format!("{} {}", zone.id, series.tech),
                twh(RunResult::total_energy(&series.power).as_gigawatt_hours()),
            );
        }
    }
    for link in &result.links {
        out.insert(
            format!("link {}", link.name),
            twh(RunResult::total_energy(&link.home_end).as_gigawatt_hours()),
        );
    }
    out
}

fn assert_link_order_is_immaterial(rel: &str) {
    let root = repo_root();
    let scenario = Scenario::load(&root.join(rel)).unwrap();
    let totals_of = |scenario: &Scenario| {
        let inputs = load_multi_zone_inputs(scenario, &root).unwrap();
        totals(&run_multi(scenario, &inputs).unwrap())
    };
    let as_written = totals_of(&scenario);

    let mut reversed = scenario.clone();
    reversed.links.reverse();
    let mut rotated = scenario.clone();
    rotated.links.rotate_left(1);

    for (what, variant) in [("reversed", reversed), ("rotated", rotated)] {
        let got = totals_of(&variant);
        assert_eq!(got.len(), as_written.len());
        let moved: Vec<String> = as_written
            .iter()
            .filter(|(key, twh)| (got[*key] - **twh).abs() > 1e-6)
            .map(|(key, twh)| format!("{key}: {twh:.3} -> {:.3} TWh", got[key]))
            .collect();
        assert!(moved.is_empty(), "{rel}, links {what}: {moved:#?}");
    }
}

#[test]
fn link_order_does_not_move_the_2024_two_and_three_zone_results() {
    assert_link_order_is_immaterial("scenarios/gb-2024-2zone.toml");
    assert_link_order_is_immaterial("scenarios/gb-2024-3zone.toml");
}

#[test]
fn link_order_does_not_move_the_2024_five_zone_results() {
    assert_link_order_is_immaterial("scenarios/gb-2024-5zone.toml");
}

#[test]
fn link_order_does_not_move_the_2024_eight_zone_results() {
    assert_link_order_is_immaterial("scenarios/gb-2024-8zone.toml");
}

#[test]
fn link_order_does_not_move_the_cp2030_results() {
    assert_link_order_is_immaterial("scenarios/cp2030-3zone-2024wire.toml");
    assert_link_order_is_immaterial("scenarios/cp2030-3zone-plannedwire.toml");
}
