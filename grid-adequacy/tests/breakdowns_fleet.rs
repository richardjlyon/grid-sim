//! F-10 (`reliability-with-breakdowns`), mark 5 (second sentence) and the
//! search: the smallest fleet, in whole gigawatts, at which expected hours
//! short a year are three or fewer; and the scan from twenty gigawatts
//! below the answer to twenty above, along which expected hours never rise
//! as a gigawatt is added.
//!
//! Checked on a made-up system with no stores and a steady need, where the
//! answer is found independently by listing every set of units there or
//! not (no table, no convolution).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/synthetic.rs"]
mod synthetic;

use grid_adequacy::Execution;
use grid_adequacy::breakdowns::{PooledCase, ReliabilityCurve, fleet_at_standard};
use grid_core::scenario::DispatchPolicyKind;
use grid_core::unit_sizes::UnitSizes;
use grid_core::units::Power;

const HOURS_PER_YEAR: f64 = 365.25 * 24.0;
const NEED_GW: f64 = 5.0;

fn curve() -> ReliabilityCurve {
    let scenario = synthetic::scenario(
        vec![
            synthetic::thermal("nuclear", 1.0, None),
            synthetic::thermal("ccgt", 6.0, None),
        ],
        vec![],
        vec![],
        DispatchPolicyKind::RuleBased,
        96,
    );
    let inputs = synthetic::inputs(
        &vec![NEED_GW; 96],
        None,
        &[("nuclear", 0.75), ("ccgt", 0.9)],
    );
    ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Parallel,
    )
}

fn others() -> UnitSizes {
    UnitSizes::from_toml_str(
        "schema = \"unit-sizes-v1\"\n[units.nuclear]\nunit_gw = 1.0\nbasis = \"assumption\"\nreason = \"test\"\n",
    )
    .unwrap()
}

/// Expected hours short a year by listing every set of units there or not.
fn by_listing(ccgt_gw: u32, unit_gw: u32) -> f64 {
    // One nuclear unit of 1 GW at 0.75; ccgt in units of `unit_gw` GW at 0.9.
    let mut sizes = vec![(1.0, 0.75)];
    let mut left = ccgt_gw;
    while left > 0 {
        let size = left.min(unit_gw);
        sizes.push((f64::from(size), 0.9));
        left -= size;
    }
    let mut chance_short = 0.0;
    for set in 0..(1_u32 << sizes.len()) {
        let (mut chance, mut there) = (1.0, 0.0);
        for (i, (size, p)) in sizes.iter().enumerate() {
            if set >> i & 1 == 1 {
                chance *= p;
                there += size;
            } else {
                chance *= 1.0 - p;
            }
        }
        if NEED_GW - there > 1e-6 {
            chance_short += chance;
        }
    }
    chance_short * HOURS_PER_YEAR
}

fn smallest_by_listing(unit_gw: u32) -> u32 {
    (0..=14)
        .find(|c| by_listing(*c, unit_gw) <= 3.0)
        .expect("an answer within 14 GW")
}

