//! The central case of the Committee's 2050 pathway
//! (`pathway-imports-and-flexibility`, approved 20 December 2026; the
//! second hostile review's finding F-05).
//!
//! The no-imports, no-flexibility run is the hard end. The central case
//! switches on what the publisher planned: the cables, at the share of
//! their rating the government counts on in a shortage; the Committee's
//! own 32.55 GW of flexible demand; and its electrolysers, on surplus
//! only. The definition and the list of figures were fixed in
//! `docs/notes/publication-gate-results.md` before any run. Nothing here
//! has a pass mark: nobody else has published these figures.
//!
//! Also here: each central file is its publisher's file with the stated
//! changes and no others.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use grid_adequacy::{
    ELECTROLYSIS_LABEL, RunInputs, RunResult, STRESS_IMPORTS_LABEL, capacity_requirement,
    load_run_inputs, run, shift_load,
};
use grid_core::scenario::{DispatchPolicyKind, ElectrolysisSpec, Scenario};
use grid_core::units::{Energy, PerUnit, Power};

/// The central case of `scenarios/ccc-cb7-bp-2050-40y-heated.toml`.
const HEATED_CENTRAL: &str = "scenarios/ccc-cb7-bp-2050-40y-heated-central.toml";

/// The technology whose fleet is sized, and the Committee's own fleet.
const BACKUP: &str = "low_carbon_dispatchable";
const PUBLISHED_GW: f64 = 38.28;

/// The Committee's flexible demand at peak (sheet 7.5.3, row 23), and the
/// window it may move within: 48 hours, the most generous of the three
/// the backup range was tried with (`acceptance_foresight_bookend.rs`).
const FLEX_GW: f64 = 32.55;
const FLEX_WINDOW: usize = 96;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn load(rel: &str) -> Scenario {
    Scenario::load(&root().join(rel)).unwrap()
}

/// The three cable factors of `data/reference/interconnector-derating.toml`.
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

