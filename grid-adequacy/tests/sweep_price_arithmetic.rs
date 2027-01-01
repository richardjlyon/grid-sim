//! The arithmetic behind the wind-capacity sweep's price columns, kept as a
//! check of the arithmetic only (F-07, F-08, F-09).
//!
//! The command line no longer gives these prices (they are not offered away
//! from the scenario's own wind capacity). The pinned numbers that the sweep
//! tests used to read from its output are checked here, straight from the
//! library's unvalidated functions, so a change to the arithmetic still shows.
//! Nothing here says the prices are right at 25 or 80 GW: nobody has checked
//! them against anything.
//!
//! Needs the locally built 2024 data pack.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::PathBuf;

use grid_adequacy::{
    ImportConvention, RunResult, apply_import_convention, delivered_renewable_power,
    link_export_capability, load_pricing_inputs, load_run_inputs, price_run_unvalidated, run,
};
use grid_core::pricing::{capture_ratio, price_setting_share};
use grid_core::scenario::Scenario;
use grid_core::units::{Power, Price};

const RATIO_TOL: f64 = 1e-7;
const SMP_TOL: f64 = 1e-6;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn is_wind(tech: &str) -> bool {
    matches!(tech, "offshore_wind" | "onshore_wind")
}

/// The sweep's wind capture on both bases, as the command computed it.
fn capture_both_bases(result: &RunResult, smp: &[Price]) -> (f64, f64) {
    let mut potential = vec![Power::gigawatts(0.0); result.periods()];
    for series in result
        .renewables
        .iter()
        .filter(|s| is_wind(s.tech.as_str()))
    {
        for (acc, &p) in potential.iter_mut().zip(&series.power) {
            *acc = *acc + p;
        }
    }
    let delivered_all = delivered_renewable_power(result).unwrap();
    let mut delivered = vec![Power::gigawatts(0.0); result.periods()];
    for (series, power) in result.renewables.iter().zip(&delivered_all) {
        if is_wind(series.tech.as_str()) {
            for (acc, &p) in delivered.iter_mut().zip(power) {
                *acc = *acc + p;
            }
        }
    }
    (
        capture_ratio(&potential, smp).unwrap().unwrap(),
        capture_ratio(&delivered, smp).unwrap().unwrap(),
    )
}

struct Setup {
    scenario: Scenario,
    inputs: grid_adequacy::RunInputs,
    pricing: grid_adequacy::PricingInputs,
    reference_wind_gw: f64,
}

fn setup() -> Setup {
    let root = root();
    assert!(
        root.join("data/packs/2024/processed/demand_2024.parquet")
            .exists(),
        "2024 data pack is missing"
    );
    let scenario = Scenario::load(&root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    let pricing =
        load_pricing_inputs(&scenario, scenario.pricing.as_ref().unwrap(), &root).unwrap();
    let reference_wind_gw = scenario.zones[0]
        .fleet
        .iter()
        .filter(|e| is_wind(e.technology.as_str()))
        .map(|e| e.capacity_gw.as_gigawatts())
        .sum();
    Setup {
        scenario,
        inputs,
        pricing,
        reference_wind_gw,
    }
}

fn scaled(setup: &Setup, target_gw: f64) -> Scenario {
    let factor = target_gw / setup.reference_wind_gw;
    let mut scaled = setup.scenario.clone();
    for entry in &mut scaled.zones[0].fleet {
        if is_wind(entry.technology.as_str()) {
            entry.capacity_gw = entry.capacity_gw * factor;
        }
    }
    scaled
}

#[test]
fn the_old_sweep_price_rows_are_still_reproduced_by_the_arithmetic() {
    let s = setup();
    let mut ratios = Vec::new();
    for gw in [25.0_f64, 30.0, 60.0, 80.0] {
        let result = run(&scaled(&s, gw), &s.inputs).unwrap();
        let priced = price_run_unvalidated(&result, &s.pricing).unwrap();
        let (potential, _) = capture_both_bases(&result, &priced.smp);
        pins::num(
            &format!("gb2024.wind_sweep.{gw}gw.mean_smp_gbp_per_mwh"),
            priced.smp_time_weighted_mean.as_pounds_per_megawatt_hour(),
            SMP_TOL,
        );
        pins::num(
            &format!("gb2024.wind_sweep.{gw}gw.capture_ratio"),
            potential,
            RATIO_TOL,
        );
        ratios.push(potential);
        if gw == 60.0 {
            // The 60 GW row's gas price-setting share, once a literal in the CLI test.
            let techs: Vec<String> = s
                .pricing
                .srmc
                .keys()
                .map(|t| t.as_str().to_owned())
                .collect();
            let techs: Vec<&str> = techs.iter().map(String::as_str).collect();
            let share = 100.0 * price_setting_share(&priced.setter, &techs);
            assert!((share - 46.46516393442623).abs() <= 1e-3, "{share}");
        }
    }
    assert!(
        ratios.windows(2).all(|w| w[0] > w[1]),
        "capture no longer declines: {ratios:?}"
    );
}

#[test]
fn the_old_import_bracket_capture_pins_are_still_reproduced_by_the_arithmetic() {
    let s = setup();
    let export_capacity = link_export_capability(&s.scenario).unwrap().unwrap();
    for gw in [40.0_f64, 60.0, 80.0] {
        let scaled = scaled(&s, gw);
        let frozen = run(&scaled, &s.inputs).unwrap();
        let conventions: [(&str, RunResult); 3] = [
            ("frozen", frozen),
            ("zero", {
                let v =
                    apply_import_convention(&scaled, &s.inputs, &ImportConvention::ZeroInSurplus)
                        .unwrap();
                run(&scaled, &v).unwrap()
            }),
            ("export", {
                let v = apply_import_convention(
                    &scaled,
                    &s.inputs,
                    &ImportConvention::ExportInSurplus { export_capacity },
                )
                .unwrap();
                run(&scaled, &v).unwrap()
            }),
        ];
        // Each convention is priced on its own run, as the command did.
        for (name, result) in &conventions {
            let priced = price_run_unvalidated(result, &s.pricing).unwrap();
            let (potential, delivered) = capture_both_bases(result, &priced.smp);
            pins::num(
                &format!("gb2024.imports_{name}.{gw}gw.capture_potential"),
                potential,
                RATIO_TOL,
            );
            pins::num(
                &format!("gb2024.imports_{name}.{gw}gw.capture_delivered"),
                delivered,
                RATIO_TOL,
            );
        }
    }
}
