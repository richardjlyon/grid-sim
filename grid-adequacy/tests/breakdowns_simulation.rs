//! F-10 (`reliability-with-breakdowns`), marks 6 and 7: the arithmetic
//! against a seeded simulation of breakdowns. The simulation lives in this
//! file only; the library draws no random number.
//!
//! **Mark 6.** With no stores, on a small made-up system, the arithmetic
//! agrees with a simulation of breakdowns to within four standard errors of
//! the simulation. (Without stores a repair time changes nothing: each
//! half-hour stands alone, so units are drawn afresh every half-hour.)
//!
//! **Mark 7.** With the store of mark 2's system, the arithmetic's expected
//! hours short are not below the simulation's by more than four standard
//! errors, at mean repair times of 8, 48 and 168 hours. The gap at each is
//! pinned and reported. Each simulation has 100,000 draws.
//!
//! The simulation of mark 7 is a small re-implementation of the
//! surplus-only store rule, not a call to the real dispatch: the real run
//! takes one availability for a whole technology, not one that changes
//! through time. It is faithful, and a test below shows it: for every
//! number of units there, held through the event, it gives the same hours
//! short as the real dispatch.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;
#[path = "common/synthetic.rs"]
mod synthetic;

use grid_adequacy::Execution;
use grid_adequacy::breakdowns::{AvailabilityTable, PooledCase, ReliabilityCurve, units_of};
use grid_core::scenario::DispatchPolicyKind;
use grid_core::units::{PerUnit, Power};

const HOURS_PER_YEAR: f64 = 365.25 * 24.0;
const DRAWS: usize = 100_000;

/// SplitMix64: a small seeded generator, written here so that no
/// dependency is added.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number strictly between 0 and 1.
    fn uniform(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / (1_u64 << 53) as f64
    }

    /// An exponential time with this mean.
    fn exponential(&mut self, mean: f64) -> f64 {
        -mean * self.uniform().ln()
    }
}

/// Mean and standard error of the mean.
fn mean_and_error(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, (variance / n).sqrt())
}

fn table_of(units: &[(f64, f64, f64)]) -> AvailabilityTable {
    let mut all = Vec::new();
    for (capacity, size, availability) in units {
        all.extend(
            units_of(
                Power::gigawatts(*capacity),
                Power::gigawatts(*size),
                PerUnit::new(*availability),
            )
            .unwrap(),
        );
    }
    AvailabilityTable::from_units(&all).unwrap()
}

/// Mark 6: no stores, three technologies, 96 half-hours of varying need.
#[test]
fn with_no_stores_the_arithmetic_agrees_with_a_simulation_of_breakdowns() {
    let periods = 96;
    let need: Vec<f64> = (0..periods)
        .map(|t| {
            let t = t as f64;
            4.2 + 2.0 * (t / 9.0).sin() + 0.5 * (t / 2.3).sin()
        })
        .collect();
    // (technology, capacity GW, unit GW, availability)
    let fleet = [
        ("ccgt", 3.0, 0.5, 0.9),
        ("ocgt", 1.5, 0.5, 0.8),
        ("nuclear", 2.0, 1.0, 0.75),
    ];
    let scenario = synthetic::scenario(
        fleet
            .iter()
            .map(|(tech, capacity, _, _)| synthetic::thermal(tech, *capacity, None))
            .collect(),
        vec![],
        vec![],
        DispatchPolicyKind::RuleBased,
        periods,
    );
    let inputs = synthetic::inputs(
        &need,
        None,
        &fleet
            .iter()
            .map(|(tech, _, _, a)| (*tech, *a))
            .collect::<Vec<_>>(),
    );
    let table = table_of(&fleet.map(|(_, c, s, a)| (c, s, a)));
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Parallel,
    );
    let arithmetic = curve.expected(&table, Power::gigawatts(0.0)).unwrap();

    // The simulation: every half-hour, every unit is there with its chance.
    let units: Vec<(f64, f64)> = fleet
        .iter()
        .flat_map(|(_, capacity, size, availability)| {
            let count = (capacity / size).round() as usize;
            std::iter::repeat_n((*size, *availability), count)
        })
        .collect();
    let mut rng = Rng(20_261_221);
    let to_year = HOURS_PER_YEAR / (periods as f64 * 0.5);
    let (mut hours, mut energy) = (Vec::new(), Vec::new());
    for _ in 0..DRAWS {
        let (mut h, mut e) = (0.0, 0.0);
        for need_t in &need {
            let there: f64 = units
                .iter()
                .map(|(size, availability)| {
                    if rng.uniform() < *availability {
                        *size
                    } else {
                        0.0
                    }
                })
                .sum();
            let short = need_t - there;
            if short > 1e-6 {
                h += 0.5;
                e += 0.5 * short;
            }
        }
        hours.push(h * to_year);
        energy.push(e * to_year);
    }
    let (sim_hours, hours_error) = mean_and_error(&hours);
    let (sim_energy, energy_error) = mean_and_error(&energy);
    let (hours_gap, energy_gap) = (
        arithmetic.hours_per_year.as_hours() - sim_hours,
        arithmetic.energy_per_year.as_gigawatt_hours() - sim_energy,
    );
    println!(
        "no stores: hours short a year {:.3} by arithmetic, {sim_hours:.3} by {DRAWS} draws \
         (standard error {hours_error:.3}, gap {:.2} errors); energy {:.3} against \
         {sim_energy:.3} GWh (standard error {energy_error:.3}, gap {:.2} errors)",
        arithmetic.hours_per_year.as_hours(),
        hours_gap / hours_error,
        arithmetic.energy_per_year.as_gigawatt_hours(),
        energy_gap / energy_error,
    );
    assert!(hours_gap.abs() <= 4.0 * hours_error, "hours: {hours_gap}");
    assert!(
        energy_gap.abs() <= 4.0 * energy_error,
        "energy: {energy_gap}"
    );
}

