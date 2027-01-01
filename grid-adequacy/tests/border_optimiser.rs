//! Every border settled at once (`border-optimiser`;
//! `dispatch.flow_signal = "joint"`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_adequacy::{MultiZoneRunResult, load_multi_zone_inputs, run_multi, scenario_for_year};
use grid_core::scenario::{FlowSignal, Scenario};
use grid_core::units::Power;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn joint(mut scenario: Scenario, year: i32) -> Scenario {
    scenario.dispatch.flow_signal = FlowSignal::Joint;
    scenario_for_year(&scenario, year).unwrap()
}

/// A file that already holds one year, under the joint rule.
fn load_whole(name: &str) -> Scenario {
    let mut scenario = Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap();
    scenario.dispatch.flow_signal = FlowSignal::Joint;
    scenario
}

fn load(name: &str, year: i32) -> Scenario {
    joint(
        Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap(),
        year,
    )
}

fn dispatch(scenario: &Scenario) -> MultiZoneRunResult {
    let inputs = load_multi_zone_inputs(scenario, &root()).unwrap();
    run_multi(scenario, &inputs).unwrap()
}

/// Net energy a link carried over the run, GWh (half-hourly periods).
fn net_gwh(home_end: &[Power]) -> f64 {
    home_end.iter().map(|p| p.as_gigawatts()).sum::<f64>() * 0.5
}

/// The largest difference between two runs, GWh over the year: every
/// link's net flow, and every zone's curtailment, unserved energy and
/// thermal generation. `rename` maps a zone id of the first run to its id
/// in the second.
fn largest_difference(
    first: &MultiZoneRunResult,
    second: &MultiZoneRunResult,
    rename: impl Fn(&str) -> String,
) -> (String, f64) {
    let mut worst = (String::new(), 0.0_f64);
    let mut note = |what: String, moved: f64| {
        if moved.abs() > worst.1.abs() {
            worst = (what, moved);
        }
    };
    for link in &first.links {
        let other = second.links.iter().find(|l| l.name == link.name).unwrap();
        note(
            format!("link {}", link.name),
            net_gwh(&link.home_end) - net_gwh(&other.home_end),
        );
    }
    for zone in &first.zones {
        let other = second.zone(&rename(zone.id.as_str())).unwrap();
        let (a, b) = (&zone.result, other);
        note(
            format!("{} curtailment", zone.id),
            a.total_curtailment().as_gigawatt_hours() - b.total_curtailment().as_gigawatt_hours(),
        );
        note(
            format!("{} unserved", zone.id),
            a.total_unserved().as_gigawatt_hours() - b.total_unserved().as_gigawatt_hours(),
        );
        for (unit, other_unit) in a.thermal.iter().zip(&b.thermal) {
            note(
                format!("{} {}", zone.id, unit.tech.as_str()),
                net_gwh(&unit.power) - net_gwh(&other_unit.power),
            );
        }
    }
    worst
}

