//! F-10 (`reliability-with-breakdowns`), mark 4: the pooled weather run.
//!
//! With every availability set to 1, the pooled run at the full nameplate
//! of dispatchable plant is the ordinary weather run: the same hours short
//! and energy not served, to one part in a thousand million. Checked on the
//! Committee's 2050 central file under both store rules, and on a small
//! made-up file with a store and a cable.
//!
//! Also here: the pooled run at the table's average is the old measure
//! (every plant at its average availability), and the two refusals.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/synthetic.rs"]
mod synthetic;

use std::path::{Path, PathBuf};

use grid_adequacy::breakdowns::PooledCase;
use grid_adequacy::{AvailabilityModel, RunInputs, Shortfall, load_run_inputs, run, shift_load};
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::units::{PerUnit, Power};

const HEATED_CENTRAL: &str = "scenarios/ccc-cb7-bp-2050-40y-heated-central.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn same(a: &Shortfall, b: &Shortfall, what: &str) {
    let pairs = [
        (
            "hours short a year",
            a.time_short_per_year.as_hours(),
            b.time_short_per_year.as_hours(),
        ),
        (
            "energy not served a year, GWh",
            a.unserved_per_year.as_gigawatt_hours(),
            b.unserved_per_year.as_gigawatt_hours(),
        ),
        (
            "deepest half-hour, GW",
            a.largest.as_gigawatts(),
            b.largest.as_gigawatts(),
        ),
    ];
    for (name, got, want) in pairs {
        assert!(
            (got - want).abs() <= 1e-9 * want.abs().max(1.0),
            "{what}: {name}: pooled {got}, ordinary {want}"
        );
    }
}

fn nameplate_of(case: &PooledCase) -> Power {
    case.nameplate()
}

#[test]
fn full_availability_pooled_run_is_the_ordinary_run_on_a_small_file_with_a_store_and_a_cable() {
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let (scenario, declared) = synthetic::store_and_cable_system(policy);
        let full = synthetic::at_full_availability(&declared, &scenario);
        let ordinary = Shortfall::of(&run(&scenario, &full).unwrap());
        assert!(
            ordinary.time_short_per_year.as_hours() > 0.0 && ordinary.largest.as_gigawatts() > 0.0,
            "the made-up file must have shortfalls to compare"
        );
        let case = PooledCase::new(&scenario, &full).unwrap();
        assert!((nameplate_of(&case).as_gigawatts() - 6.0).abs() < 1e-12);
        same(
            &case.shortfall_at(nameplate_of(&case)).unwrap(),
            &ordinary,
            &format!("{policy:?}"),
        );
    }
}

/// The pooled run at the average plant is the old measure, to the bit: the
/// nuclear floor is held at its average and everything else is one pool.
#[test]
fn pooled_run_at_the_average_plant_is_the_run_at_average_availability() {
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let (scenario, declared) = synthetic::store_and_cable_system(policy);
        let ordinary = Shortfall::of(&run(&scenario, &declared).unwrap());
        let case = PooledCase::new(&scenario, &declared).unwrap();
        // 2 GW x 0.75 + 4 GW x 0.9.
        let average = Power::gigawatts(5.1);
        same(
            &case.shortfall_at(average).unwrap(),
            &ordinary,
            &format!("{policy:?}"),
        );
        // Less plant is never better.
        let less = case.shortfall_at(Power::gigawatts(4.0)).unwrap();
        assert!(less.unserved_per_year >= ordinary.unserved_per_year);
    }
}

fn central_scenario(policy: DispatchPolicyKind) -> Scenario {
    let mut scenario = Scenario::load(&root().join(HEATED_CENTRAL)).unwrap();
    scenario.dispatch.policy = policy;
    scenario
}

