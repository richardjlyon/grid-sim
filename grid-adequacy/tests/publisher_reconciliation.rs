//! Publisher reconciliation: does a scenario that claims to be a
//! published pathway reproduce that pathway's own annual energy by
//! technology, its demand and its peak?
//!
//! TOLERANCES, stated before the first run: 10% or 2 TWh, whichever is
//! larger, for each technology and for net imports; 1% for annual
//! demand; 5% for peak demand. Weather-driven output is compared as
//! potential (the publisher's generation plus its stated curtailment),
//! because the model's renewable series are potential output. Multi-year
//! runs are compared as annual means.
//!
//! The reconciliations that fail are `#[ignore]`d with the finding. They
//! are not to be made to pass by changing a tolerance or a scenario here:
//! the remedy is a Phase B decision (C-03).
//!
//! PUBLICATION GATE, CHECK 4 (`docs/notes/independent-check.md`, fixed on
//! 20 December 2026 before these rows were first run, commit d219826).
//! This file is comparisons B (NESO) and C (the Committee). A row is
//! FITTED when the scenario's input was set from that very figure (yearly
//! demand; wind and solar output; Clean Power 2030 trade) and FREE when
//! the model has to work it out. Only free rows count. Rows added for
//! check 4, at the same tolerances: curtailment, output from storage,
//! imports and exports taken separately, and for the Committee's
//! forty-year file the energy short and the energy spare.
//!
//! SOURCES, all in the fetched packs:
//! - CCC: CB7 charts workbook, sheet 7.5.3, "Generation mix". Average
//!   weather year; includes surplus electricity used for electrolysis.
//!   The CCC publishes no peak demand.
//! - FES 2025 Electric Engagement: ES1 v006 (networked connections),
//!   ED1 v006 for demand and peak.
//! - CP2030 Further Flex and Renewables: Clean Power 2030 data workbook,
//!   sheet ES1 (2030), ED1 for demand and peak.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use grid_adequacy::{
    ELECTROLYSIS_LABEL, ExogenousSupply, RunResult, STRESS_IMPORTS_LABEL, load_run_inputs, run,
    shift_load,
};
use grid_core::scenario::{DispatchPolicyKind, ExogenousReliability, Scenario};
use grid_core::trace::Trace;
use grid_core::units::{Energy, Power};

const TECH_TOLERANCE: f64 = 0.10;
const TECH_FLOOR_TWH: f64 = 2.0;
const DEMAND_TOLERANCE: f64 = 0.01;
const PEAK_TOLERANCE: f64 = 0.05;

