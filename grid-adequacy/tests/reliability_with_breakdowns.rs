//! F-10 (`reliability-with-breakdowns`): the Committee's 2050 backup fleet
//! at the GB standard, counting unit breakdowns.
//!
//! The fleet is the smallest whole number of gigawatts of
//! `low_carbon_dispatchable` at which expected hours short a year, over the
//! forty weather years and over breakdowns, are three or fewer. Its unit
//! size is not published, so every figure is given at 0.25, 0.45 and 0.9 GW.
//! Beside each is the figure it replaces: three hours short a year with
//! every plant at its average availability (pinned in `central_case.rs` and
//! `acceptance_foresight_bookend.rs`).
//!
//! Each case is built exactly as the existing tests build it. Nothing here
//! has a pass mark but marks 5 and 10: the answers are reported as they
//! fall, and which way they move against the old figure is not known
//! beforehand.
//!
//! The weather runs are done live, on every core (see the note in
//! `docs/notes/publication-gate-results.md`, "F-10 ... the results").

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use grid_adequacy::breakdowns::{
    AvailabilityTable, FleetAtStandard, GRID_STEP_MW, PooledCase, ReliabilityCurve,
    TechnologyUnits, UNIT_COUNT_RULE, Unit, expected_at_fleet, fleet_at_standard, units_of,
};
use grid_adequacy::{
    Execution, RunInputs, Shortfall, load_multi_zone_inputs, load_run_inputs, run, shift_load,
};
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::unit_sizes::{UNIT_SIZES_REFERENCE_PATH, UnitSizes};
use grid_core::units::{PerUnit, Power};

const HEATED: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";
const HEATED_CENTRAL: &str = "scenarios/ccc-cb7-bp-2050-40y-heated-central.toml";
const BACKUP: &str = "low_carbon_dispatchable";
const PUBLISHED_GW: f64 = 38.28;
const FLEX_GW: f64 = 32.55;
const FLEX_WINDOW: usize = 96;
const INTERCONNECTION_GW: f64 = 27.938;
/// The unit sizes of the backup fleet that are tried, GW.
const UNIT_SIZES_GW: [f64; 3] = [0.25, 0.45, 0.9];
/// The need raised for reserve: the largest single loss the frequency work uses.
const RESERVE_GW: f64 = 1.8;

/// One case at a time: each holds the whole forty-year inputs in memory and
/// uses every core.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn load(rel: &str) -> Scenario {
    Scenario::load(&root().join(rel)).unwrap()
}