/// (base file, electrolyser GW, yearly ceiling TWh, share of firm demand
/// taken out). The same table as `scripts/central-case/build.py`.
fn cases() -> [(&'static str, f64, f64, f64); 5] {
    [
        ("ccc-cb7-bp-2050-40y-heated", 20.0, 98.7492, 0.0),
        ("ccc-cb7-bp-2050", 20.0, 89.0, 0.0),
        ("ccc-cb7-bp-2035", 8.0, 29.0, 0.0),
        (
            "fes2025-ee-2050",
            14.71,
            81.910 * 784.736 / (784.736 - 14.959 - 41.469),
            81.910 / (784.736 - 14.959 - 41.469),
        ),
        (
            "fes2025-ee-2035",
            1.51,
            7.360 * 450.076 / (450.076 - 9.004 - 25.923),
            7.360 / (450.076 - 9.004 - 25.923),
        ),
    ]
}

/// A central file is its publisher's file with the cable live at the
/// weighted factor, the electrolysers added, and (NESO only) electrolysis
/// taken out of firm demand. Name and description apart, nothing else.
#[test]
fn each_central_file_is_its_publishers_file_with_the_stated_changes_and_no_others() {
    let factor = cable_factors()[0].1;
    for (base, capacity_gw, ceiling_twh, firm_share) in cases() {
        let central = load(&format!("scenarios/{base}-central.toml"));
        let mut expected = load(&format!("scenarios/{base}.toml"));
        expected.name.clone_from(&central.name);
        expected.description.clone_from(&central.description);
        assert_eq!(central.name, format!("{base}-central"));
        assert_eq!(expected.links.len(), 1, "{base}: one aggregate cable");
        let link = &mut expected.links[0];
        assert_eq!(link.availability, PerUnit::new(0.0), "{base}: inert before");
        link.name = Some("aggregate-interconnection-stress".to_owned());
        link.availability = PerUnit::new(1.0);
        link.stress_factor = Some(PerUnit::new(factor));
        let demand = &mut expected.zones[0].demand;
        assert!(demand.electrolysis.is_none(), "{base}");
        demand.electrolysis = Some(ElectrolysisSpec {
            capacity_gw: Power::gigawatts(capacity_gw),
            annual_energy_twh: Some(Energy::gigawatt_hours(
                (ceiling_twh * 1e4).round() / 1e4 * 1000.0,
            )),
        });
        if firm_share > 0.0 {
            demand.annual_scale *= 1.0 - firm_share;
        }
        // The yearly ceiling and the scale are written to the file in
        // decimal, so compare them to rounding and everything else exactly.
        let (got, want) = (&central.zones[0].demand, &expected.zones[0].demand);
        assert!(
            (got.annual_scale - want.annual_scale).abs() < 1e-12 * want.annual_scale,
            "{base}: annual_scale {} against {}",
            got.annual_scale,
            want.annual_scale
        );
        let twh = |spec: &Option<ElectrolysisSpec>| {
            spec.as_ref()
                .unwrap()
                .annual_energy_twh
                .unwrap()
                .as_gigawatt_hours()
                / 1000.0
        };
        assert!(
            (twh(&got.electrolysis) - twh(&want.electrolysis)).abs() < 1e-9,
            "{base}: electrolysis ceiling"
        );
        let mut central = central;
        central.zones[0].demand.annual_scale = expected.zones[0].demand.annual_scale;
        central.zones[0]
            .demand
            .electrolysis
            .clone_from(&expected.zones[0].demand.electrolysis);
        assert_eq!(central, expected, "{base}: something else differs");
    }
}

/// The Committee's flexible demand, applied to a run's demand series.
fn with_flexibility(mut inputs: RunInputs) -> RunInputs {
    inputs.demand = shift_load(&inputs.demand, FLEX_WINDOW, Power::gigawatts(FLEX_GW)).unwrap();
    inputs
}

/// The heated central file at one cable factor under one store rule.
fn central_scenario(factor: f64, policy: DispatchPolicyKind) -> Scenario {
    let mut scenario = load(HEATED_CENTRAL);
    scenario.links[0].stress_factor = Some(PerUnit::new(factor));
    scenario.dispatch.policy = policy;
    scenario
}

const RULES: [(&str, DispatchPolicyKind); 2] = [
    ("top_up", DispatchPolicyKind::TopUp),
    ("rule_based", DispatchPolicyKind::RuleBased),
];

/// Pin the smallest backup fleet, with no loss and at three hours short a
/// year with every plant at its average availability (not the GB standard,
/// which counts breakdowns: `reliability_with_breakdowns.rs`). Printed
/// beside it: what the run at that fleet leaves unserved and its deepest
/// half-hour.
fn pin_backup(name: &str, scenario: &Scenario, inputs: &RunInputs) -> (f64, f64) {
    let needed = capacity_requirement(scenario, inputs, BACKUP).expect("solvable");
    let (zero_loss, standard) = (
        needed.zero_loss.as_gigawatts(),
        needed.at_three_hours_average_availability.as_gigawatts(),
    );
    assert!(standard <= zero_loss, "{name}");
    pins::num(&format!("central.ccc2050.backup.{name}_gw"), zero_loss, 0.0);
    pins::num(
        &format!("central.ccc2050.backup.{name}_three_hours_average_availability_gw"),
        standard,
        0.0,
    );
    let mut sized = scenario.clone();
    for entry in sized.zones.iter_mut().flat_map(|z| &mut z.fleet) {
        if entry.technology.as_str() == BACKUP {
            entry.capacity_gw = Power::gigawatts(standard);
        }
    }
    let at = grid_adequacy::Shortfall::of(&run(&sized, inputs).expect("runs"));
    println!(
        "backup, {name}: {zero_loss} GW with no loss, {standard} GW at three hours short a year \
         with plant at average availability ({:.2} hours, {:.3} TWh a year not served, deepest \
         half-hour {:.2} GW)",
        at.time_short_per_year.as_hours(),
        at.unserved_per_year.as_gigawatt_hours() / 1000.0,
        at.largest.as_gigawatts()
    );
    (zero_loss, standard)
}

/// THE CENTRAL BACKUP FIGURE: cables in a shortage at the government's
/// factor, the Committee's flexible demand, its electrolysers on surplus.
/// Under both store rules, at the central, low and high cable factors.
#[test]
fn the_central_backup_requirement_is_pinned() {
    let inputs = with_flexibility(load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap());
    for (case, factor) in cable_factors() {
        for (rule, policy) in RULES {
            let (zero_loss, _) = pin_backup(
                &format!("{case}_{rule}"),
                &central_scenario(factor, policy),
                &inputs,
            );
            assert!(
                zero_loss > PUBLISHED_GW || pins::measuring(),
                "{case}, {rule}: {zero_loss} GW is inside the published {PUBLISHED_GW} GW: \
                 the conclusion has changed and must be restated"
            );
        }
    }
}

/// What each part of the central case does alone: the cables without the
/// flexible demand. (The flexible demand without the cables is the pinned
/// `ccc2050_backup.flexibility_gw`.)
#[test]
fn the_cables_alone_requirement_is_pinned() {
    let inputs = load_run_inputs(&load(HEATED_CENTRAL), &root()).unwrap();
    let factor = cable_factors()[0].1;
    for (rule, policy) in RULES {
        pin_backup(
            &format!("cables_only_{rule}"),
            &central_scenario(factor, policy),
            &inputs,
        );
    }
}

/// Yearly totals of a series, GWh, by calendar year, in order.
fn by_year(result: &RunResult, series: &[Power]) -> Vec<f64> {
    let mut years: Vec<(i64, f64)> = Vec::new();
    for (t, power) in series.iter().enumerate() {
        let (year, _, _) = result.start.plus_periods(t as i64).civil_date();
        match years.last_mut() {
            Some((last, total)) if *last == year => *total += power.as_gigawatts() * 0.5,
            _ => years.push((year, power.as_gigawatts() * 0.5)),
        }
    }
    years.into_iter().map(|(_, gwh)| gwh).collect()
}

fn labelled<'r>(result: &'r RunResult, label: &str) -> &'r [Power] {
    &result
        .exogenous
        .iter()
        .find(|s| s.label == label)
        .unwrap_or_else(|| panic!("no {label} series"))
        .power
}