/// Hours short in the event of mark 2, by the surplus-only store rule: the
/// store (2 GW, 4 GWh, lossless, full) covers what the plant leaves short,
/// up to its power and what it holds. `there(t)` units of 1 GW are there
/// in half-hour `t`; the need is 9 GW for the first sixteen half-hours.
fn event_hours(there: impl Fn(usize) -> usize) -> f64 {
    let (power, mut held) = (2.0_f64, 4.0_f64);
    let mut hours = 0.0;
    for t in 0..16 {
        let deficit = (9.0 - there(t) as f64).max(0.0);
        let give = deficit.min(power).min(held / 0.5);
        held -= give * 0.5;
        if deficit - give > 1e-6 {
            hours += 0.5;
        }
    }
    hours
}

/// The re-implementation gives what the real dispatch gives, for every
/// number of units there held through the event.
#[test]
fn the_small_store_rule_matches_the_real_dispatch() {
    let demand: Vec<f64> = (0..48).map(|t| if t < 16 { 9.0 } else { 0.0 }).collect();
    let scenario = synthetic::scenario(
        vec![synthetic::thermal("ccgt", 10.0, None)],
        vec![synthetic::battery(2.0, 4.0, 1.0)],
        vec![],
        DispatchPolicyKind::RuleBased,
        48,
    );
    let inputs = synthetic::inputs(&demand, None, &[("ccgt", 0.9)]);
    let case = PooledCase::new(&scenario, &inputs).unwrap();
    for there in 0..=10_usize {
        let real = case
            .shortfall_at(Power::gigawatts(there as f64))
            .unwrap()
            .time_short_per_year
            .as_hours()
            * 24.0
            / HOURS_PER_YEAR;
        assert!(
            (real - event_hours(|_| there)).abs() < 1e-9,
            "{there} units: real {real}, small rule {}",
            event_hours(|_| there)
        );
    }
}

/// One unit through the event: there or not at the start of each half-hour,
/// started in its long-run state, with exponential times to failure and to
/// repair whose long-run availability is 0.9.
fn unit_through_event(rng: &mut Rng, mean_repair: f64) -> [bool; 16] {
    let mean_up = mean_repair * 9.0;
    let mut up = rng.uniform() < 0.9;
    let mut next_change = rng.exponential(if up { mean_up } else { mean_repair });
    let mut states = [false; 16];
    for (t, state) in states.iter_mut().enumerate() {
        let now = t as f64 * 0.5;
        while next_change <= now {
            up = !up;
            next_change += rng.exponential(if up { mean_up } else { mean_repair });
        }
        *state = up;
    }
    states
}

