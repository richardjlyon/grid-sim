//! F-10 (`reliability-with-breakdowns`), marks 1 and 3: the table of
//! available capacity.
//!
//! Mark 1: three cases worked by hand, with no stores and a steady need,
//! are reproduced to one part in a thousand million. Mark 3: for every
//! fleet the calculation is run on, the chances sum to 1 (one part in a
//! million million), the average is the sum of size times availability and
//! the variance is the sum of size squared times availability times one
//! minus availability (each to one part in a thousand million).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use grid_adequacy::breakdowns::{AvailabilityTable, Unit, units_of};
use grid_core::units::{PerUnit, Power};

fn unit(size_gw: f64, availability: f64) -> Unit {
    Unit {
        size: Power::gigawatts(size_gw),
        availability: PerUnit::new(availability),
    }
}

/// The chance of a shortfall and the expected shortfall (GW) against a
/// steady need, read off the table state by state.
fn against_steady_need(units: &[Unit], need_gw: f64) -> (f64, f64) {
    let table = AvailabilityTable::from_units(units).unwrap();
    let (mut chance, mut expected) = (0.0, 0.0);
    for (state, p) in table.states() {
        let short = need_gw - state.as_gigawatts();
        // A half-hour is short only if more than a kilowatt is missing.
        if short > 1e-6 {
            chance += p.value();
            expected += p.value() * short;
        }
    }
    (chance, expected)
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{what}: got {got}, wanted {want}"
    );
}

/// Two units of 1 GW, each there 90% of the time, need 1.5 GW: short when
/// both are gone (0.01) or one is (0.18), so 0.19; the shortfall is 1.5 GW
/// with chance 0.01 and 0.5 GW with chance 0.18, so 0.105 GW.
#[test]
fn two_equal_units_by_hand() {
    let (chance, expected) = against_steady_need(&[unit(1.0, 0.9), unit(1.0, 0.9)], 1.5);
    close(chance, 0.19, "chance of a shortfall");
    close(expected, 0.105, "expected shortfall, GW");
}

/// One unit of 1 GW there 90% of the time and one of 0.5 GW there 80%,
/// need 1.2 GW. Nothing there: 0.1 x 0.2 = 0.02 (short 1.2). Only the
/// small one: 0.1 x 0.8 = 0.08 (short 0.7). Only the big one: 0.9 x 0.2 =
/// 0.18 (short 0.2). Chance 0.28; expected 0.024 + 0.056 + 0.036 = 0.116.
#[test]
fn two_unequal_units_by_hand() {
    let (chance, expected) = against_steady_need(&[unit(1.0, 0.9), unit(0.5, 0.8)], 1.2);
    close(chance, 0.28, "chance of a shortfall");
    close(expected, 0.116, "expected shortfall, GW");
}

/// The first pair at a need of exactly 1.0 GW: a state of exactly 1.0 GW
/// meets the need, so only both gone (0.01) is short.
#[test]
fn a_need_met_exactly_is_not_a_shortfall() {
    let (chance, expected) = against_steady_need(&[unit(1.0, 0.9), unit(1.0, 0.9)], 1.0);
    close(chance, 0.01, "chance of a shortfall");
    close(expected, 0.01, "expected shortfall, GW");
}

