//! THE OTHER FORK: what the deep backup means if it burns gas with
//! carbon capture rather than hydrogen.
//!
//! WHY BOTH FORKS HAVE TO BE COSTED. The Committee calls this plant
//! "low-carbon dispatchable" and publishes the fuel as unresolved: gas
//! with capture, or hydrogen, or a mixture. A study that answers only
//! the hydrogen case has answered half the question, and the half it
//! skipped is the one where the fuel is the thing Britain is supposed to
//! be getting off.
//!
//! WHAT CHANGES AND WHAT DOES NOT. The adequacy verdict is untouched:
//! the fleet is short of turbines, and a turbine's fuel does not change
//! how many of them there are. What changes is the supply chain behind
//! them. Hydrogen needs manufacture and a tank measured in hundreds of
//! TWh; gas needs a gas supply, in 2050, plus somewhere to put the
//! carbon dioxide.
//!
//! THE TWO ASSUMPTIONS, BOTH DECLARED AND BOTH OURS. The Committee
//! publishes neither for this plant.
//!
//! 1. [`EFFICIENCIES`] — thermal efficiency of gas-with-capture, gross
//!    (HHV) basis, carried as a RANGE rather than a point. Anchors: the
//!    GB CCGT fleet averaged 48.93% gross in 2024 (DUKES 2025 Table
//!    5.10.C, already in `data/reference/prices-2024.toml`); a new-build
//!    2050 unit is better than a 2024 fleet average; and post-combustion
//!    capture takes roughly a fifth of the output back to run itself.
//!    The band spans where those pull against each other.
//! 2. [`CAPTURE_RATES`] — the fraction of combustion CO2 actually
//!    captured. 90% is the standard systems-level assumption; 95% is a
//!    stretch case. Flexible operation with frequent starts and stops —
//!    exactly what this plant does — is documented to REDUCE realised
//!    capture below design rates, so both figures are generous.
//!
//! The emission factor is NOT ours and is not a range: 0.18253 tCO2 per
//! MWh of gas burnt, gross CV, from the UK Government's own GHG
//! Conversion Factors 2024 (OGL v3.0), already committed at
//! `data/reference/prices-2024.toml`.
//!
//! THE RESIDUAL IS THE POINT. Whatever is not captured is emitted, in a
//! system whose entire purpose is to have stopped emitting. That number
//! is reported on every row.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_gas_branch -- 38.28 160.8
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Power};

/// The technology carrying the pathway's deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

/// Thermal efficiency of gas-with-capture, gross (HHV) basis. OURS — see
/// the module docs. Low end first so the table reads worst-to-best.
const EFFICIENCIES: [f64; 3] = [0.45, 0.47, 0.50];

/// Fraction of combustion CO2 captured. OURS — see the module docs.
const CAPTURE_RATES: [f64; 2] = [0.90, 0.95];

/// Combustion CO2 per MWh of gas burnt, gross CV, tonnes. NOT ours: UK
/// Government GHG Conversion Factors 2024, condensed set v1.1, Fuels
/// sheet, natural gas per kWh (Gross CV), OGL v3.0. Committed at
/// `data/reference/prices-2024.toml`.
const CO2_T_PER_MWH_TH: f64 = 0.18253;

fn main() {
    let capacities: Vec<f64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("capacity is a number in GW"))
        .collect();
    let capacities = if capacities.is_empty() {
        vec![38.28, 160.8]
    } else {
        capacities
    };

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let base = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");

    println!(
        "fleet_gw,electricity_twh_yr,efficiency,gas_twh_yr,co2_produced_mt_yr,\
         capture_rate,co2_captured_mt_yr,co2_emitted_mt_yr"
    );
    for capacity_gw in capacities {
        let electricity = annual_electricity(&base, &root, capacity_gw);
        for efficiency in EFFICIENCIES {
            let gas = electricity / efficiency;
            // TWh -> MWh is 1e6; tonnes -> Mt is 1e6; they cancel.
            let co2 = gas * CO2_T_PER_MWH_TH;
            for rate in CAPTURE_RATES {
                println!(
                    "{capacity_gw:.2},{electricity:.1},{efficiency:.2},{gas:.1},{co2:.1},\
                     {rate:.2},{:.1},{:.1}",
                    co2 * rate,
                    co2 * (1.0 - rate)
                );
            }
        }
        eprintln!(
            "{capacity_gw:.2} GW: {electricity:.1} TWh/yr of electricity needs \
             {:.0}-{:.0} TWh/yr of gas, producing {:.0}-{:.0} Mt/yr of CO2, of which \
             {:.1}-{:.1} Mt/yr is still emitted at 90-95% capture",
            electricity / EFFICIENCIES[2],
            electricity / EFFICIENCIES[0],
            electricity / EFFICIENCIES[2] * CO2_T_PER_MWH_TH,
            electricity / EFFICIENCIES[0] * CO2_T_PER_MWH_TH,
            electricity / EFFICIENCIES[2] * CO2_T_PER_MWH_TH * 0.05,
            electricity / EFFICIENCIES[0] * CO2_T_PER_MWH_TH * 0.10,
        );
    }
}

/// The deep backup's mean annual electrical output at `capacity_gw`,
/// TWh, in the committed scenario.
fn annual_electricity(base: &Scenario, root: &Path, capacity_gw: f64) -> f64 {
    let mut scenario = base.clone();
    for zone in &mut scenario.zones {
        for unit in &mut zone.fleet {
            if unit.technology.as_str() == BACKUP {
                unit.capacity_gw = Power::gigawatts(capacity_gw);
            }
        }
    }
    let inputs = load_run_inputs(&scenario, root).expect("inputs load");
    let result = run(&scenario, &inputs).expect("run completes");
    let dt = Duration::half_hour();
    result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours())
        .sum::<f64>()
        / 1000.0
        / 40.0
}
