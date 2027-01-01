//! Clean Power 2030: the planned wires carry the outages today's wires do
//! (second hostile review, F-19).
//!
//! "Today's wires" runs on the limits NESO set on the two Scottish
//! boundaries in 2024, outages included. "Planned wires" ran at the 2030
//! planning capability in every half-hour, so the comparison credited the
//! new wires with the removal of every outage. The planned wires now carry
//! today's limit times the ratio of the planning capabilities
//! (`scripts/cp2030-planned-limits/build.py`); planned wires at 100% are
//! kept, and pinned here, as the best case.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use grid_adequacy::{curtailment_by_import_rule_multi, load_multi_zone_inputs, scenario_for_year};
use grid_core::scenario::{DispatchPolicyKind, Scenario};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scenario(name: &str) -> Scenario {
    Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap()
}

/// Planning capability, 2030 over 2024, GW: B4 then B6 (the scenarios'
/// link order).
const RATIOS: [f64; 2] = [7.313 / 4.0, 15.354 / 6.7];

#[test]
fn the_planned_wires_carry_the_outages_todays_wires_do() {
    let limits = |name: &str| {
        load_multi_zone_inputs(&scenario(name), &root())
            .unwrap()
            .link_capabilities
    };
    let today = limits("cp2030-3zone-2024wire");
    let planned = limits("cp2030-3zone-plannedwire");
    for (link, ratio) in RATIOS.iter().enumerate() {
        let today = today[link].as_ref().expect("today's limits are observed");
        let planned = planned[link]
            .as_ref()
            .expect("the planned wires have limits with outages in them");
        assert_eq!(today.forward.len(), 701_280, "1985 to 2024");
        assert_eq!(today.observed, planned.observed);
        for (t, (a, b)) in today.forward.iter().zip(&planned.forward).enumerate() {
            let want = a.as_gigawatts() * ratio;
            assert!(
                (b.as_gigawatts() - want).abs() < 1e-6,
                "link {link}, half-hour {t}: {} GW against {want}",
                b.as_gigawatts()
            );
        }
    }
}

/// The best case, kept beside the committed one: the planned wires at
/// their planning capability in every half-hour. Wind thrown away, the
/// forty-year mean with stores cycling and a surplus exported, falls in
/// the order today's wires, planned wires with outages, planned wires at
/// 100%, no limits.
#[test]
fn planned_wires_at_full_capability_are_pinned_as_the_best_case() {
    let mut base = scenario("cp2030-3zone-plannedwire");
    for link in &mut base.links {
        link.capability_trace = None;
    }
    base.dispatch.policy = DispatchPolicyKind::Cycling;
    let years: Vec<i32> = (1985..=2024).collect();
    let by_year: Vec<f64> = years
        .par_iter()
        .map(|&year| {
            let scenario = scenario_for_year(&base, year).unwrap();
            let inputs = load_multi_zone_inputs(&scenario, &root()).unwrap();
            let range = curtailment_by_import_rule_multi(&scenario, &inputs)
                .unwrap()
                .expect("the scenario trades");
            range.export_in_surplus.as_gigawatt_hours() / 1000.0
        })
        .collect();
    let at_full = by_year.iter().sum::<f64>() / by_year.len() as f64;
    pins::num(
        "cp2030.plannedwire_no_outages.cycling.curtailment_twh.export_in_surplus",
        at_full,
        1e-6,
    );
    let pinned = |case: &str| {
        pins::value(&format!(
            "cp2030.{case}.cycling.curtailment_twh.export_in_surplus"
        ))
    };
    let (today, planned, none) = (
        pinned("2024wire"),
        pinned("plannedwire"),
        pinned("copperplate"),
    );
    assert!(
        today >= planned && planned >= at_full && at_full >= none,
        "today's wires {today}, planned with outages {planned}, planned at 100% {at_full}, \
         no limits {none}"
    );
}