/// The rule for counting units: as many whole units as fit, plus one for
/// what is left over, if anything is.
#[test]
fn the_unit_count_rule() {
    let p = PerUnit::new(0.9);
    // 38.28 GW in units of 0.45 GW: 85 whole units (38.25) and one of 0.03.
    let units = units_of(Power::gigawatts(38.28), Power::gigawatts(0.45), p).unwrap();
    assert_eq!(units.len(), 86);
    assert!(
        units[..85]
            .iter()
            .all(|u| (u.size.as_gigawatts() - 0.45).abs() < 1e-12)
    );
    assert!((units[85].size.as_gigawatts() - 0.03).abs() < 1e-12);
    // An exact multiple has no extra unit.
    let units = units_of(Power::gigawatts(90.0), Power::gigawatts(0.45), p).unwrap();
    assert_eq!(units.len(), 200);
    // A fleet smaller than one unit is one smaller unit.
    let units = units_of(Power::gigawatts(0.3), Power::gigawatts(0.45), p).unwrap();
    assert_eq!(units.len(), 1);
    assert!((units[0].size.as_gigawatts() - 0.3).abs() < 1e-12);
    // The sizes add up to the fleet.
    let total: f64 = units_of(Power::gigawatts(85.0), Power::gigawatts(0.9), p)
        .unwrap()
        .iter()
        .map(|u| u.size.as_gigawatts())
        .sum();
    assert!((total - 85.0).abs() < 1e-9);
    // Nothing to count is no units; a size of zero is refused.
    assert!(
        units_of(Power::gigawatts(0.0), Power::gigawatts(0.45), p)
            .unwrap()
            .is_empty()
    );
    assert!(units_of(Power::gigawatts(1.0), Power::gigawatts(0.0), p).is_err());
    // A size that is not a whole number of megawatts is refused.
    assert!(units_of(Power::gigawatts(1.0), Power::gigawatts(0.4505), p).is_err());
}

/// The fleets of the Committee's 2050 central case at the three unit sizes
/// of the backup fleet, and some awkward ones.
fn fleets() -> Vec<(String, Vec<Unit>)> {
    let mut fleets = Vec::new();
    for backup_gw in [38.28, 85.0, 136.0] {
        for size_gw in [0.25, 0.45, 0.9] {
            let mut units = Vec::new();
            for (capacity, size, availability) in [
                (10.98, 1.63, 0.7566),
                (1.29, 0.645, 0.8908),
                (5.5, 0.05, 0.8908),
                (backup_gw, size_gw, 0.9048),
            ] {
                units.extend(
                    units_of(
                        Power::gigawatts(capacity),
                        Power::gigawatts(size),
                        PerUnit::new(availability),
                    )
                    .unwrap(),
                );
            }
            fleets.push((format!("{backup_gw} GW in units of {size_gw} GW"), units));
        }
    }
    fleets.push(("one sure unit".to_owned(), vec![unit(2.0, 1.0)]));
    fleets.push(("one lost unit".to_owned(), vec![unit(2.0, 0.0)]));
    fleets.push(("no units".to_owned(), vec![]));
    fleets
}

#[test]
fn the_table_sums_to_one_and_has_the_mean_and_variance_of_its_units() {
    for (name, units) in fleets() {
        let table = AvailabilityTable::from_units(&units).unwrap();
        let (mut total, mut mean, mut second) = (0.0, 0.0, 0.0);
        for (state, p) in table.states() {
            total += p.value();
            mean += p.value() * state.as_gigawatts();
            second += p.value() * state.as_gigawatts().powi(2);
        }
        let want_mean: f64 = units
            .iter()
            .map(|u| u.size.as_gigawatts() * u.availability.value())
            .sum();
        let want_variance: f64 = units
            .iter()
            .map(|u| {
                u.size.as_gigawatts().powi(2)
                    * u.availability.value()
                    * (1.0 - u.availability.value())
            })
            .sum();
        assert!(
            (total - 1.0).abs() <= 1e-12,
            "{name}: chances sum to {total}"
        );
        close(mean, want_mean, &format!("{name}: mean"));
        close(
            second - mean * mean,
            want_variance,
            &format!("{name}: variance"),
        );
        close(
            table.mean().as_gigawatts(),
            want_mean,
            &format!("{name}: table mean"),
        );
        close(
            table.standard_deviation().as_gigawatts().powi(2),
            want_variance,
            &format!("{name}: table variance"),
        );
        close(
            table.total_chance().value(),
            1.0,
            &format!("{name}: table total"),
        );
    }
}