/// Requirement "Renaming or reordering zones and links changes nothing",
/// scenario "Zones are renamed". Under `joint_surplus` this renaming moves
/// 1,109 GWh across B4 (second blind review, F-03).
#[test]
fn renaming_zones_changes_nothing() {
    let path = root().join("scenarios/cp2030-3zone-2024wire.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let renamed_text = text
        .replace("\"NSCO\"", "\"ZN\"")
        .replace("\"RGB\"", "\"AAA\"");
    assert_ne!(renamed_text, text);
    let written = load("cp2030-3zone-2024wire", 2010);
    let renamed = joint(Scenario::from_toml_str(&renamed_text).unwrap(), 2010);
    let (what, moved) =
        largest_difference(&dispatch(&written), &dispatch(&renamed), |id| match id {
            "NSCO" => "ZN".to_owned(),
            "RGB" => "AAA".to_owned(),
            other => other.to_owned(),
        });
    assert!(moved.abs() < 1e-3, "{what}: {moved} GWh");
}

/// Requirement "Renaming or reordering zones and links changes nothing",
/// scenario "Zones and links are reordered". Under the default rule the
/// order of zones moves the 2024 B6 flow from 10.3 to 4.2 TWh (second
/// blind review, F-02). The five-zone file has links with losses.
#[test]
fn reordering_zones_and_links_changes_nothing() {
    for (name, written) in [
        ("cp2030-3zone-2024wire", load("cp2030-3zone-2024wire", 2010)),
        ("gb-2024-3zone", load_whole("gb-2024-3zone")),
        ("gb-2024-5zone", load_whole("gb-2024-5zone")),
    ] {
        let mut reordered = written.clone();
        reordered.links.reverse();
        reordered.zones.reverse();
        let mut rotated = written.clone();
        rotated.links.rotate_left(1);
        rotated.zones.rotate_left(1);
        let first = dispatch(&written);
        for other in [reordered, rotated] {
            let (what, moved) = largest_difference(&first, &dispatch(&other), str::to_owned);
            assert!(moved.abs() < 1e-3, "{name}, {what}: {moved} GWh");
        }
    }
}

/// Requirement "All borders are settled at once", scenario "With unlimited
/// wires the zones behave as one". One zone never throws surplus away while
/// it burns fuel or leaves demand unserved, so with unlimited wires no
/// zone may do the one while another does the other, in any half-hour.
/// (Nuclear is left out: its minimum output runs whatever happens.)
///
/// Against the one-zone file the year's curtailment is within 1% and
/// unserved energy is the same. Gas is not compared with it: that file's
/// wind is one GB trace and this one's is three zonal traces, the same
/// energy over the year but not hour by hour, so in 1990 three zones burn
/// 322 GWh less gas (1.4%) and throw away 324 GWh less wind.
#[test]
fn with_unlimited_wires_the_zones_behave_as_one() {
    let total = |result: &MultiZoneRunResult, of: &dyn Fn(&grid_adequacy::RunResult) -> f64| {
        result.zones.iter().map(|z| of(&z.result)).sum::<f64>()
    };
    let curtailment = |r: &grid_adequacy::RunResult| r.total_curtailment().as_gigawatt_hours();
    let unserved = |r: &grid_adequacy::RunResult| r.total_unserved().as_gigawatt_hours();
    for year in [1990, 2010, 2024] {
        // Stores serve only their own zone, so under `cycling` (what the files
        // name since R3-C2) three zones differ from one by more than the 1%
        // allowed here. The check is about the border rule: idle stores.
        let mut one_zone = load("cp2030-gb-copperplate", year);
        one_zone.dispatch.policy = grid_core::scenario::DispatchPolicyKind::RuleBased;
        let one_zone = dispatch(&one_zone);
        let mut unlimited = load("cp2030-3zone-plannedwire", year);
        unlimited.dispatch.policy = grid_core::scenario::DispatchPolicyKind::RuleBased;
        for link in &mut unlimited.links {
            link.capacity_gw = Power::gigawatts(1e4);
            link.reverse_capacity_gw = None;
            link.capability_trace = None;
        }
        let zones = dispatch(&unlimited);

        let mut wasted_gwh = 0.0;
        for t in 0..zones.zones[0].result.periods() {
            let (mut thrown_away, mut needed) = (0.0, 0.0);
            for zone in &zones.zones {
                let r = &zone.result;
                thrown_away += r.curtailment[t].as_gigawatts();
                needed += r.unserved[t].as_gigawatts();
                for unit in r.thermal.iter().filter(|u| u.tech.as_str() != "nuclear") {
                    needed += unit.power[t].as_gigawatts();
                }
            }
            wasted_gwh += f64::min(thrown_away, needed) * 0.5;
        }
        assert!(
            wasted_gwh < 1e-6,
            "{year}: {wasted_gwh} GWh thrown away in one zone while another burnt fuel or was short"
        );

        let (one, three) = (total(&one_zone, &curtailment), total(&zones, &curtailment));
        assert!(
            (three / one - 1.0).abs() < 0.01,
            "{year} curtailment: {three} GWh in three zones against {one} in one"
        );
        assert!(
            (total(&zones, &unserved) - total(&one_zone, &unserved)).abs() < 1.0,
            "{year} unserved: {} GWh against {}",
            total(&zones, &unserved),
            total(&one_zone, &unserved)
        );
    }
}

/// Requirement "All borders are settled at once", scenario "No zone is
/// short while spare plant can reach it", seen from the other side: no
/// zone sends power to a zone that is less short than itself (first
/// hostile review, M-18: a zone short while it exports).
#[test]
fn no_zone_exports_to_a_zone_less_short_than_itself() {
    let result = dispatch(&load_whole("gb-2024-5zone"));
    let short = |zone: &str, t: usize| {
        let r = result.zone(zone).unwrap();
        r.unserved[t].as_gigawatts() / r.demand[t].as_gigawatts()
    };
    let mut wrong_way_gwh = 0.0;
    for link in &result.links {
        for (t, sent) in link.home_end.iter().enumerate() {
            let sent = sent.as_gigawatts();
            let (exporter, importer) = if sent < 0.0 {
                (link.from.as_str(), link.to.as_str())
            } else {
                (link.to.as_str(), link.from.as_str())
            };
            if sent.abs() > 1e-9 && short(exporter, t) > short(importer, t) + 1e-9 {
                wrong_way_gwh += sent.abs() * 0.5;
            }
        }
    }
    assert!(
        wrong_way_gwh < 1e-6,
        "{wrong_way_gwh} GWh sent by a zone shorter than the one it sent to"
    );
}

/// Requirement "Ties are shared in equal proportions", scenario "Two
/// surplus zones behind one full wire". In every half-hour of the Clean
/// Power 2030 file in which both Scottish zones throw wind away and the
/// wire between them (B4) has room, they throw away the same fraction of
/// their weather-driven output.
#[test]
fn zones_behind_a_full_wire_curtail_in_equal_fractions() {
    let scenario = load("cp2030-3zone-2024wire", 2010);
    let b4 = scenario
        .links
        .iter()
        .find(|l| l.name.as_deref() == Some("B4"))
        .unwrap();
    let (forward, reverse) = (
        b4.capacity_gw.as_gigawatts(),
        b4.reverse_capacity_gw
            .unwrap_or(b4.capacity_gw)
            .as_gigawatts(),
    );
    let result = dispatch(&scenario);
    let link = result.links.iter().find(|l| l.name == "B4").unwrap();
    let flow = &link.home_end;
    // B4's forward limit moves from one half-hour to the next.
    let limits = link.capability.as_ref().map(|c| &c.forward);
    let fraction = |zone: &str, t: usize| {
        let r = result.zone(zone).unwrap();
        let weather: f64 = r.renewables.iter().map(|u| u.power[t].as_gigawatts()).sum();
        (r.curtailment[t].as_gigawatts(), weather)
    };
    let (mut both, mut worst) = (0_usize, 0.0_f64);
    for (t, sent) in flow.iter().enumerate() {
        // Home end: negative when the home zone (NSCO) sends.
        let sent = -sent.as_gigawatts();
        let forward = limits.map_or(forward, |l| l[t].as_gigawatts());
        let room = sent < forward - 1e-9 && sent > -reverse + 1e-9;
        let ((north, north_wind), (south, south_wind)) = (fraction("NSCO", t), fraction("SSCO", t));
        if room && north > 1e-9 && south > 1e-9 {
            both += 1;
            worst = worst.max((north / north_wind - south / south_wind).abs());
        }
    }
    assert!(
        both > 100,
        "only {both} half-hours with both zones curtailing"
    );
    assert!(
        worst < 1e-9,
        "fractions differ by {worst} over {both} half-hours"
    );
}