/// THE CENTRAL SHORTFALL FIGURE: the same system with the Committee's own
/// 38.28 GW of backup. How many of the forty years are short, how much
/// energy a year, and what the cables and electrolysers do.
#[test]
fn the_central_shortfall_at_the_published_backup_is_pinned() {
    let file = load(HEATED_CENTRAL);
    let own = file.zones[0]
        .fleet
        .iter()
        .find(|e| e.technology.as_str() == BACKUP)
        .unwrap()
        .capacity_gw
        .as_gigawatts();
    assert!(
        (own - PUBLISHED_GW).abs() < 1e-9,
        "the file's backup is {own} GW"
    );
    let inputs = with_flexibility(load_run_inputs(&file, &root()).unwrap());
    for (case, factor) in cable_factors() {
        for (rule, policy) in RULES {
            let result = run(&central_scenario(factor, policy), &inputs).unwrap();
            let key = |what: &str| format!("central.ccc2050.shortfall.{case}_{rule}.{what}");
            let mut unserved = by_year(&result, &result.unserved);
            assert_eq!(unserved.len(), 40);
            let years = unserved.len() as f64;
            let short = unserved.iter().filter(|gwh| **gwh > 0.0).count();
            let mean = unserved.iter().sum::<f64>() / years / 1000.0;
            unserved.sort_by(f64::total_cmp);
            let (middle, worst) = (unserved[20] / 1000.0, unserved[39] / 1000.0);
            let imports = by_year(&result, labelled(&result, STRESS_IMPORTS_LABEL));
            let imports_mean = imports.iter().sum::<f64>() / years / 1000.0;
            let electrolysis = by_year(&result, labelled(&result, ELECTROLYSIS_LABEL));
            let electrolysis_mean = -electrolysis.iter().sum::<f64>() / years / 1000.0;
            let curtailment = result.total_curtailment().as_gigawatt_hours() / years / 1000.0;
            let hours = result
                .unserved
                .iter()
                .filter(|p| p.as_gigawatts() > 1e-6)
                .count() as f64
                * 0.5
                / years;
            let deepest = result
                .unserved
                .iter()
                .map(|p| p.as_gigawatts())
                .fold(0.0, f64::max);
            pins::text(&key("years_short"), short);
            pins::num(&key("unserved_twh_a_year"), mean, 1e-6);
            pins::num(&key("middle_year_unserved_twh"), middle, 1e-6);
            pins::num(&key("worst_year_unserved_twh"), worst, 1e-6);
            pins::num(&key("hours_short_a_year"), hours, 1e-6);
            pins::num(&key("deepest_shortfall_gw"), deepest, 1e-6);
            pins::num(&key("cable_imports_twh_a_year"), imports_mean, 1e-6);
            pins::num(&key("electrolysis_twh_a_year"), electrolysis_mean, 1e-6);
            pins::num(&key("curtailment_twh_a_year"), curtailment, 1e-6);
            println!(
                "shortfall, {case} cables, {rule}: {short} of 40 years short; unserved \
                 {mean:.2} TWh a year (middle {middle:.2}, worst {worst:.2}); {hours:.0} hours \
                 a year; deepest {deepest:.1} GW; cables {imports_mean:.2}, electrolysers \
                 {electrolysis_mean:.2}, thrown away {curtailment:.2} TWh a year"
            );
        }
    }
}
