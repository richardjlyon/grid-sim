//! F-35: the 2024 emissions total counts coal as well as gas.
//!
//! The coal factor on file is per MWh of coal burnt (tonnes of CO2 per MWh
//! of fuel, gross calorific value), so coal's emissions are its generation
//! divided by a coal station efficiency, times that factor. The efficiency
//! is the published figure for coal-fired stations (DUKES Table 5.10.C),
//! held in `data/reference/prices-2024.toml` the way the gas efficiency is.
//!
//! The check that stands in for the old mark 1 (decision D-2): the 2024
//! total rises by exactly coal's generation / efficiency × fuel factor, to
//! within 0.001 Mt, and by nothing else.
//!
//! The three literals below are the independent source of truth for the
//! check, written from the published sources, not read back from the file:
//! the efficiency from DUKES Table 5.10.C, coal-fired stations, 2024
//! (41.51 %); the fuel factor from the UK Government GHG Conversion Factors
//! 2024 (0.3153 t CO2 per MWh, gross CV); and the 2024 total before this
//! change (gas only, 27.40044772506372 Mt, the old regression pin).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use grid_adequacy::{load_pricing_inputs, load_run_inputs, price_run_unvalidated, run};
use grid_core::scenario::Scenario;
use grid_core::units::Duration;

#[path = "common/pins.rs"]
mod pins;

const COAL_EFFICIENCY_2024: f64 = 0.4151;
const COAL_FUEL_FACTOR_CO2: f64 = 0.3153;
const GAS_ONLY_TOTAL_MT_BEFORE: f64 = 27.40044772506372;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn the_2024_total_rises_by_coals_generation_over_its_efficiency_times_the_fuel_factor() {
    let root = root();
    let scenario = Scenario::load(&root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let inputs = load_run_inputs(&scenario, &root).unwrap();
    let spec = scenario.pricing.as_ref().unwrap();
    let pricing = load_pricing_inputs(&scenario, spec, &root).unwrap();
    let result = run(&scenario, &inputs).unwrap();
    let priced = price_run_unvalidated(&result, &pricing).unwrap();

    let coal_mwh: f64 = result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == "coal")
        .expect("the 2024 fleet has coal")
        .power
        .iter()
        .map(|&p| (p * Duration::half_hour()).as_gigawatt_hours() * 1000.0)
        .sum();
    let expected_coal_mt = coal_mwh / COAL_EFFICIENCY_2024 * COAL_FUEL_FACTOR_CO2 / 1e6;
    let total_mt = priced.total_co2.as_tonnes_co2() / 1e6;
    eprintln!(
        "coal {:.4} TWh -> {expected_coal_mt:.4} Mt; total {total_mt:.5} Mt (was {GAS_ONLY_TOTAL_MT_BEFORE})",
        coal_mwh / 1e6
    );

    // Rises by exactly coal's share ...
    assert!(
        (total_mt - GAS_ONLY_TOTAL_MT_BEFORE - expected_coal_mt).abs() <= 0.001,
        "total {total_mt} Mt; before {GAS_ONLY_TOTAL_MT_BEFORE} Mt; coal should add \
         {expected_coal_mt} Mt"
    );
    // ... and nothing else is counted.
    let mut counted: Vec<&str> = priced.emissions.iter().map(|e| e.tech.as_str()).collect();
    counted.sort_unstable();
    assert_eq!(counted, ["ccgt", "coal", "ocgt"], "{counted:?}");

    pins::num("f35.coal_mt_2024", expected_coal_mt, 1e-9);
    pins::num("f35.total_co2_mt_2024", total_mt, 1e-9);
    pins::num(
        "f35.total_co2e_mt_2024",
        priced.total_co2e.as_tonnes_co2() / 1e6,
        1e-9,
    );
}

#[test]
fn the_reference_file_records_where_the_coal_efficiency_came_from() {
    let text = std::fs::read_to_string(root().join("data/reference/prices-2024.toml")).unwrap();
    let start = text
        .find("\n[efficiency.coal]")
        .expect("prices-2024.toml has an [efficiency.coal] entry");
    let block: String = text[start..]
        .lines()
        .take(24)
        .collect::<Vec<_>>()
        .join("\n");
    for needle in [
        "5.10.C",
        "DUKES_5.10.xlsx",
        "Open Government Licence",
        "2024",
        "retrieved 2026-12-21",
        "hhv = 0.4151",
    ] {
        assert!(
            block.contains(needle),
            "[efficiency.coal] lacks {needle:?}:\n{block}"
        );
    }
}

#[test]
fn the_coal_fuel_factor_in_the_prices_file_is_the_one_in_the_costs_file() {
    let prices = std::fs::read_to_string(root().join("data/reference/prices-2024.toml")).unwrap();
    let costs = std::fs::read_to_string(root().join("data/reference/costs-gb.toml")).unwrap();
    let factor = |text: &str, header: &str| -> (String, String) {
        let block = &text[text.find(header).unwrap_or_else(|| panic!("no {header}"))..];
        let value = |key: &str| {
            block
                .lines()
                .find(|l| l.trim_start().starts_with(key))
                .unwrap()
                .split('=')
                .nth(1)
                .unwrap()
                .split('#')
                .next()
                .unwrap()
                .trim()
                .to_owned()
        };
        (
            value("co2_tonnes_per_mwh_th_hhv"),
            value("co2e_tonnes_per_mwh_th_hhv"),
        )
    };
    assert_eq!(
        factor(&prices, "[emission_factor.coal]"),
        factor(&costs, "[emission_factor.coal_electricity_generation]")
    );
}