fn cable_factors() -> [(&'static str, f64); 3] {
    let table: toml::Table =
        std::fs::read_to_string(root().join("data/reference/interconnector-derating.toml"))
            .unwrap()
            .parse()
            .unwrap();
    let get = |key: &str| table[key].as_float().unwrap();
    [
        ("central", get("weighted_mean")),
        ("low", get("weighted_low")),
        ("high", get("weighted_high")),
    ]
}

fn with_flexibility(mut inputs: RunInputs) -> RunInputs {
    inputs.demand = shift_load(&inputs.demand, FLEX_WINDOW, Power::gigawatts(FLEX_GW)).unwrap();
    inputs
}

fn central_scenario(factor: f64, policy: DispatchPolicyKind) -> Scenario {
    let mut scenario = load(HEATED_CENTRAL);
    scenario.links[0].stress_factor = Some(PerUnit::new(factor));
    scenario.dispatch.policy = policy;
    scenario
}

const RULES: [(&str, DispatchPolicyKind); 2] = [
    ("rule_based", DispatchPolicyKind::RuleBased),
    ("top_up", DispatchPolicyKind::TopUp),
];

fn unit_sizes() -> UnitSizes {
    UnitSizes::load(&root().join(UNIT_SIZES_REFERENCE_PATH)).unwrap()
}

fn with_backup(base: &Scenario, capacity_gw: f64) -> Scenario {
    let mut scenario = base.clone();
    for unit in scenario.zones.iter_mut().flat_map(|z| &mut z.fleet) {
        if unit.technology.as_str() == BACKUP {
            unit.capacity_gw = Power::gigawatts(capacity_gw);
        }
    }
    scenario
}

fn mw(unit_gw: f64) -> u32 {
    (unit_gw * 1000.0).round() as u32
}

/// Print everything a figure at the standard must carry (mark 10).
fn print_figure(name: &str, found: &FleetAtStandard, average_gw: f64, average_deepest_gw: f64) {
    println!(
        "FIGURE {name}, units of {} GW: {} GW of {BACKUP} at the GB standard, counting unit breakdowns; expected hours \
         short {:.4} a year, expected energy not served {:.4} GWh a year; the figure it replaces, \
         three hours short a year with plant at average availability: {average_gw} GW (deepest \
         half-hour of that run at average availability: {average_deepest_gw:.2} GW)",
        found.sized_unit.as_gigawatts(),
        found.fleet.as_gigawatts(),
        found.expected.hours_per_year.as_hours(),
        found.expected.energy_per_year.as_gigawatt_hours(),
    );
    println!(
        "  counted by the rule: {UNIT_COUNT_RULE}; grid step {} GW; reserve {} GW; determined: {}",
        found.grid_step.as_gigawatts(),
        found.reserve.as_gigawatts(),
        found.determined()
    );
    for t in &found.technologies {
        println!(
            "  {}: {} GW in units of {} GW ({}), each there with chance {}",
            t.technology,
            t.capacity.as_gigawatts(),
            t.unit_size.as_gigawatts(),
            t.basis,
            t.availability.value()
        );
    }
    println!(
        "  scan {} GW to {} GW: expected hours {:.3} to {:.3}, never rising: {}",
        found.scan.first().unwrap().fleet.as_gigawatts(),
        found.scan.last().unwrap().fleet.as_gigawatts(),
        found.scan.first().unwrap().hours_per_year.as_hours(),
        found.scan.last().unwrap().hours_per_year.as_hours(),
        found.scan_never_rises
    );
}

/// Mark 3 on the table a headline figure actually used: rebuilt from the
/// technologies the figure printed. Its nameplate is the sum of capacities,
/// its mean the sum of capacity times availability (availability applied
/// once), its variance the sum of size squared times availability times one
/// minus availability, each to one part in a thousand million.
fn check_table(name: &str, technologies: &[TechnologyUnits]) {
    let mut units: Vec<Unit> = Vec::new();
    for t in technologies {
        if t.unit_size.as_gigawatts() > 0.0 {
            units.extend(units_of(t.capacity, t.unit_size, t.availability).unwrap());
        }
    }
    let table = AvailabilityTable::from_units(&units).unwrap();
    let close = |got: f64, want: f64, what: &str| {
        assert!(
            (got - want).abs() <= 1e-9 * want.abs().max(1.0),
            "{name}: {what}: table {got}, by hand {want}"
        );
    };
    close(
        table.nameplate().as_gigawatts(),
        technologies.iter().map(|t| t.capacity.as_gigawatts()).sum(),
        "nameplate",
    );
    close(
        table.mean().as_gigawatts(),
        technologies
            .iter()
            .map(|t| t.capacity.as_gigawatts() * t.availability.value())
            .sum(),
        "mean",
    );
    close(
        table.standard_deviation().as_gigawatts().powi(2),
        units
            .iter()
            .map(|u| {
                u.size.as_gigawatts().powi(2)
                    * u.availability.value()
                    * (1.0 - u.availability.value())
            })
            .sum(),
        "variance",
    );
    assert!(
        (table.total_chance().value() - 1.0).abs() <= 1e-12,
        "{name}"
    );
}

/// The fleet at the standard at each unit size, pinned.
fn figures(name: &str, scenario: &Scenario, inputs: &RunInputs, average_key: &str) {
    let started = Instant::now();
    let average_gw = pins::value(average_key);
    let average_deepest =
        Shortfall::of(&run(&with_backup(scenario, average_gw), inputs).unwrap()).largest;
    pins::num(
        &format!("reliability_with_breakdowns.{name}.average_availability_run_deepest_gw"),
        average_deepest.as_gigawatts(),
        1e-6,
    );
    let sizes = unit_sizes();
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(scenario, inputs).unwrap(),
        Execution::Parallel,
    );
    for unit_gw in UNIT_SIZES_GW {
        let found = fleet_at_standard(
            &mut curve,
            BACKUP,
            Power::gigawatts(unit_gw),
            &sizes,
            Power::gigawatts(0.0),
            Power::gigawatts(average_gw),
        )
        .unwrap();
        print_figure(name, &found, average_gw, average_deepest.as_gigawatts());
        check_table(name, &found.technologies);
        let key = |what: &str| {
            format!(
                "reliability_with_breakdowns.{name}.unit_{}mw.{what}",
                mw(unit_gw)
            )
        };
        pins::num(&key("fleet_gw"), found.fleet.as_gigawatts(), 0.0);
        pins::num(
            &key("expected_hours_per_year"),
            found.expected.hours_per_year.as_hours(),
            1e-6,
        );
        pins::num(
            &key("expected_energy_gwh_per_year"),
            found.expected.energy_per_year.as_gigawatt_hours(),
            1e-6,
        );
        assert!(
            found.determined(),
            "{name}, units of {unit_gw} GW: the answer is not determined (scan never rises: {}, \
             curves never rise: {}, one less is over: {})",
            found.scan_never_rises,
            found.curves_never_rise,
            found.one_less_is_over
        );
    }
    println!(
        "TIMING {name}: {:.1} s, {} grid points of 0.1 GW worked out ({} MW step)",
        started.elapsed().as_secs_f64(),
        curve.points().count(),
        GRID_STEP_MW
    );
}