/// Mark 7. The three gaps are pinned.
#[test]
fn with_the_store_the_arithmetic_is_not_below_a_simulation_of_breakdowns_and_repairs() {
    let demand: Vec<f64> = (0..48).map(|t| if t < 16 { 9.0 } else { 0.0 }).collect();
    let scenario = synthetic::scenario(
        vec![synthetic::thermal("ccgt", 10.0, None)],
        vec![synthetic::battery(2.0, 4.0, 1.0)],
        vec![],
        DispatchPolicyKind::RuleBased,
        48,
    );
    let inputs = synthetic::inputs(&demand, None, &[("ccgt", 0.9)]);
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Serial,
    );
    let table = table_of(&[(10.0, 1.0, 0.9)]);
    let arithmetic = curve
        .expected(&table, Power::gigawatts(0.0))
        .unwrap()
        .hours_per_year
        .as_hours()
        * 24.0
        / HOURS_PER_YEAR;
    for (index, repair) in [8.0, 48.0, 168.0].into_iter().enumerate() {
        let mut rng = Rng(20_261_222 + index as u64);
        let mut hours = Vec::with_capacity(DRAWS);
        for _ in 0..DRAWS {
            let units: Vec<[bool; 16]> = (0..10)
                .map(|_| unit_through_event(&mut rng, repair))
                .collect();
            hours.push(event_hours(|t| units.iter().filter(|u| u[t]).count()));
        }
        let (simulated, error) = mean_and_error(&hours);
        let gap = arithmetic - simulated;
        println!(
            "with a store, mean repair {repair} h: arithmetic {arithmetic:.4} hours short in the \
             event, simulation {simulated:.4} (standard error {error:.4}, {DRAWS} draws); gap \
             {gap:.4} hours, {:.1} standard errors",
            gap / error
        );
        assert!(
            arithmetic >= simulated - 4.0 * error,
            "repair {repair} h: the arithmetic ({arithmetic}) is below the simulation \
             ({simulated}) by more than four standard errors ({error})"
        );
        pins::num(
            &format!(
                "reliability_with_breakdowns.store_gap.repair_{repair}h.arithmetic_minus_simulation_hours"
            ),
            gap,
            1e-9,
        );
        pins::num(
            &format!(
                "reliability_with_breakdowns.store_gap.repair_{repair}h.simulation_standard_error_hours"
            ),
            error,
            1e-9,
        );
    }
}

// ---------------------------------------------------------------------------
// One more check (F-10): the same made-up system under the top-up rule.
//
// Ten units of 1 GW, each there 90% of the time. A lossless store of 2 GW
// and 4 GWh, full at the start. A need of 9 GW for eight hours, then 6 GW
// for twenty-four hours (so spare plant can refill the store), then 9 GW
// for eight hours again: eighty half-hours. Reported, with no pass mark on
// the direction: the arithmetic against a simulation of breakdowns and
// repairs through time.
// ---------------------------------------------------------------------------

const TOP_UP_PERIODS: usize = 80;
const TOP_UP_HOURS: f64 = 40.0;

fn top_up_need(t: usize) -> f64 {
    if (16..64).contains(&t) { 6.0 } else { 9.0 }
}

/// Hours short over the forty hours under the top-up rule, with
/// `there(t)` units of 1 GW there in half-hour `t`.
///
/// The rule, as `TopUp` in `policy.rs` and the dispatch loop have it: each
/// half-hour, the spare is the plant there less the need. If the spare is
/// above zero, the store charges from it, at no more than its power, no
/// more than fits (headroom over the half-hour), and no more than the
/// spare. Otherwise the store discharges to cover the deficit, at no more
/// than its power and what it holds. The store is lossless, so a half-hour
/// moves power times half an hour of energy.
fn top_up_hours(there: impl Fn(usize) -> usize) -> f64 {
    let (power, capacity, mut held) = (2.0_f64, 4.0_f64, 4.0_f64);
    let mut hours = 0.0;
    for t in 0..TOP_UP_PERIODS {
        let spare = there(t) as f64 - top_up_need(t);
        if spare > 0.0 {
            let charge = spare.min(power).min((capacity - held) / 0.5);
            held += charge * 0.5;
        } else {
            let deficit = -spare;
            let give = deficit.min(power).min(held / 0.5);
            held -= give * 0.5;
            if deficit - give > 1e-6 {
                hours += 0.5;
            }
        }
    }
    hours
}

