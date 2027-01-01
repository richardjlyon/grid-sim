//! The capacity bridge: what changes between two scenarios' fleets.
//!
//! A bridge is the answer to "what would have to be built, and what
//! retired, to get from this system to that one" — the orienting figure
//! every study needs before it reports what the second system does.
//!
//! The properties that matter are arithmetic, and they are asserted
//! here because a bridge that does not close is a bridge that quietly
//! loses a technology.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use grid_core::analysis::{BridgeKind, capacity_bridge};
use grid_core::scenario::Scenario;

fn scenario(fleet: &[(&str, f64)]) -> Scenario {
    let units: String = fleet
        .iter()
        .map(|(tech, gw)| format!("[[zones.fleet]]\ntechnology = \"{tech}\"\ncapacity_gw = {gw}\n"))
        .collect();
    let text = format!(
        r#"
schema_version = 11
name = "test"
[horizon]
start = "2020-01-01T00:00:00Z"
end   = "2020-01-01T23:30:00Z"
weather_years = [2020]
[[zones]]
id = "GB"
[zones.demand]
base_profile = "unused.parquet"
column = "demand"
annual_scale = 1.0
{units}
[dispatch]
policy = "rule_based"
"#
    );
    Scenario::from_toml_str(&text).expect("test scenario parses")
}

#[test]
fn the_bridge_closes() {
    let from = scenario(&[("ccgt", 30.0), ("coal", 2.0), ("offshore_wind", 14.7)]);
    let to = scenario(&[("offshore_wind", 125.0), ("nuclear", 11.0)]);
    let bridge = capacity_bridge(&from, &to);

    let sum: f64 = bridge
        .steps
        .iter()
        .map(|s| s.change_gw.as_gigawatts())
        .sum();
    let closes = bridge.from_total.as_gigawatts() + sum;
    assert!(
        (closes - bridge.to_total.as_gigawatts()).abs() < 1e-9,
        "bridge does not close: {} + {} != {}",
        bridge.from_total.as_gigawatts(),
        sum,
        bridge.to_total.as_gigawatts()
    );
}

#[test]
fn additions_come_first_and_largest_first() {
    let from = scenario(&[("ccgt", 30.0), ("coal", 2.0), ("offshore_wind", 14.7)]);
    let to = scenario(&[
        ("offshore_wind", 125.0),
        ("solar", 106.4),
        ("nuclear", 11.0),
    ]);
    let bridge = capacity_bridge(&from, &to);

    let kinds: Vec<BridgeKind> = bridge.steps.iter().map(|s| s.kind).collect();
    let first_retire = kinds
        .iter()
        .position(|k| *k == BridgeKind::Retire)
        .expect("something retires");
    assert!(
        kinds[..first_retire].iter().all(|k| *k == BridgeKind::Add),
        "additions and retirements are interleaved"
    );

    let adds: Vec<f64> = bridge
        .steps
        .iter()
        .filter(|s| s.kind == BridgeKind::Add)
        .map(|s| s.change_gw.as_gigawatts())
        .collect();
    assert!(
        adds.windows(2).all(|w| w[0] >= w[1]),
        "additions are not ordered largest-first: {adds:?}"
    );

    let retires: Vec<f64> = bridge
        .steps
        .iter()
        .filter(|s| s.kind == BridgeKind::Retire)
        .map(|s| s.change_gw.as_gigawatts())
        .collect();
    assert!(
        retires.windows(2).all(|w| w[0] <= w[1]),
        "retirements are not ordered largest-first: {retires:?}"
    );
}

#[test]
fn unchanged_technologies_are_omitted() {
    let from = scenario(&[("nuclear", 5.9), ("solar", 18.7)]);
    let to = scenario(&[("nuclear", 5.9), ("solar", 106.4)]);
    let bridge = capacity_bridge(&from, &to);

    assert_eq!(bridge.steps.len(), 1, "an unchanged technology made a step");
    assert_eq!(bridge.steps[0].technology.as_str(), "solar");
}

#[test]
fn an_identical_pair_bridges_to_nothing() {
    let fleet = &[("nuclear", 5.9), ("solar", 18.7)];
    let bridge = capacity_bridge(&scenario(fleet), &scenario(fleet));

    assert!(bridge.steps.is_empty());
    assert!(
        (bridge.from_total.as_gigawatts() - bridge.to_total.as_gigawatts()).abs() < 1e-9,
        "identical fleets differ in total"
    );
}

#[test]
fn capacity_is_summed_across_zones() {
    // Two zones each carrying the same technology: the bridge is about
    // the SYSTEM, so a zonal scenario and a copper-plate one with the
    // same national totals must bridge identically.
    let split = Scenario::from_toml_str(
        r#"
schema_version = 11
name = "split"
[horizon]
start = "2020-01-01T00:00:00Z"
end   = "2020-01-01T23:30:00Z"
weather_years = [2020]
[[zones]]
id = "N"
[zones.demand]
base_profile = "unused.parquet"
column = "demand"
annual_scale = 1.0
[[zones.fleet]]
technology = "solar"
capacity_gw = 8.0
[[zones]]
id = "S"
[zones.demand]
base_profile = "unused.parquet"
column = "demand"
annual_scale = 1.0
[[zones.fleet]]
technology = "solar"
capacity_gw = 10.7
[dispatch]
policy = "rule_based"
"#,
    )
    .expect("split scenario parses");

    let bridge = capacity_bridge(&split, &scenario(&[("solar", 106.4)]));
    assert_eq!(bridge.steps.len(), 1);
    assert!((bridge.from_total.as_gigawatts() - 18.7).abs() < 1e-9);
    assert!((bridge.steps[0].change_gw.as_gigawatts() - 87.7).abs() < 1e-9);
}