/// The central case: cables at the central, low and high factors, with the
/// Committee's flexible demand, under both store rules.
#[test]
fn the_central_case_at_the_standard() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let inputs = with_flexibility(load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap());
    for (case, factor) in cable_factors() {
        for (rule, policy) in RULES {
            figures(
                &format!("central_{case}_{rule}"),
                &central_scenario(factor, policy),
                &inputs,
                &format!(
                    "central.ccc2050.backup.{case}_{rule}_three_hours_average_availability_gw"
                ),
            );
        }
    }
}

/// The cables alone, with no flexible demand.
#[test]
fn the_cables_alone_at_the_standard() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let inputs = load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap();
    let factor = cable_factors()[0].1;
    for (rule, policy) in RULES {
        figures(
            &format!("cables_only_{rule}"),
            &central_scenario(factor, policy),
            &inputs,
            &format!(
                "central.ccc2050.backup.cables_only_{rule}_three_hours_average_availability_gw"
            ),
        );
    }
}

/// No imports and no flexible demand: the heated file as the Committee
/// publishes it.
#[test]
fn no_imports_at_the_standard() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = load(HEATED);
    let inputs = load_run_inputs(&base, &root()).unwrap();
    for (rule, policy) in RULES {
        let mut scenario = base.clone();
        scenario.dispatch.policy = policy;
        figures(
            &format!("no_imports_{rule}"),
            &scenario,
            &inputs,
            &format!("ccc2050_backup.{rule}_three_hours_average_availability_gw"),
        );
    }
}

/// Every advantage at once (managed charging, the Committee's flexibility,
/// firm imports), under the top-up rule, as the existing pin is.
#[test]
fn every_advantage_at_the_standard() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let scenario = load(HEATED);
    let mut inputs = load_multi_zone_inputs(&scenario, &root()).unwrap();
    grid_adequacy::managed_charging(&scenario.zones[0], &mut inputs.zones[0].inputs).unwrap();
    inputs.zones[0].inputs.demand = shift_load(
        &inputs.zones[0].inputs.demand,
        FLEX_WINDOW,
        Power::gigawatts(FLEX_GW),
    )
    .unwrap();
    grid_adequacy::firm_imports(
        &mut inputs.zones[0].inputs,
        Power::gigawatts(INTERCONNECTION_GW),
    )
    .unwrap();
    let single = inputs.zones[0].inputs.clone();
    let mut topped_up = scenario.clone();
    topped_up.dispatch.policy = DispatchPolicyKind::TopUp;
    figures(
        "all_four_top_up",
        &topped_up,
        &single,
        "ccc2050_backup.all_four_top_up_three_hours_average_availability_gw",
    );
}