#[test]
fn the_fleet_at_the_standard_is_the_smallest_by_listing() {
    for unit_gw in [1_u32, 2] {
        let want = smallest_by_listing(unit_gw);
        let mut starts = Vec::new();
        for start in [0.0, 3.0, 5.0, 12.0] {
            let mut curve = curve();
            let found = fleet_at_standard(
                &mut curve,
                "ccgt",
                Power::gigawatts(f64::from(unit_gw)),
                &others(),
                Power::gigawatts(0.0),
                Power::gigawatts(start),
            )
            .unwrap();
            assert_eq!(
                found.fleet.as_gigawatts(),
                f64::from(want),
                "unit {unit_gw}, start {start}"
            );
            starts.push(found);
        }
        let found = &starts[0];
        assert!(found.expected.hours_per_year.as_hours() <= 3.0);
        assert!(
            (found.expected.hours_per_year.as_hours() - by_listing(want, unit_gw)).abs() < 1e-6
        );
        assert!(
            by_listing(want - 1, unit_gw) > 3.0,
            "one gigawatt less is over the standard"
        );
        assert!(found.determined());
        assert!(found.scan_never_rises && found.curves_never_rise);
        // From twenty gigawatts below (not below nothing) to twenty above.
        let first = (f64::from(want) - 20.0).max(0.0);
        assert_eq!(found.scan.first().unwrap().fleet.as_gigawatts(), first);
        assert_eq!(
            found.scan.last().unwrap().fleet.as_gigawatts(),
            f64::from(want) + 20.0
        );
        for pair in found.scan.windows(2) {
            assert_eq!(
                pair[1].fleet.as_gigawatts() - pair[0].fleet.as_gigawatts(),
                1.0
            );
            assert!(pair[1].hours_per_year <= pair[0].hours_per_year);
        }
        // What the figure was taken to be is carried with it.
        assert_eq!(found.sized_unit.as_gigawatts(), f64::from(unit_gw));
        assert_eq!(found.grid_step.as_gigawatts(), 0.1);
        let ccgt = found
            .technologies
            .iter()
            .find(|t| t.technology.as_str() == "ccgt")
            .unwrap();
        assert_eq!(ccgt.unit_size.as_gigawatts(), f64::from(unit_gw));
        assert_eq!(ccgt.capacity.as_gigawatts(), f64::from(want));
        assert_eq!(ccgt.availability.value(), 0.9);
        let nuclear = found
            .technologies
            .iter()
            .find(|t| t.technology.as_str() == "nuclear")
            .unwrap();
        assert_eq!(nuclear.unit_size.as_gigawatts(), 1.0);
        assert_eq!(nuclear.availability.value(), 0.75);
        // Starting elsewhere gives the same bits.
        for other in &starts[1..] {
            assert_eq!(other.expected, found.expected);
        }
    }
}

#[test]
fn larger_units_need_at_least_as_much() {
    let sized = |unit_gw: f64| {
        fleet_at_standard(
            &mut curve(),
            "ccgt",
            Power::gigawatts(unit_gw),
            &others(),
            Power::gigawatts(0.0),
            Power::gigawatts(5.0),
        )
        .unwrap()
        .fleet
    };
    assert!(sized(1.0) <= sized(2.0) && sized(2.0) <= sized(3.0));
}

#[test]
fn a_reserve_never_lowers_the_fleet_and_a_missing_unit_size_is_refused() {
    let with = |reserve: f64| {
        fleet_at_standard(
            &mut curve(),
            "ccgt",
            Power::gigawatts(1.0),
            &others(),
            Power::gigawatts(reserve),
            Power::gigawatts(5.0),
        )
        .unwrap()
        .fleet
    };
    assert!(with(1.0) >= with(0.0));
    let none = UnitSizes::from_toml_str("schema = \"unit-sizes-v1\"\n[units]\n").unwrap();
    assert!(
        fleet_at_standard(
            &mut curve(),
            "ccgt",
            Power::gigawatts(1.0),
            &none,
            Power::gigawatts(0.0),
            Power::gigawatts(5.0)
        )
        .is_err()
    );
    assert!(
        fleet_at_standard(
            &mut curve(),
            "no_such_tech",
            Power::gigawatts(1.0),
            &others(),
            Power::gigawatts(0.0),
            Power::gigawatts(5.0)
        )
        .is_err()
    );
}

#[test]
fn each_technology_says_whether_its_unit_size_is_sourced_or_assumed() {
    let found = fleet_at_standard(
        &mut curve(),
        "ccgt",
        Power::gigawatts(1.0),
        &others(),
        Power::gigawatts(0.0),
        Power::gigawatts(5.0),
    )
    .unwrap();
    let basis_of = |name: &str| {
        found
            .technologies
            .iter()
            .find(|t| t.technology.as_str() == name)
            .unwrap()
            .basis
            .clone()
    };
    assert!(basis_of("nuclear").starts_with("assumption"));
    assert!(basis_of("ccgt").contains("swept"));
}
