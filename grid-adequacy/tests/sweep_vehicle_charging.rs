//! `vehicle-charging-sweep`, "Charging can be swept": the managed share
//! and a segment's share are sweep targets, and every point of such a
//! sweep is the full run a scenario file with that value would give.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use grid_adequacy::sweep::{Dimension, DimensionSpec, Execution, run_sweep};
use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::{ChargingProfile, EvSegment, Scenario};
use grid_core::units::{Energy, PerUnit};

const HEATED: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn close(a: Energy, b: Energy) -> bool {
    let (a, b) = (a.as_gigawatt_hours(), b.as_gigawatt_hours());
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// One dimension, as a sweep spec file writes it.
fn dimension(toml: &str, scenario: &Scenario) -> Dimension {
    let spec: DimensionSpec = toml::from_str(toml).unwrap();
    spec.resolve(scenario).unwrap()
}

/// Every point of the sweep equals a direct run of `variant(value)`.
fn check(scenario: &Scenario, swept: &Dimension, variant: impl Fn(f64) -> Scenario) {
    let root = repo_root();
    let sweep = run_sweep(
        scenario,
        &root,
        std::slice::from_ref(swept),
        Execution::Serial,
    )
    .unwrap();
    assert_eq!(sweep.points.len(), swept.len(), "one row for each point");
    for (index, point) in sweep.points.iter().enumerate() {
        let value = swept.coordinate(index);
        let direct = variant(value);
        let inputs = load_run_inputs(&direct, &root).unwrap();
        let result = run(&direct, &inputs).unwrap();
        for (what, got, ran) in [
            ("demand", point.demand, result.total_demand_energy()),
            ("unserved", point.unserved, result.total_unserved()),
            ("curtailment", point.curtailment, result.total_curtailment()),
        ] {
            assert!(
                close(got, ran),
                "{} = {value}: sweep {what} {} GWh, direct run {} GWh",
                swept.column(),
                got.as_gigawatt_hours(),
                ran.as_gigawatt_hours()
            );
        }
    }
}

#[test]
fn a_sweep_over_the_managed_share_is_a_full_run_at_each_point() {
    let scenario = Scenario::load(&repo_root().join(HEATED)).unwrap();
    let swept = dimension(
        "target = \"ev_managed_share\"\nrange = { start = 0.0, stop = 1.0, count = 3 }\n",
        &scenario,
    );
    assert_eq!(swept.column(), "ev_managed_share");
    assert_eq!(
        (0..3).map(|i| swept.coordinate(i)).collect::<Vec<_>>(),
        [0.0, 0.5, 1.0]
    );
    check(&scenario, &swept, |share| {
        let mut direct = scenario.clone();
        direct.zones[0].demand.ev.as_mut().unwrap().managed_share = Some(PerUnit::new(share));
        direct
    });

    // More managed charging never leaves more demand unmet here.
    let sweep = run_sweep(
        &scenario,
        &repo_root(),
        std::slice::from_ref(&swept),
        Execution::Serial,
    )
    .unwrap();
    assert!(sweep.points[2].unserved < sweep.points[0].unserved);
}

/// The committed file with a second, flat segment that carries nothing.
fn with_a_flat_segment() -> Scenario {
    let mut scenario = Scenario::load(&repo_root().join(HEATED)).unwrap();
    scenario.zones[0]
        .demand
        .ev
        .as_mut()
        .unwrap()
        .segments
        .push(EvSegment {
            share: PerUnit::new(0.0),
            profile: ChargingProfile::Flat,
            name: None,
            window_start_period: None,
            window_periods: None,
        });
    scenario
}

#[test]
fn a_sweep_over_a_segments_share_takes_it_from_the_balancing_segment() {
    let scenario = with_a_flat_segment();
    let swept = dimension(
        "target = \"ev_segment_share\"\nsegment_index = 1\nbalance_index = 0\nvalues = [0.0, 0.4]\n",
        &scenario,
    );
    assert_eq!(swept.column(), "ev_segment1_share");
    check(&scenario, &swept, |share| {
        let mut direct = scenario.clone();
        let segments = &mut direct.zones[0].demand.ev.as_mut().unwrap().segments;
        segments[1].share = PerUnit::new(share);
        segments[0].share = PerUnit::new(1.0 - share);
        direct
    });
}

#[test]
fn a_vehicle_sweep_the_scenario_cannot_carry_is_refused() {
    let scenario = with_a_flat_segment();
    for (toml, why) in [
        (
            "target = \"ev_managed_share\"\nvalues = [0.5, 1.5]\n",
            "a share above 1",
        ),
        (
            "target = \"ev_segment_share\"\nsegment_index = 2\nbalance_index = 0\nvalues = [0.5]\n",
            "a segment the scenario does not have",
        ),
        (
            "target = \"ev_segment_share\"\nsegment_index = 1\nbalance_index = 1\nvalues = [0.5]\n",
            "a segment balanced against itself",
        ),
    ] {
        let spec: DimensionSpec = toml::from_str(toml).unwrap();
        assert!(spec.resolve(&scenario).is_err(), "accepted {why}");
    }
    let without_vehicles =
        Scenario::load(&repo_root().join("scenarios/royal-society-37y-lean.toml")).unwrap();
    let spec: DimensionSpec =
        toml::from_str("target = \"ev_managed_share\"\nvalues = [0.5]\n").unwrap();
    assert!(spec.resolve(&without_vehicles).is_err());
}

/// The committed sweep spec for the managed share reads, and names eleven
/// points from none managed to all managed on the Committee's forty-year
/// file.
#[test]
fn the_committed_managed_share_sweep_spec_resolves() {
    let root = repo_root();
    let spec = grid_adequacy::sweep::SweepSpec::load(
        &root.join("scenarios/sweeps/vehicle-charging-managed-share.toml"),
    )
    .unwrap();
    assert_eq!(spec.scenario, HEATED);
    let scenario = Scenario::load(&root.join(&spec.scenario)).unwrap();
    assert_eq!(spec.dimensions.len(), 1);
    let swept = spec.dimensions[0].resolve(&scenario).unwrap();
    assert_eq!(swept.column(), "ev_managed_share");
    assert_eq!(swept.len(), 11);
    assert_eq!(swept.coordinate(0), 0.0);
    assert_eq!(swept.coordinate(10), 1.0);
}