/// The Committee's published 38.28 GW fleet, central case and no imports,
/// under the surplus-only rule, in units of 0.45 GW.
#[test]
fn the_published_fleet_expected_hours_and_energy() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let sizes = unit_sizes();
    let central_inputs = with_flexibility(load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap());
    let plain_inputs = load_run_inputs(&load(HEATED), &root()).unwrap();
    let cases: [(&str, Scenario, &RunInputs); 2] = [
        (
            "central",
            central_scenario(cable_factors()[0].1, DispatchPolicyKind::RuleBased),
            &central_inputs,
        ),
        ("no_imports", load(HEATED), &plain_inputs),
    ];
    for (name, scenario, inputs) in cases {
        let mut curve = ReliabilityCurve::new(
            PooledCase::new(&scenario, inputs).unwrap(),
            Execution::Parallel,
        );
        let (expected, counted) = expected_at_fleet(
            &mut curve,
            BACKUP,
            Power::gigawatts(PUBLISHED_GW),
            Power::gigawatts(0.45),
            &sizes,
            Power::gigawatts(0.0),
        )
        .unwrap();
        check_table(&format!("published fleet, {name}"), &counted);
        // The same fleet at average availability, the same test of a short
        // half-hour: the figure to put beside the one with breakdowns.
        let average = Shortfall::of(&run(&scenario, inputs).unwrap());
        println!(
            "PUBLISHED FLEET {name}: {PUBLISHED_GW} GW in units of 0.45 GW (the rule: \
             {UNIT_COUNT_RULE}): expected hours short {:.2} a year, expected energy not served \
             {:.2} GWh a year; at average availability (no breakdowns), the same test of a short \
             half-hour: {:.3} hours and {:.1} GWh a year; curves never rise: {}; counted \
             {counted:?}",
            expected.hours_per_year.as_hours(),
            expected.energy_per_year.as_gigawatt_hours(),
            average.time_short_per_year.as_hours(),
            average.unserved_per_year.as_gigawatt_hours(),
            curve.never_rises()
        );
        pins::num(
            &format!(
                "reliability_with_breakdowns.published_fleet.{name}.average_availability_hours_per_year"
            ),
            average.time_short_per_year.as_hours(),
            1e-6,
        );
        pins::num(
            &format!(
                "reliability_with_breakdowns.published_fleet.{name}.average_availability_energy_gwh_per_year"
            ),
            average.unserved_per_year.as_gigawatt_hours(),
            1e-6,
        );
        let key = |what: &str| format!("reliability_with_breakdowns.published_fleet.{name}.{what}");
        pins::num(
            &key("expected_hours_per_year"),
            expected.hours_per_year.as_hours(),
            1e-6,
        );
        pins::num(
            &key("expected_energy_gwh_per_year"),
            expected.energy_per_year.as_gigawatt_hours(),
            1e-6,
        );
        assert!(curve.never_rises(), "{name}");
    }
}

/// The central case (62%, surplus-only, 0.45 GW units) with the need raised
/// by 1.8 GW for reserve: every table state lowered by 1.8 GW.
#[test]
fn the_central_case_with_a_reserve() {
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let inputs = with_flexibility(load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap());
    let scenario = central_scenario(cable_factors()[0].1, DispatchPolicyKind::RuleBased);
    let mut curve = ReliabilityCurve::new(
        PooledCase::new(&scenario, &inputs).unwrap(),
        Execution::Parallel,
    );
    let found = fleet_at_standard(
        &mut curve,
        BACKUP,
        Power::gigawatts(0.45),
        &unit_sizes(),
        Power::gigawatts(RESERVE_GW),
        Power::gigawatts(pins::value(
            "central.ccc2050.backup.central_rule_based_three_hours_average_availability_gw",
        )),
    )
    .unwrap();
    print_figure(
        "central_62_rule_based_with_reserve",
        &found,
        f64::NAN,
        f64::NAN,
    );
    check_table("central with reserve", &found.technologies);
    let key = |what: &str| format!("reliability_with_breakdowns.central_reserve.{what}");
    pins::num(&key("fleet_gw"), found.fleet.as_gigawatts(), 0.0);
    pins::num(
        &key("expected_hours_per_year"),
        found.expected.hours_per_year.as_hours(),
        1e-6,
    );
    pins::num(
        &key("expected_energy_gwh_per_year"),
        found.expected.energy_per_year.as_gigawatt_hours(),
        1e-6,
    );
    assert!(found.determined());
}
