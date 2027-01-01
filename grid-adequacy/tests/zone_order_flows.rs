//! R3-C3, mark 2: the order the zones are listed in is not physics, so for
//! every committed multi-zone scenario file that is offered flows, listing the
//! zones in reverse order must move each link's yearly flow by less than
//! 1 GWh.
//!
//! The test finds the files itself: every `scenarios/*.toml` with more than
//! one zone. A file whose links form a loop is refused flows (the command
//! line offers none; `docs/10-limits.md`) and is left out of the first test;
//! the second test shows the check can fail, on that file. A new multi-zone
//! file is picked up without anyone remembering. The first test fails if it
//! finds no file to check.
//!
//! Each file is run for its own year. A file with a longer record (the Clean
//! Power 2030 files hold forty years) is run for the last year of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use grid_adequacy::{
    RunResult, links_form_a_loop, load_multi_zone_inputs, run_multi, scenario_for_year,
};
use grid_core::scenario::Scenario;

const ONE_GWH: f64 = 1.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every committed multi-zone scenario file, with its name.
fn multi_zone_files() -> Vec<(String, Scenario)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root().join("scenarios")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let scenario = Scenario::load(&path).unwrap();
        if scenario.zones.len() > 1 {
            found.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                scenario,
            ));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// The scenario for one year: its own, or the last year of a longer record.
fn for_its_year(scenario: &Scenario) -> Scenario {
    let year = |text: &str| text[..4].parse::<i32>().unwrap();
    if year(&scenario.horizon.start) == year(&scenario.horizon.end) {
        scenario.clone()
    } else {
        scenario_for_year(scenario, year(&scenario.horizon.end)).unwrap()
    }
}

/// Each link's yearly flow, GWh, by link name.
fn yearly_flows(scenario: &Scenario) -> BTreeMap<String, f64> {
    let inputs = load_multi_zone_inputs(scenario, &root()).unwrap();
    let result = run_multi(scenario, &inputs).unwrap();
    result
        .links
        .iter()
        .map(|link| {
            (
                link.name.clone(),
                RunResult::total_energy(&link.home_end).as_gigawatt_hours(),
            )
        })
        .collect()
}

/// The largest move of any link's yearly flow when the zones are listed in
/// reverse, GWh, with the link's name.
fn largest_move_when_zones_are_reversed(scenario: &Scenario) -> (String, f64) {
    let as_written = for_its_year(scenario);
    let mut reversed = as_written.clone();
    reversed.zones.reverse();
    let (a, b) = (yearly_flows(&as_written), yearly_flows(&reversed));
    assert_eq!(a.len(), b.len());
    assert!(!a.is_empty(), "the file has no links");
    a.iter()
        .map(|(name, flow)| (name.clone(), (flow - b[name]).abs()))
        .fold((String::new(), 0.0), |worst, now| {
            if now.1 > worst.1 { now } else { worst }
        })
}

#[test]
fn listing_the_zones_in_reverse_moves_no_link_by_a_gigawatt_hour_where_flows_are_offered() {
    let all = multi_zone_files();
    let offered: Vec<_> = all
        .iter()
        .filter(|(_, scenario)| !links_form_a_loop(scenario))
        .collect();
    assert!(
        !offered.is_empty(),
        "no committed multi-zone file is offered flows: the test has nothing to check"
    );
    let mut failures = Vec::new();
    for (name, scenario) in &offered {
        let (link, moved) = largest_move_when_zones_are_reversed(scenario);
        println!("{name}: largest move {moved:.3e} GWh ({link})");
        if moved >= ONE_GWH {
            failures.push(format!("{name}: link {link} moved by {moved} GWh"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_files_with_a_loop_are_the_ones_the_command_line_refuses_flows() {
    let looped: Vec<String> = multi_zone_files()
        .into_iter()
        .filter(|(_, scenario)| links_form_a_loop(scenario))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(looped, ["gb-2024-8zone.toml"]);
}

/// The check can fail: on the eight-zone file, which has a loop and is run by
/// the rule that goes border by border, reversing the zones moves a link by
/// far more than a gigawatt-hour (the third review found B6 at 11.5 TWh
/// against 5.8 TWh).
#[test]
fn the_same_check_fails_on_the_eight_zone_file_which_is_why_it_is_refused() {
    let all = multi_zone_files();
    let (_, eight) = all
        .iter()
        .find(|(name, _)| name == "gb-2024-8zone.toml")
        .unwrap();
    let (link, moved) = largest_move_when_zones_are_reversed(eight);
    println!("gb-2024-8zone.toml: largest move {moved:.1} GWh ({link})");
    assert!(moved > 100.0 * ONE_GWH, "{link} moved by only {moved} GWh");
}