fn top_up_case() -> PooledCase {
    let demand: Vec<f64> = (0..TOP_UP_PERIODS).map(top_up_need).collect();
    let scenario = synthetic::scenario(
        vec![synthetic::thermal("ccgt", 10.0, None)],
        vec![synthetic::battery(2.0, 4.0, 1.0)],
        vec![],
        DispatchPolicyKind::TopUp,
        TOP_UP_PERIODS,
    );
    let inputs = synthetic::inputs(&demand, None, &[("ccgt", 0.9)]);
    PooledCase::new(&scenario, &inputs).unwrap()
}

/// The small top-up rule gives what the real dispatch gives, for every
/// number of units there held through the forty hours.
#[test]
fn the_small_top_up_rule_matches_the_real_dispatch() {
    let case = top_up_case();
    let mut some_short = false;
    for there in 0..=10_usize {
        let real = case
            .shortfall_at(Power::gigawatts(there as f64))
            .unwrap()
            .time_short_per_year
            .as_hours()
            * TOP_UP_HOURS
            / HOURS_PER_YEAR;
        let small = top_up_hours(|_| there);
        some_short |= small > 0.0;
        assert!(
            (real - small).abs() < 1e-9,
            "{there} units: real {real}, small rule {small}"
        );
    }
    assert!(some_short);
}

/// One unit through the forty hours, as `unit_through_event` does it.
fn unit_through(rng: &mut Rng, mean_repair: f64, periods: usize) -> Vec<bool> {
    let mean_up = mean_repair * 9.0;
    let mut up = rng.uniform() < 0.9;
    let mut next_change = rng.exponential(if up { mean_up } else { mean_repair });
    let mut states = Vec::with_capacity(periods);
    for t in 0..periods {
        let now = t as f64 * 0.5;
        while next_change <= now {
            up = !up;
            next_change += rng.exponential(if up { mean_up } else { mean_repair });
        }
        states.push(up);
    }
    states
}

/// The result of the check, pinned and reported; no pass mark on the
/// direction.
#[test]
fn under_the_top_up_rule_the_arithmetic_against_a_simulation_of_breakdowns_and_repairs() {
    let mut curve = ReliabilityCurve::new(top_up_case(), Execution::Serial);
    let table = table_of(&[(10.0, 1.0, 0.9)]);
    let arithmetic = curve
        .expected(&table, Power::gigawatts(0.0))
        .unwrap()
        .hours_per_year
        .as_hours()
        * TOP_UP_HOURS
        / HOURS_PER_YEAR;
    // The arithmetic is each number of units there, held throughout,
    // weighted by its chance: the small rule gives the same figure.
    let mut by_small_rule = 0.0;
    for (state, chance) in table.states() {
        by_small_rule += chance.value() * top_up_hours(|_| state.as_gigawatts().round() as usize);
    }
    assert!((arithmetic - by_small_rule).abs() < 1e-9);
    pins::num(
        "reliability_with_breakdowns.store_top_up.arithmetic_hours_short_in_forty_hours",
        arithmetic,
        1e-9,
    );
    for (index, repair) in [8.0, 48.0, 168.0].into_iter().enumerate() {
        let mut rng = Rng(20_261_231 + index as u64);
        let mut hours = Vec::with_capacity(DRAWS);
        for _ in 0..DRAWS {
            let units: Vec<Vec<bool>> = (0..10)
                .map(|_| unit_through(&mut rng, repair, TOP_UP_PERIODS))
                .collect();
            hours.push(top_up_hours(|t| units.iter().filter(|u| u[t]).count()));
        }
        let (simulated, error) = mean_and_error(&hours);
        let gap = arithmetic - simulated;
        println!(
            "top-up rule, mean repair {repair} h: arithmetic {arithmetic:.4} hours short in the \
             forty hours, simulation {simulated:.4} (standard error {error:.4}, {DRAWS} draws); \
             gap {gap:.4} hours, {:.1} standard errors",
            gap / error
        );
        let key = |what: &str| {
            format!("reliability_with_breakdowns.store_top_up.repair_{repair}h.{what}")
        };
        pins::num(&key("simulation_hours"), simulated, 1e-9);
        pins::num(&key("arithmetic_minus_simulation_hours"), gap, 1e-9);
        pins::num(&key("simulation_standard_error_hours"), error, 1e-9);
    }
}