/// One pathway year as its publisher states it, TWh per year and GW.
struct Published {
    scenario: &'static str,
    demand_twh: f64,
    peak_gw: Option<f64>,
    net_imports_twh: f64,
    /// (model technologies summed, publisher's TWh).
    generation: &'static [(&'static [&'static str], f64)],
    /// Check 4 rows the publisher states, TWh per year.
    extras: Extras,
}

/// Rows added for check 4. `None` where the publisher gives no figure,
/// or where the scenario's input was fitted to it.
#[derive(Clone, Copy)]
struct Extras {
    curtailment_twh: Option<f64>,
    storage_output_twh: Option<f64>,
    imports_twh: Option<f64>,
    exports_twh: Option<f64>,
}

const CCC_2035: Published = Published {
    scenario: "scenarios/ccc-cb7-bp-2035.toml",
    demand_twh: 443.541,
    peak_gw: None,
    net_imports_twh: 61.03 - 45.67,
    generation: &[
        (&["offshore_wind"], 260.31),
        (&["onshore_wind"], 73.39),
        (&["solar"], 60.59),
        (&["nuclear"], 44.37),
        (&["beccs"], 7.64),
        (&["low_carbon_dispatchable"], 20.54),
        (&["ccgt", "ocgt"], 14.19),
        (&["other_generation"], 29.09),
    ],
    extras: Extras {
        curtailment_twh: None,
        storage_output_twh: None,
        imports_twh: Some(61.03),
        exports_twh: Some(45.67),
    },
};

const CCC_2050_GENERATION: &[(&[&str], f64)] = &[
    (&["offshore_wind"], 509.34),
    (&["onshore_wind"], 107.42),
    (&["solar"], 92.59),
    (&["nuclear"], 78.81),
    (&["beccs"], 9.93),
    (&["low_carbon_dispatchable"], 47.65),
    (&["other_generation"], 22.55),
];

const CCC_2050_EXTRAS: Extras = Extras {
    curtailment_twh: None,
    storage_output_twh: None,
    imports_twh: Some(82.43),
    exports_twh: Some(84.14),
};

/// The Committee's 2050 backup output, and the surplus it sends to
/// electrolysis (scenario header; outside its 692.025 TWh of demand).
const CCC_2050_BACKUP_TWH: f64 = 47.65;
const CCC_2050_SURPLUS_ELECTROLYSIS_TWH: f64 = 89.0;
const BALANCE_TOLERANCE: f64 = 0.10;

const CCC_2050: Published = Published {
    scenario: "scenarios/ccc-cb7-bp-2050.toml",
    demand_twh: 692.025,
    peak_gw: None,
    net_imports_twh: 82.43 - 84.14,
    generation: CCC_2050_GENERATION,
    extras: CCC_2050_EXTRAS,
};

/// The scenario behind the published CCC figures. Its demand is the
/// CCC's 692.025 TWh grossed up by 1.109542 for network losses; the 89 TWh
/// of surplus electrolysis stays out of firm demand (scenario header).
const CCC_2050_HEATED: Published = Published {
    scenario: "scenarios/ccc-cb7-bp-2050-40y-heated.toml",
    demand_twh: 692.025 * 1.109_542,
    peak_gw: None,
    net_imports_twh: 82.43 - 84.14,
    generation: CCC_2050_GENERATION,
    extras: CCC_2050_EXTRAS,
};

const FES_2035: Published = Published {
    scenario: "scenarios/fes2025-ee-2035.toml",
    demand_twh: 450.076,
    peak_gw: Some(82.042),
    net_imports_twh: -47.826,
    generation: &[
        (&["offshore_wind"], 267.388 + 2.048),
        (&["onshore_wind"], 82.416 + 12.342),
        (&["solar"], 50.393 + 13.042),
        (&["nuclear"], 37.221),
        (&["beccs"], 26.823),
        (&["biomass"], 1.594),
        (&["waste"], 13.115),
        (&["hydro"], 3.933),
        (&["ccgt_ccs"], 23.575),
        (&["ccgt", "ocgt"], 12.995 + 0.470 + 0.039 + 1.099 + 0.029),
        (&["hydrogen_turbine"], 0.207 + 1.097),
    ],
    extras: Extras {
        curtailment_twh: Some(2.048 + 12.342 + 13.042),
        storage_output_twh: Some(36.850 + 14.640),
        imports_twh: Some(41.259),
        exports_twh: Some(89.085),
    },
};

const FES_2050: Published = Published {
    scenario: "scenarios/fes2025-ee-2050.toml",
    demand_twh: 784.736,
    peak_gw: Some(143.625),
    net_imports_twh: -5.645,
    generation: &[
        (&["offshore_wind"], 368.622 + 20.090),
        (&["onshore_wind"], 105.753 + 21.564),
        (&["solar"], 89.262 + 14.281),
        (&["nuclear"], 143.435),
        (&["beccs"], 32.592),
        (&["biomass"], 0.369),
        (&["waste"], 9.544),
        (&["hydro"], 4.647),
        (&["ccgt_ccs"], 49.714),
        (&["ccgt", "ocgt"], 0.226 + 0.004 + 0.008),
        (&["hydrogen_turbine"], 0.150 + 1.730 + 9.830),
    ],
    extras: Extras {
        curtailment_twh: Some(20.090 + 21.564 + 14.281),
        storage_output_twh: Some(32.239 + 23.611),
        imports_twh: Some(63.807),
        exports_twh: Some(69.453),
    },
};

const CP2030: Published = Published {
    scenario: "scenarios/cp2030-gb-copperplate.toml",
    // Generation side, as the engine's demand is: ED1 "GB Total System
    // Demand - Minus electrolysis". The 287.0 compared here until 19
    // December 2026 is NESO's CONSUMER demand, before network losses.
    demand_twh: 315.162,
    peak_gw: Some(62.357),
    net_imports_twh: 21.596 - 57.606,
    generation: &[
        (&["offshore_wind"], 186.665 + 10.80),
        (&["onshore_wind"], 57.758 + 12.44),
        (&["solar"], 44.691 + 4.98),
        (&["nuclear"], 25.323),
        (&["biomass"], 11.664 + 0.491 + 3.445),
        (&["hydro"], 3.491),
        (&["ccgt"], 15.058 + 11.782),
    ],
    // Trade is fitted (the rule is sized to NESO's totals); NESO's
    // storage output is not compared.
    extras: Extras {
        curtailment_twh: Some(10.80 + 12.44 + 4.98),
        storage_output_twh: None,
        imports_twh: None,
        exports_twh: None,
    },
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run_scenario(rel: &str) -> RunResult {
    let scenario = Scenario::load(&root().join(rel)).unwrap();
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    run(&scenario, &inputs).unwrap()
}

/// Compares quantities and collects those outside their tolerance.
struct Comparison {
    scenario: &'static str,
    misses: Vec<String>,
}

impl Comparison {
    fn check(&mut self, what: &str, model: f64, publisher: f64, allowed: f64, unit: &str) {
        let line = format!("{what}: model {model:.1}, publisher {publisher:.1} {unit}");
        let missed = (model - publisher).abs() > allowed;
        println!(
            "{} {} {line} (allowed +/-{allowed:.1})",
            self.scenario,
            if missed { "MISS" } else { "pass" }
        );
        if missed {
            self.misses.push(line);
        }
    }

    fn assert_none_missed(self) {
        assert!(
            self.misses.is_empty(),
            "{}: {:#?}",
            self.scenario,
            self.misses
        );
    }
}

/// Annual mean of an energy total, TWh.
fn annual_twh(result: &RunResult, energy: Energy) -> f64 {
    let years = result.demand.len() as f64 / (365.25 * 48.0);
    energy.as_gigawatt_hours() / 1000.0 / years
}

fn assert_demand_reconciles(published: &Published) {
    let result = run_scenario(published.scenario);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    compare.check(
        "annual demand",
        annual_twh(&result, result.total_demand_energy()),
        published.demand_twh,
        DEMAND_TOLERANCE * published.demand_twh,
        "TWh",
    );
    if let Some(peak) = published.peak_gw {
        let model = result
            .demand
            .iter()
            .map(|p| p.as_gigawatts())
            .fold(0.0, f64::max);
        compare.check("peak demand", model, peak, PEAK_TOLERANCE * peak, "GW");
    }
    compare.assert_none_missed();
}

fn assert_supply_reconciles(published: &Published) {
    let result = run_scenario(published.scenario);
    let allowed = |twh: f64| (TECH_TOLERANCE * twh.abs()).max(TECH_FLOOR_TWH);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    compare.check(
        "net imports",
        annual_twh(&result, result.net_imports_energy()),
        published.net_imports_twh,
        allowed(published.net_imports_twh),
        "TWh",
    );
    for (techs, twh) in published.generation {
        let energy = result
            .renewables
            .iter()
            .chain(&result.thermal)
            .filter(|s| techs.contains(&s.tech.as_str()))
            .map(|s| RunResult::total_energy(&s.power))
            .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e);
        compare.check(
            &techs.join("+"),
            annual_twh(&result, energy),
            *twh,
            allowed(*twh),
            "TWh",
        );
    }
    compare.assert_none_missed();
}

/// Energy of the positive (`sign` +1) or negative (`sign` -1) part of
/// the traded series, as a positive annual mean, TWh.
fn traded_twh(result: &RunResult, sign: f64) -> f64 {
    let gwh: f64 = result
        .exogenous
        .iter()
        .filter(|series| series.imports)
        .flat_map(|series| &series.power)
        .map(|p| (sign * p.as_gigawatts()).max(0.0) * 0.5)
        .sum();
    annual_twh(result, Energy::gigawatt_hours(gwh))
}

/// Check 4 rows: curtailment, output from storage, imports and exports.
fn assert_surplus_storage_and_trade_reconcile(published: &Published) {
    let result = run_scenario(published.scenario);
    let allowed = |twh: f64| (TECH_TOLERANCE * twh.abs()).max(TECH_FLOOR_TWH);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    let extras = published.extras;
    if let Some(twh) = extras.curtailment_twh {
        let model = annual_twh(&result, result.total_curtailment());
        compare.check("curtailment", model, twh, allowed(twh), "TWh");
    }
    if let Some(twh) = extras.storage_output_twh {
        let model = annual_twh(
            &result,
            RunResult::total_energy(&result.storage_discharge()),
        );
        compare.check("output from storage", model, twh, allowed(twh), "TWh");
    }
    if let Some(twh) = extras.imports_twh {
        compare.check(
            "imports",
            traded_twh(&result, 1.0),
            twh,
            allowed(twh),
            "TWh",
        );
    }
    if let Some(twh) = extras.exports_twh {
        compare.check(
            "exports",
            traded_twh(&result, -1.0),
            twh,
            allowed(twh),
            "TWh",
        );
    }
    compare.assert_none_missed();
}

/// Check 4, the Committee's forty-year file. The file has no trade, so
/// the Committee's backup and imports are added up, and its surplus
/// electrolysis and exports, and each sum is compared with what the
/// model has in its place.
fn assert_energy_short_and_spare_reconcile(published: &Published) {
    let result = run_scenario(published.scenario);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    let backup = result
        .thermal_energy("low_carbon_dispatchable")
        .unwrap_or(Energy::gigawatt_hours(0.0));
    let short = annual_twh(&result, backup + result.total_unserved());
    let committee_short = CCC_2050_BACKUP_TWH + published.extras.imports_twh.unwrap();
    compare.check(
        "energy short (backup + unserved, against backup + imports)",
        short,
        committee_short,
        BALANCE_TOLERANCE * committee_short,
        "TWh",
    );
    let spare = annual_twh(&result, result.total_curtailment());
    let committee_spare = CCC_2050_SURPLUS_ELECTROLYSIS_TWH + published.extras.exports_twh.unwrap();
    compare.check(
        "energy spare (curtailment, against surplus electrolysis + exports)",
        spare,
        committee_spare,
        BALANCE_TOLERANCE * committee_spare,
        "TWh",
    );
    println!(
        "{} backup {:.1}, unserved {:.1} TWh a year",
        published.scenario,
        annual_twh(&result, backup),
        annual_twh(&result, result.total_unserved())
    );
    compare.assert_none_missed();
}

#[test]
fn ccc_and_fes_demand_and_peak_match_their_publishers() {
    for published in [&CCC_2035, &CCC_2050, &CCC_2050_HEATED, &FES_2035, &FES_2050] {
        assert_demand_reconciles(published);
    }
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Peak 58.5 GW against NESO's 62.4; demand matches"]
fn cp2030_demand_and_peak_match_neso() {
    assert_demand_reconciles(&CP2030);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Unabated gas 28.0 TWh against 14.2, nuclear 39.7 against 44.4, biomass with capture 5.4 against 7.6, backup 23.5 against 20.5; no trade in the file"]
fn ccc_2035_supply_matches_the_committee() {
    assert_supply_reconciles(&CCC_2035);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Backup 68.9 TWh against 47.6, biomass with capture 4.4 against 9.9, other generation 17.5 against 22.6"]
fn ccc_2050_supply_matches_the_committee() {
    assert_supply_reconciles(&CCC_2050);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Backup 94.5 TWh against 47.6 (the file has none of the 82 TWh of imports), biomass with capture 5.0 against 9.9, other generation 20.1 against 22.6"]
fn ccc_2050_heated_supply_matches_the_committee() {
    assert_supply_reconciles(&CCC_2050_HEATED);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Unabated gas 24.7 TWh against 14.6, biomass with capture 15.2 against 26.8, gas with capture 18.5 against 23.6, biomass 4.9 against 1.6, hydro 1.4 against 3.9; no trade in the file"]
fn fes_2035_supply_matches_neso() {
    assert_supply_reconciles(&FES_2035);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Gas with capture 72.5 TWh against 49.7, hydrogen 20.2 against 11.7, unabated gas 9.6 against 0.2, biomass with capture 17.0 against 32.6, biomass 4.5 against 0.4, hydro 1.9 against 4.6; no trade in the file"]
fn fes_2050_supply_matches_neso() {
    assert_supply_reconciles(&FES_2050);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026, re-run the same day on NESO's 50.65 GW offshore fleet. Nuclear 22.4 TWh against 25.3. Unabated gas is now inside its mark (28.5 against 26.8; 35.7 on the 46.5 GW file)"]
fn cp2030_supply_matches_neso() {
    assert_supply_reconciles(&CP2030);
}

// --- Publication gate, check 4: the rows added on 20 December 2026 ---

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Curtailment 92.9 TWh against 27.4, storage output 2.0 against 51.5; no trade in the file (NESO: imports 41.3, exports 89.1)"]
fn fes_2035_curtailment_storage_and_trade_match_neso() {
    assert_surplus_storage_and_trade_reconcile(&FES_2035);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Curtailment 112.4 TWh against 55.9, storage output 2.5 against 55.8; no trade in the file (NESO: imports 63.8, exports 69.5)"]
fn fes_2050_curtailment_storage_and_trade_match_neso() {
    assert_surplus_storage_and_trade_reconcile(&FES_2050);
}

#[test]
#[ignore = "CHECK 4 MISS since 20 Dec 2026, when the file took NESO's 50.65 GW offshore fleet (Richard's ruling). Curtailment 36.7 TWh against NESO's 28.2 under the file's store rule, where the stores stand idle; 30.6 under cycling (a pinned diagnostic). The row passed, 28.6, on the 46.5 GW file"]
fn cp2030_curtailment_matches_neso() {
    assert_surplus_storage_and_trade_reconcile(&CP2030);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. No trade in the file (the Committee: imports 61.0 TWh, exports 45.7)"]
fn ccc_2035_trade_matches_the_committee() {
    assert_surplus_storage_and_trade_reconcile(&CCC_2035);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. No trade in the file (the Committee: imports 82.4 TWh, exports 84.1)"]
fn ccc_2050_trade_matches_the_committee() {
    assert_surplus_storage_and_trade_reconcile(&CCC_2050);
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. No trade in the file (the Committee: imports 82.4 TWh, exports 84.1)"]
fn ccc_2050_heated_trade_matches_the_committee() {
    assert_surplus_storage_and_trade_reconcile(&CCC_2050_HEATED);
}

/// Passed until the wind fix of 20 December 2026 (second hostile review,
/// F-12): with wind lifted by speed and not by output, the fleet gives
/// more in a lull and tops out at the turbine curve's 85.5%, so both the
/// energy short and the energy spare fall below the Committee's. It still
/// passes with the Committee's own trade in the file
/// (`central_case.rs`). The marks are unmoved.
#[test]
#[ignore = "CHECK 4 MISS since the wind fix, 20 Dec 2026. Energy short 113.9 TWh against the Committee's 130.1; energy spare 148.5 against 173.1 (marks 10%)"]
fn ccc_2050_heated_energy_short_and_spare_match_the_committee() {
    assert_energy_short_and_spare_reconcile(&CCC_2050_HEATED);
}

// --- Diagnostics: reported beside the results; they cannot rescue a miss ---

/// Clean Power 2030 curtailment at NESO's own offshore output. Until
/// 20 December 2026 the committed file had 46.5 GW offshore (the middle of
/// the government's range), 16 TWh a year short of NESO's table, and this
/// was the what-if. The file now has NESO's 50.65 GW, so this scales the
/// fleet by almost exactly one and guards that the file stays on NESO's
/// output.
#[test]
fn diagnostic_cp2030_curtailment_at_nesos_offshore_output() {
    let mut scenario = Scenario::load(&root().join(CP2030.scenario)).unwrap();
    // The idle-store figure: the file names `cycling` (R3-C2), which the
    // `cycling` pins beside it measure under their own name.
    scenario.dispatch.policy = DispatchPolicyKind::RuleBased;
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let offshore_twh = |result: &RunResult| {
        let series = result
            .renewables
            .iter()
            .find(|s| s.tech.as_str() == "offshore_wind")
            .unwrap();
        annual_twh(result, RunResult::total_energy(&series.power))
    };
    let committed = run(&scenario, &inputs).unwrap();
    let nesos = 186.665 + 10.80;
    let entry = scenario.zones[0]
        .fleet
        .iter_mut()
        .find(|e| e.technology.as_str() == "offshore_wind")
        .unwrap();
    entry.capacity_gw =
        Power::gigawatts(entry.capacity_gw.as_gigawatts() * nesos / offshore_twh(&committed));
    let result = run(&scenario, &inputs).unwrap();
    let curtailment = annual_twh(&result, result.total_curtailment());
    println!(
        "{} with offshore wind at {:.1} TWh (NESO's): curtailment {curtailment:.1} TWh, \
         NESO 28.2; unabated gas {:.1} TWh, NESO 26.8",
        CP2030.scenario,
        offshore_twh(&result),
        annual_twh(&result, result.thermal_energy("ccgt").unwrap())
    );
    pins::num(
        "check4.cp2030.curtailment_at_nesos_offshore_output_twh",
        curtailment,
        1e-6,
    );
}

/// `storage-cycling`: the same two cases with the stores run under
/// `cycling`. Reported beside the row; the row itself (committed file,
/// present store rule, mark 10%) is not re-judged.
#[test]
fn diagnostic_cp2030_curtailment_under_cycling() {
    let mut scenario = Scenario::load(&root().join(CP2030.scenario)).unwrap();
    scenario.dispatch.policy = grid_core::scenario::DispatchPolicyKind::Cycling;
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let offshore_twh = |result: &RunResult| {
        let series = result
            .renewables
            .iter()
            .find(|s| s.tech.as_str() == "offshore_wind")
            .unwrap();
        annual_twh(result, RunResult::total_energy(&series.power))
    };
    let committed = run(&scenario, &inputs).unwrap();
    let report = |label: &str, key: &str, result: &RunResult| {
        let curtailment = annual_twh(result, result.total_curtailment());
        let gas = annual_twh(result, result.thermal_energy("ccgt").unwrap());
        println!(
            "{} under cycling, {label}: curtailment {curtailment:.1} TWh, NESO 28.2; \
             unabated gas {gas:.1} TWh, NESO 26.8",
            CP2030.scenario
        );
        pins::num(
            &format!("check4.cp2030.cycling.{key}curtailment_twh"),
            curtailment,
            1e-6,
        );
        pins::num(&format!("check4.cp2030.cycling.{key}gas_twh"), gas, 1e-6);
    };
    report("committed fleet", "", &committed);
    let nesos = 186.665 + 10.80;
    let entry = scenario.zones[0]
        .fleet
        .iter_mut()
        .find(|e| e.technology.as_str() == "offshore_wind")
        .unwrap();
    entry.capacity_gw =
        Power::gigawatts(entry.capacity_gw.as_gigawatts() * nesos / offshore_twh(&committed));
    let result = run(&scenario, &inputs).unwrap();
    report(
        "NESO's offshore output",
        "at_nesos_offshore_output.",
        &result,
    );
}

/// `storage-cycling`: NESO's 2035 and 2050 files with the stores run under
/// `cycling`, beside NESO's own curtailment and storage output. Under the
/// present rule the stores deliver 2.0 TWh in 2035 against NESO's 51.5.
/// A diagnostic: the rows above (present rule, fixed marks) are not
/// re-judged, and these files still carry no trade.
#[test]
fn diagnostic_neso_storage_and_curtailment_under_cycling() {
    for (published, tag) in [(&FES_2035, "fes2035"), (&FES_2050, "fes2050")] {
        let mut scenario = Scenario::load(&root().join(published.scenario)).unwrap();
        scenario.dispatch.policy = grid_core::scenario::DispatchPolicyKind::Cycling;
        let inputs = load_run_inputs(&scenario, &root()).unwrap();
        let result = run(&scenario, &inputs).unwrap();
        let curtailment = annual_twh(&result, result.total_curtailment());
        let storage = annual_twh(
            &result,
            RunResult::total_energy(&result.storage_discharge()),
        );
        println!(
            "{} under cycling: curtailment {curtailment:.1} TWh, NESO {:.1}; \
             output from storage {storage:.1} TWh, NESO {:.1}",
            published.scenario,
            published.extras.curtailment_twh.unwrap(),
            published.extras.storage_output_twh.unwrap()
        );
        pins::num(
            &format!("check4.{tag}.cycling.curtailment_twh"),
            curtailment,
            1e-6,
        );
        pins::num(
            &format!("check4.{tag}.cycling.storage_output_twh"),
            storage,
            1e-6,
        );
    }
}

/// The highest demand of each year in the Committee's forty-year file:
/// lowest, middle and highest of the forty. Reported beside NESO's
/// highest 2050 peak (143.6 GW), which is for a different system.
#[test]
fn diagnostic_ccc_2050_heated_yearly_peaks() {
    let result = run_scenario(CCC_2050_HEATED.scenario);
    let mut peaks = std::collections::BTreeMap::new();
    for (index, demand) in result.demand.iter().enumerate() {
        let (year, _, _) = result.timestamp_at(index).civil_date();
        let peak = peaks.entry(year).or_insert(0.0_f64);
        *peak = peak.max(demand.as_gigawatts());
    }
    let mut sorted: Vec<f64> = peaks.values().copied().collect();
    sorted.sort_by(f64::total_cmp);
    let middle = 0.5 * (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]);
    println!(
        "{} yearly peak demand over {} years: lowest {:.1}, middle {middle:.1}, highest {:.1} GW",
        CCC_2050_HEATED.scenario,
        sorted.len(),
        sorted[0],
        sorted[sorted.len() - 1]
    );
    pins::num(
        "check4.ccc2050_heated.yearly_peak_lowest_gw",
        sorted[0],
        1e-6,
    );
    pins::num("check4.ccc2050_heated.yearly_peak_middle_gw", middle, 1e-6);
    pins::num(
        "check4.ccc2050_heated.yearly_peak_highest_gw",
        sorted[sorted.len() - 1],
        1e-6,
    );
}

// --- Round two: the same comparisons with the publishers' trade ---
//
// Section 8, E of docs/notes/independent-check.md, fixed before the first
// run of this round. The committed files are not changed: the trade series
// is made here and added in memory. Imports, exports and net imports are
// fitted in this round and are not counted. Every other row keeps the
// publisher figure and the mark it had in round one.

/// Net imports each half-hour, GW, by the rule the Clean Power 2030 file
/// uses (`scripts/pathway-supply/build.py`): `a x (residual - r0)`, held
/// within the cables' rating, with `a` and `r0` solved so that imports and
/// exports over the run are the publisher's.
fn publishers_trade(residual: &[f64], rating: f64, imports_gwh: f64, exports_gwh: f64) -> Vec<f64> {
    let net_at = |a: f64, r0: f64| {
        residual
            .iter()
            .map(move |r| (a * (r - r0)).clamp(-rating, rating))
    };
    let lowest = residual.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = residual.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let solve_r0 = |a: f64| {
        let (mut lo, mut hi) = (lowest - 50.0, highest + 50.0);
        for _ in 0..70 {
            let r0 = 0.5 * (lo + hi);
            if net_at(a, r0).sum::<f64>() * 0.5 > imports_gwh - exports_gwh {
                lo = r0;
            } else {
                hi = r0;
            }
        }
        0.5 * (lo + hi)
    };
    let (mut lo, mut hi) = (1e-3, 50.0);
    for _ in 0..50 {
        let a = 0.5 * (lo + hi);
        let imports = net_at(a, solve_r0(a)).map(|n| n.max(0.0)).sum::<f64>() * 0.5;
        if imports < imports_gwh {
            lo = a;
        } else {
            hi = a;
        }
    }
    let a = 0.5 * (lo + hi);
    net_at(a, solve_r0(a)).collect()
}

/// The committed file, run with the publisher's yearly imports and
/// exports through cables of the publisher's rating.
fn run_with_publishers_trade(published: &Published) -> RunResult {
    let scenario = Scenario::load(&root().join(published.scenario)).unwrap();
    let mut inputs = load_run_inputs(&scenario, &root()).unwrap();
    assert!(inputs.exogenous.is_empty(), "the file has trade already");
    let committed = run(&scenario, &inputs).unwrap();
    // Demand less wind and solar. Nuclear is flat in these files, so it
    // moves r0 and nothing else.
    let mut residual: Vec<f64> = committed.demand.iter().map(|p| p.as_gigawatts()).collect();
    for series in &committed.renewables {
        for (r, p) in residual.iter_mut().zip(&series.power) {
            *r -= p.as_gigawatts();
        }
    }
    let years = residual.len() as f64 / (365.25 * 48.0);
    let net = publishers_trade(
        &residual,
        scenario.links[0].capacity_gw.as_gigawatts(),
        published.extras.imports_twh.unwrap() * 1000.0 * years,
        published.extras.exports_twh.unwrap() * 1000.0 * years,
    );
    inputs.exogenous.push(ExogenousSupply {
        label: "net_imports".to_owned(),
        imports: true,
        reliability: ExogenousReliability::Variable,
        trace: Trace::from_parts(
            inputs.demand.start(),
            net.into_iter().map(Power::gigawatts).collect(),
        )
        .unwrap(),
    });
    run(&scenario, &inputs).unwrap()
}

/// Round two for one file: every free row against its round-one mark,
/// each measured value pinned.
fn second_round(published: &Published) -> Comparison {
    let result = run_with_publishers_trade(published);
    let stem = Path::new(published.scenario)
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let allowed = |twh: f64| (TECH_TOLERANCE * twh.abs()).max(TECH_FLOOR_TWH);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    let row = |compare: &mut Comparison, key: &str, model: f64, publisher: f64, allowed: f64| {
        pins::num(&format!("check4.trade.{stem}.{key}"), model, 1e-6);
        compare.check(
            &format!("with trade, {key}"),
            model,
            publisher,
            allowed,
            "TWh",
        );
    };

    // Fitted: must come out as given.
    let (imports, exports) = (traded_twh(&result, 1.0), traded_twh(&result, -1.0));
    let (given_in, given_out) = (
        published.extras.imports_twh.unwrap(),
        published.extras.exports_twh.unwrap(),
    );
    println!(
        "{} fitted: imports {imports:.2} ({given_in:.2}), exports {exports:.2} ({given_out:.2}) TWh",
        published.scenario
    );
    assert!((imports - given_in).abs() < 0.01 && (exports - given_out).abs() < 0.01);

    for (techs, twh) in published.generation {
        // Wind and solar are fitted in both rounds.
        if techs.iter().any(|t| t.contains("wind") || *t == "solar") {
            continue;
        }
        let energy = result
            .thermal
            .iter()
            .filter(|s| techs.contains(&s.tech.as_str()))
            .map(|s| RunResult::total_energy(&s.power))
            .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e);
        row(
            &mut compare,
            &techs.join("+"),
            annual_twh(&result, energy),
            *twh,
            allowed(*twh),
        );
    }
    if let Some(twh) = published.extras.curtailment_twh {
        let model = annual_twh(&result, result.total_curtailment());
        row(&mut compare, "curtailment", model, twh, allowed(twh));
    }
    if let Some(twh) = published.extras.storage_output_twh {
        let model = annual_twh(
            &result,
            RunResult::total_energy(&result.storage_discharge()),
        );
        row(
            &mut compare,
            "output_from_storage",
            model,
            twh,
            allowed(twh),
        );
    }
    let unserved = annual_twh(&result, result.total_unserved());
    pins::num(&format!("check4.trade.{stem}.unserved"), unserved, 1e-6);
    println!(
        "{} with trade, unserved {unserved:.2} TWh a year",
        published.scenario
    );

    if published.scenario == CCC_2050_HEATED.scenario {
        let backup = annual_twh(
            &result,
            result
                .thermal_energy("low_carbon_dispatchable")
                .unwrap_or(Energy::gigawatt_hours(0.0)),
        );
        let short = CCC_2050_BACKUP_TWH + given_in;
        row(
            &mut compare,
            "energy_short",
            backup + imports + unserved,
            short,
            BALANCE_TOLERANCE * short,
        );
        let spare = CCC_2050_SURPLUS_ELECTROLYSIS_TWH + given_out;
        row(
            &mut compare,
            "energy_spare",
            annual_twh(&result, result.total_curtailment()) + exports,
            spare,
            BALANCE_TOLERANCE * spare,
        );
    }
    compare
}

/// Always runs: the round-two values are pinned whether or not they are
/// inside their marks.
#[test]
fn second_round_values_are_pinned() {
    for published in [&CCC_2035, &CCC_2050, &CCC_2050_HEATED, &FES_2035, &FES_2050] {
        let _ = second_round(published);
    }
}

#[test]
#[ignore = "CHECK 4 MISS, round two, first run 20 Dec 2026. Imports now do the plant's work: backup 4.8 TWh against 20.5, unabated gas 3.1 against 14.2, other generation 13.0 against 29.1; nuclear 39.6 against 44.4, biomass with capture 4.5 against 7.6"]
fn ccc_2035_with_trade_matches_the_committee() {
    second_round(&CCC_2035).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, round two, first run 20 Dec 2026. Backup 17.6 TWh against 47.6, other generation 6.7 against 22.6, biomass with capture 2.2 against 9.9, nuclear 70.6 against 78.8"]
fn ccc_2050_with_trade_matches_the_committee() {
    second_round(&CCC_2050).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, round two, first run 20 Dec 2026. Backup now matches (47.3 TWh against 47.6) and both balances pass; biomass with capture 4.7 against 9.9 and other generation 17.0 against 22.6 still miss"]
fn ccc_2050_heated_with_trade_matches_the_committee() {
    second_round(&CCC_2050_HEATED).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, round two, first run 20 Dec 2026. Curtailment 31.6 TWh against 27.4 (was 92.9); storage output 0.1 against 51.5; gas with capture 9.2 against 23.6, unabated gas 3.5 against 14.6, waste 19.4 against 13.1, biomass 7.3 against 1.6, biomass with capture 23.8 against 26.8"]
fn fes_2035_with_trade_matches_neso() {
    second_round(&FES_2035).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, round two, first run 20 Dec 2026. Curtailment 48.3 TWh against 55.9 (was 112.4); storage output 0.2 against 55.8; gas with capture 36.1 against 49.7, hydrogen 4.4 against 11.7, biomass with capture 18.3 against 32.6, biomass 5.1 against 0.4, hydro 1.8 against 4.6, unabated gas 2.6 against 0.2"]
fn fes_2050_with_trade_matches_neso() {
    second_round(&FES_2050).assert_none_missed();
}

// ---------------------------------------------------------------------
// ROUND THREE: THE CENTRAL CASE (`pathway-imports-and-flexibility`,
// approved 20 December 2026; marks fixed the same day before any run, in
// docs/notes/publication-gate-results.md). Each publisher's file with its
// cables delivering in a shortage at the government's weighted de-rating
// factor, its electrolysers on surplus only, and its flexible demand
// moved within 48 hours. Every free row keeps the publisher figure and
// the mark it had in round one. One row is new, at the same mark:
// electricity taken by electrolysers.
//
// The central case does not export and does not import outside a
// shortage, so the trade rows are expected to miss.
// ---------------------------------------------------------------------

/// The publisher's flexible demand at peak, GW. The Committee: sheet
/// 7.5.3 row 23. NESO: FLX1 v006, combined flexibility less
/// vehicle-to-grid (2050: 67.00746 - 24.32746; 2035: 24.50166 - 6.32915).
fn flexible_demand_gw(published: &Published) -> f64 {
    match published.scenario {
        "scenarios/ccc-cb7-bp-2035.toml" => 22.0,
        "scenarios/ccc-cb7-bp-2050.toml" | "scenarios/ccc-cb7-bp-2050-40y-heated.toml" => 32.55,
        "scenarios/fes2025-ee-2035.toml" => 24.50166 - 6.32915,
        "scenarios/fes2025-ee-2050.toml" => 67.00746 - 24.32746,
        other => panic!("no flexible demand held for {other}"),
    }
}

/// Half-hours the flexible demand may move within: 48 hours.
const FLEX_WINDOW: usize = 96;

/// The central file of a publisher's pathway, run with the publisher's
/// flexible demand. Returns the run and the electrolysers' yearly
/// ceiling, TWh, which is the publisher's figure on the file's basis.
fn run_central(published: &Published) -> (RunResult, f64) {
    run_central_under(published, None)
}

/// As [`run_central`], under another store rule where one is given.
fn run_central_under(
    published: &Published,
    policy: Option<DispatchPolicyKind>,
) -> (RunResult, f64) {
    let rel = published.scenario.replace(".toml", "-central.toml");
    let mut scenario = Scenario::load(&root().join(rel)).unwrap();
    if let Some(policy) = policy {
        scenario.dispatch.policy = policy;
    }
    let mut inputs = load_run_inputs(&scenario, &root()).unwrap();
    inputs.demand = shift_load(
        &inputs.demand,
        FLEX_WINDOW,
        Power::gigawatts(flexible_demand_gw(published)),
    )
    .unwrap();
    let ceiling = scenario.zones[0]
        .demand
        .electrolysis
        .as_ref()
        .unwrap()
        .annual_energy_twh
        .unwrap()
        .as_gigawatt_hours()
        / 1000.0;
    (run(&scenario, &inputs).unwrap(), ceiling)
}

/// Yearly mean of a labelled series, TWh, as a positive number.
fn labelled_twh(result: &RunResult, label: &str) -> f64 {
    let gwh: f64 = result
        .exogenous
        .iter()
        .filter(|series| series.label == label)
        .flat_map(|series| &series.power)
        .map(|p| p.as_gigawatts().abs() * 0.5)
        .sum();
    annual_twh(result, Energy::gigawatt_hours(gwh))
}

/// Round three for one file: every free row against its round-one mark,
/// each measured value pinned.
fn third_round(published: &Published) -> Comparison {
    let (result, electrolysis_ceiling) = run_central(published);
    let stem = Path::new(published.scenario)
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let allowed = |twh: f64| (TECH_TOLERANCE * twh.abs()).max(TECH_FLOOR_TWH);
    let mut compare = Comparison {
        scenario: published.scenario,
        misses: Vec::new(),
    };
    let row = |compare: &mut Comparison, key: &str, model: f64, publisher: f64, allowed: f64| {
        pins::num(&format!("check4.central.{stem}.{key}"), model, 1e-6);
        compare.check(
            &format!("central case, {key}"),
            model,
            publisher,
            allowed,
            "TWh",
        );
    };

    for (techs, twh) in published.generation {
        // Wind and solar are fitted in every round.
        if techs.iter().any(|t| t.contains("wind") || *t == "solar") {
            continue;
        }
        let energy = result
            .thermal
            .iter()
            .filter(|s| techs.contains(&s.tech.as_str()))
            .map(|s| RunResult::total_energy(&s.power))
            .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e);
        row(
            &mut compare,
            &techs.join("+"),
            annual_twh(&result, energy),
            *twh,
            allowed(*twh),
        );
    }
    let curtailment = annual_twh(&result, result.total_curtailment());
    if let Some(twh) = published.extras.curtailment_twh {
        row(&mut compare, "curtailment", curtailment, twh, allowed(twh));
    } else {
        pins::num(
            &format!("check4.central.{stem}.curtailment"),
            curtailment,
            1e-6,
        );
    }
    if let Some(twh) = published.extras.storage_output_twh {
        let model = annual_twh(
            &result,
            RunResult::total_energy(&result.storage_discharge()),
        );
        row(
            &mut compare,
            "output_from_storage",
            model,
            twh,
            allowed(twh),
        );
    }
    let imports = labelled_twh(&result, STRESS_IMPORTS_LABEL);
    let given_in = published.extras.imports_twh.unwrap();
    let given_out = published.extras.exports_twh.unwrap();
    row(
        &mut compare,
        "imports",
        imports,
        given_in,
        allowed(given_in),
    );
    row(&mut compare, "exports", 0.0, given_out, allowed(given_out));
    let electrolysis = labelled_twh(&result, ELECTROLYSIS_LABEL);
    row(
        &mut compare,
        "electrolysis",
        electrolysis,
        electrolysis_ceiling,
        allowed(electrolysis_ceiling),
    );
    let unserved = annual_twh(&result, result.total_unserved());
    pins::num(&format!("check4.central.{stem}.unserved"), unserved, 1e-6);
    println!(
        "{} central case, unserved {unserved:.2} TWh a year",
        published.scenario
    );

    if published.scenario == CCC_2050_HEATED.scenario {
        let backup = annual_twh(
            &result,
            result
                .thermal_energy("low_carbon_dispatchable")
                .unwrap_or(Energy::gigawatt_hours(0.0)),
        );
        let short = CCC_2050_BACKUP_TWH + given_in;
        row(
            &mut compare,
            "energy_short",
            backup + imports + unserved,
            short,
            BALANCE_TOLERANCE * short,
        );
        // What the electrolysers took is spare energy, as the Committee
        // counts it.
        let spare = CCC_2050_SURPLUS_ELECTROLYSIS_TWH + given_out;
        row(
            &mut compare,
            "energy_spare",
            curtailment + electrolysis,
            spare,
            BALANCE_TOLERANCE * spare,
        );
    }
    compare
}

/// Always runs: the central-case values are pinned whether or not they
/// are inside their marks.
#[test]
fn third_round_values_are_pinned() {
    for published in [&CCC_2035, &CCC_2050, &CCC_2050_HEATED, &FES_2035, &FES_2050] {
        let _ = third_round(published);
    }
}

#[test]
#[ignore = "CHECK 4 MISS, central case, first run 20 Dec 2026. Nuclear 39.6 TWh against 44.4, biomass with capture 5.2 against 7.6, backup 24.1 against 20.5, unabated gas 31.0 against 14.2; imports 0.3 against 61.0 and no exports against 45.7 (the central case trades only in a shortage). Electrolysis passes (28.6 against 29.0)"]
fn ccc_2035_central_case_matches_the_committee() {
    third_round(&CCC_2035).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, central case, first run 20 Dec 2026. Backup 73.9 TWh against 47.6, biomass with capture 4.3 against 9.9, other generation 17.4 against 22.6; imports 9.5 against 82.4 and no exports against 84.1 (the central case trades only in a shortage). Electrolysis passes (83.5 against 89.0)"]
fn ccc_2050_central_case_matches_the_committee() {
    third_round(&CCC_2050).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, central case, first run 20 Dec 2026. Backup 96.8 TWh against 47.6, biomass with capture 5.0 against 9.9, electrolysis 70.9 against 98.7; imports 20.2 against 82.4 and no exports against 84.1 (the central case trades only in a shortage). Energy short (125.0 against 130.1) and energy spare (163.1 against 173.1) pass"]
fn ccc_2050_heated_central_case_matches_the_committee() {
    third_round(&CCC_2050_HEATED).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, central case, first run 20 Dec 2026. Biomass with capture 14.6 TWh against 26.8, biomass 4.7 against 1.6, hydro 1.4 against 3.9, gas with capture 18.5 against 23.6, unabated gas 26.6 against 14.6, curtailment 95.5 against 27.4, storage output 0.0 against 51.5; imports 2.3 against 41.3 and no exports against 89.1 (the central case trades only in a shortage). Electrolysis passes (6.6 against 8.0)"]
fn fes_2035_central_case_matches_neso() {
    third_round(&FES_2035).assert_none_missed();
}

#[test]
#[ignore = "CHECK 4 MISS, central case, first run 20 Dec 2026. Biomass with capture 13.7 TWh against 32.6, biomass 3.6 against 0.4, hydro 1.5 against 4.6, gas with capture 56.4 against 49.7, unabated gas 7.0 against 0.2, curtailment 101.6 against 55.9, storage output 0.0 against 55.8, electrolysis 62.0 against 88.3; imports 0.1 against 63.8 and no exports against 69.5 (the central case trades only in a shortage)"]
fn fes_2050_central_case_matches_neso() {
    third_round(&FES_2050).assert_none_missed();
}

/// Diagnostic, no mark. NESO's stores work every day; under the files'
/// own store rule they stand idle unless plant is short (finding F-04).
/// The central case with the stores cycling, beside NESO's own figures.
#[test]
fn diagnostic_neso_central_case_under_cycling() {
    for published in [&FES_2035, &FES_2050] {
        let (result, _) = run_central_under(published, Some(DispatchPolicyKind::Cycling));
        let stem = Path::new(published.scenario)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        let tech = |names: &[&str]| {
            let energy = result
                .thermal
                .iter()
                .filter(|s| names.contains(&s.tech.as_str()))
                .map(|s| RunResult::total_energy(&s.power))
                .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e);
            annual_twh(&result, energy)
        };
        let rows = [
            (
                "curtailment",
                annual_twh(&result, result.total_curtailment()),
                published.extras.curtailment_twh.unwrap(),
            ),
            (
                "output_from_storage",
                annual_twh(
                    &result,
                    RunResult::total_energy(&result.storage_discharge()),
                ),
                published.extras.storage_output_twh.unwrap(),
            ),
            (
                "electrolysis",
                labelled_twh(&result, ELECTROLYSIS_LABEL),
                f64::NAN,
            ),
            ("ccgt_ccs", tech(&["ccgt_ccs"]), f64::NAN),
            ("ccgt+ocgt", tech(&["ccgt", "ocgt"]), f64::NAN),
            ("hydrogen_turbine", tech(&["hydrogen_turbine"]), f64::NAN),
            (
                "unserved",
                annual_twh(&result, result.total_unserved()),
                f64::NAN,
            ),
        ];
        for (key, model, publisher) in rows {
            pins::num(&format!("check4.central_cycling.{stem}.{key}"), model, 1e-6);
            println!(
                "{stem} central case, stores cycling, {key}: {model:.2} (NESO {publisher:.2})"
            );
        }
    }
}