#[test]
fn full_availability_pooled_run_is_the_ordinary_run_on_the_committees_central_file() {
    let scenario = central_scenario(DispatchPolicyKind::RuleBased);
    let mut inputs: RunInputs = load_run_inputs(&scenario, &root()).unwrap();
    inputs.demand = shift_load(&inputs.demand, 96, Power::gigawatts(32.55)).unwrap();
    let full = synthetic::at_full_availability(&inputs, &scenario);
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let scenario = central_scenario(policy);
        let ordinary = Shortfall::of(&run(&scenario, &full).unwrap());
        let case = PooledCase::new(&scenario, &full).unwrap();
        // 10.98 + 1.29 + 5.5 + 38.28 GW.
        assert!((nameplate_of(&case).as_gigawatts() - 56.05).abs() < 1e-9);
        same(
            &case.shortfall_at(nameplate_of(&case)).unwrap(),
            &ordinary,
            &format!("central file, {policy:?}"),
        );
        println!(
            "central file, {policy:?}: {:.4} hours a year, {:.3} GWh a year not served",
            ordinary.time_short_per_year.as_hours(),
            ordinary.unserved_per_year.as_gigawatt_hours()
        );
    }
}

#[test]
fn the_cycling_policy_is_refused() {
    let (scenario, declared) = synthetic::store_and_cable_system(DispatchPolicyKind::Cycling);
    let error = PooledCase::new(&scenario, &declared)
        .unwrap_err()
        .to_string();
    assert!(error.contains("cycling"), "{error}");
}

#[test]
fn a_monthly_availability_on_a_dispatchable_technology_is_refused() {
    let (scenario, mut inputs) = synthetic::store_and_cable_system(DispatchPolicyKind::RuleBased);
    inputs.availability.insert(
        grid_core::scenario::TechId::new("ccgt"),
        AvailabilityModel::monthly([PerUnit::new(0.9); 12]).unwrap(),
    );
    let error = PooledCase::new(&scenario, &inputs).unwrap_err().to_string();
    assert!(error.contains("monthly"), "{error}");
}

/// The harder case for mark 4. At availability 1 the pooled run is only the
/// identity. Here the plant has its real, different availabilities (three
/// free technologies and a nuclear floor), so the split of the pool matters:
/// the pooled run at the 85 GW fleet's average available plant must equal
/// the ordinary run of that fleet at average availability.
#[test]
fn pooled_run_at_the_average_of_the_85_gw_fleet_is_the_ordinary_run_on_the_central_file() {
    let base = central_scenario(DispatchPolicyKind::RuleBased);
    let mut inputs: RunInputs = load_run_inputs(&base, &root()).unwrap();
    inputs.demand = shift_load(&inputs.demand, 96, Power::gigawatts(32.55)).unwrap();
    for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::TopUp] {
        let mut scenario = central_scenario(policy);
        for unit in scenario.zones.iter_mut().flat_map(|z| &mut z.fleet) {
            if unit.technology.as_str() == "low_carbon_dispatchable" {
                unit.capacity_gw = Power::gigawatts(85.0);
            }
        }
        let ordinary = Shortfall::of(&run(&scenario, &inputs).unwrap());
        let case = PooledCase::new(&scenario, &inputs).unwrap();
        assert!(
            case.dispatchable()
                .iter()
                .filter(|d| d.availability.value() < 1.0)
                .count()
                >= 3,
            "the central file must carry several availabilities below 1"
        );
        let average: f64 = case
            .dispatchable()
            .iter()
            .map(|d| d.capacity.as_gigawatts() * d.availability.value())
            .sum();
        assert!((average - 91.2640).abs() < 1e-3, "average plant {average}");
        let pooled = case.shortfall_at(Power::gigawatts(average)).unwrap();
        assert!(ordinary.time_short_per_year.as_hours() > 0.0);
        same(&pooled, &ordinary, &format!("85 GW fleet, {policy:?}"));
        println!(
            "85 GW fleet at its average, {policy:?}: pooled {:.4} h, {:.3} GWh; ordinary {:.4} h, {:.3} GWh",
            pooled.time_short_per_year.as_hours(),
            pooled.unserved_per_year.as_gigawatt_hours(),
            ordinary.time_short_per_year.as_hours(),
            ordinary.unserved_per_year.as_gigawatt_hours()
        );
    }
}
