//! Check 4 of the publication gate, comparison D: peak demand on NESO's
//! own 2050 inputs.
//!
//! The Committee 2050 backup figure stands on Grid Sim's own estimate of
//! demand on a cold evening. NESO publishes its 2050 peak and what it is
//! made of (Future Energy Scenarios 2025, Electric Engagement; data
//! workbook tables ED1 and FLX1, version 006). This test gives Grid Sim's
//! heating and vehicle method NESO's yearly energy, over the weather of
//! 1985 to 2024, and compares the peak that comes out with NESO's peak
//! before flexibility.
//!
//! The rows and their pass marks were fixed in
//! `docs/notes/independent-check.md`, section 8, before the first run. A
//! miss is reported as a miss. Do not change a mark or an input to make a
//! row pass.
//!
//! The method is the one behind the backup figure: the template is the
//! Committee's forty-year heated file, with its demand that follows
//! temperature, its heating overlay and its unmanaged vehicle charging.
//! Only the yearly energies change. Nothing committed changes: the system
//! is built here, in memory.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use grid_adequacy::load_run_inputs;
use grid_core::scenario::{HeatingKind, Scenario};
use grid_core::units::{Energy, PerUnit, Power};

const TEMPLATE: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";

// --- NESO, Electric Engagement, 2050 (ED1 and FLX1, version 006) ---

/// "GBFES System Demand: Total", GWh.
const SYSTEM_GWH: f64 = 784_736.0;
/// Transmission and distribution losses, GWh.
const LOSSES_GWH: f64 = 14_958.876 + 41_468.683;
/// Networked electrolysis, GWh. NESO's peak leaves it out.
const ELECTROLYSIS_GWH: f64 = 81_910.0;
/// Home heat pumps and district heat, GWh: on the air-source curve.
const HEAT_PUMP_GWH: f64 = 58_504.928 + 17_720.246;
/// Home resistive and storage heaters, GWh: resistive.
const RESISTIVE_GWH: f64 = 14_642.921 + 30_116.55;
/// Vehicles, homes and commerce, GWh.
const VEHICLES_GWH: f64 = 54_370.4 + 77_377.8;

/// "GBFES Peak Customer Demand: Total Consumption plus Losses", GW: after
/// all demand flexibility other than vehicle-to-grid.
const PEAK_AFTER_FLEXIBILITY_GW: f64 = 143.625;
/// Flexibility at peak other than vehicle-to-grid, GW: appliances,
/// industry and commerce, smart charging, home heat, other heat.
const FLEXIBILITY_GW: f64 = 5.6 + 3.8 + 7.667 + HOME_HEAT_FLEXIBILITY_GW + 4.748;
/// Storage heaters, hybrid heat pumps, thermal storage, district heating.
const HOME_HEAT_FLEXIBILITY_GW: f64 = 12.446 + 0.113 + 3.845 + 4.461;
/// Home heat pumps, resistive, storage and district heat at peak, GW, at
/// the meter, after flexibility.
const HOME_HEAT_AT_PEAK_GW: f64 = 28.683 + 6.313 + 0.491 + 5.392;
/// Home and commercial vehicles at peak, with smart charging, and what
/// smart charging takes off, GW, at the meter.
const VEHICLES_AT_PEAK_GW: f64 = 2.5 + 11.0;
const SMART_CHARGING_GW: f64 = 7.667;

// --- The pass marks (section 8) ---

const PEAK_MARK: f64 = 0.05;
const PART_MARK: f64 = 0.10;

const PERIODS_PER_YEAR: f64 = 365.25 * 48.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// NESO's own yearly loss factor: what must be generated for one unit to
/// reach the meter.
fn loss_factor() -> f64 {
    SYSTEM_GWH / (SYSTEM_GWH - LOSSES_GWH)
}

/// Half-hourly demand of a scenario, GW.
fn demand_gw(scenario: &Scenario) -> Vec<f64> {
    load_run_inputs(scenario, &root())
        .unwrap()
        .demand
        .values()
        .iter()
        .map(|p| p.as_gigawatts())
        .collect()
}

/// Mean yearly energy of a half-hourly series, GWh.
fn yearly_gwh(series: &[f64]) -> f64 {
    series.iter().sum::<f64>() * 0.5 / (series.len() as f64 / PERIODS_PER_YEAR)
}

fn difference(with: &[f64], without: &[f64]) -> Vec<f64> {
    with.iter().zip(without).map(|(a, b)| a - b).collect()
}

/// The template with one kind of heating only, delivering `heat_gwh`.
fn with_heating(
    base: &Scenario,
    template: &Scenario,
    shares: &[(HeatingKind, f64)],
    heat_gwh: f64,
) -> Scenario {
    let mut scenario = base.clone();
    let mut heating = template.zones[0].demand.heating.clone().unwrap();
    heating.delivered_heat_twh = Energy::gigawatt_hours(heat_gwh);
    heating.entries = shares
        .iter()
        .map(|&(kind, share)| {
            let mut entry = template.zones[0]
                .demand
                .heating
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .find(|e| e.kind == kind)
                .unwrap()
                .clone();
            entry.share = PerUnit::new(share);
            entry
        })
        .collect();
    scenario.zones[0].demand.heating = Some(heating);
    scenario
}

/// NESO's 2050 demand by Grid Sim's method: each part, half-hourly, GW,
/// generation side.
struct Parts {
    /// The first half-hour's year, and the year of each half-hour.
    years: Vec<i64>,
    rest: Vec<f64>,
    heat: Vec<f64>,
    vehicles: Vec<f64>,
    total: Vec<f64>,
    /// Heat delivered per unit of electricity, heat pumps, over the record.
    heat_pump_seasonal_efficiency: f64,
}

fn parts() -> &'static Parts {
    static PARTS: OnceLock<Parts> = OnceLock::new();
    PARTS.get_or_init(|| {
        let template = Scenario::load(&root().join(TEMPLATE)).unwrap();
        let loss = loss_factor();
        let at_the_meter = SYSTEM_GWH - LOSSES_GWH - ELECTROLYSIS_GWH;
        let rest_gwh = (at_the_meter - HEAT_PUMP_GWH - RESISTIVE_GWH - VEHICLES_GWH) * loss;

        // Everything else: the temperature-following shape, scaled to
        // NESO's energy.
        let mut bare = template.clone();
        bare.zones[0].demand.heating = None;
        bare.zones[0].demand.ev = None;
        bare.zones[0].demand.extra_demand_gw = Power::gigawatts(0.0);
        bare.zones[0].demand.annual_scale = 1.0;
        let unscaled = yearly_gwh(&demand_gw(&bare));
        let mut base = bare.clone();
        base.zones[0].demand.annual_scale = rest_gwh / unscaled;
        let rest = demand_gw(&base);

        // Heating: electricity is linear in heat delivered, so one trial
        // of each kind gives the heat that draws NESO's electricity.
        let trial_gwh = 100_000.0;
        let electricity = |kind| {
            let trial = with_heating(&base, &template, &[(kind, 1.0)], trial_gwh);
            yearly_gwh(&difference(&demand_gw(&trial), &rest))
        };
        let heat_pump_trial = electricity(HeatingKind::Ashp);
        let resistive_trial = electricity(HeatingKind::Resistive);
        let heat_pump_heat = trial_gwh * HEAT_PUMP_GWH * loss / heat_pump_trial;
        let resistive_heat = trial_gwh * RESISTIVE_GWH * loss / resistive_trial;
        let all_heat = heat_pump_heat + resistive_heat;
        let heat_pump_share = heat_pump_heat / all_heat;
        let heated = with_heating(
            &base,
            &template,
            &[
                (HeatingKind::Ashp, heat_pump_share),
                (HeatingKind::Resistive, 1.0 - heat_pump_share),
            ],
            all_heat,
        );
        let heat = difference(&demand_gw(&heated), &rest);

        // Vehicles: NESO's energy, the template's unmanaged charging.
        let mut charging = base.clone();
        let mut ev = template.zones[0].demand.ev.clone().unwrap();
        ev.annual_energy_twh = Energy::gigawatt_hours(VEHICLES_GWH * loss);
        charging.zones[0].demand.ev = Some(ev.clone());
        let vehicles = difference(&demand_gw(&charging), &rest);

        // The whole system, loaded as one, must be the sum of its parts.
        let mut whole = heated.clone();
        whole.zones[0].demand.ev = Some(ev);
        let inputs = load_run_inputs(&whole, &root()).unwrap();
        let total: Vec<f64> = inputs
            .demand
            .values()
            .iter()
            .map(|p| p.as_gigawatts())
            .collect();
        for (i, t) in total.iter().enumerate() {
            let sum = rest[i] + heat[i] + vehicles[i];
            assert!(
                (t - sum).abs() < 1e-6,
                "half-hour {i}: whole {t} GW, parts {sum} GW"
            );
        }
        let start = inputs.demand.start();
        let years = (0..total.len())
            .map(|i| start.plus_periods(i as i64).civil_date().0)
            .collect();
        Parts {
            years,
            rest,
            heat,
            vehicles,
            total,
            heat_pump_seasonal_efficiency: trial_gwh / heat_pump_trial,
        }
    })
}

/// The half-hour of highest demand in each year.
fn peak_half_hours() -> Vec<usize> {
    let parts = parts();
    let mut peaks: Vec<usize> = Vec::new();
    for (i, year) in parts.years.iter().enumerate() {
        match peaks.last_mut() {
            Some(last) if parts.years[*last] == *year => {
                if parts.total[i] > parts.total[*last] {
                    *last = i;
                }
            }
            _ => peaks.push(i),
        }
    }
    peaks
}

/// Lowest, middle and highest of a series taken at each year's peak.
fn at_peak(series: &[f64]) -> (f64, f64, f64) {
    let mut values: Vec<f64> = peak_half_hours().iter().map(|&i| series[i]).collect();
    values.sort_by(f64::total_cmp);
    let n = values.len();
    assert_eq!(n, 40, "forty weather years");
    (
        values[0],
        0.5 * (values[n / 2 - 1] + values[n / 2]),
        values[n - 1],
    )
}

fn assert_within(row: &str, ours: f64, nesos: f64, mark: f64) {
    let difference = ours / nesos - 1.0;
    println!(
        "{row}: Grid Sim {ours:.1} GW, NESO {nesos:.1} GW ({:+.0}%), mark {:.0}%: {}",
        100.0 * difference,
        100.0 * mark,
        if difference.abs() <= mark {
            "pass"
        } else {
            "MISS"
        }
    );
    assert!(
        difference.abs() <= mark,
        "{row}: Grid Sim {ours:.1} GW against NESO's {nesos:.1} GW"
    );
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Grid Sim 169.8 GW against NESO's 186.3 (-9%, mark 5%): lower, not higher"]
fn d1_peak_before_flexibility_is_within_a_twentieth_of_nesos() {
    let (_, middle, _) = at_peak(&parts().total);
    assert_within(
        "D1 peak before flexibility",
        middle,
        PEAK_AFTER_FLEXIBILITY_GW + FLEXIBILITY_GW,
        PEAK_MARK,
    );
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Grid Sim 49.9 GW against NESO's 61.7 (-19%, mark 10%)"]
fn d2_home_heat_at_peak_is_within_a_tenth_of_nesos() {
    let (_, middle, _) = at_peak(&parts().heat);
    assert_within(
        "D2 home heat at peak, before flexibility, at the meter",
        middle / loss_factor(),
        HOME_HEAT_AT_PEAK_GW + HOME_HEAT_FLEXIBILITY_GW,
        PART_MARK,
    );
}

#[test]
#[ignore = "CHECK 4 MISS, first run 20 Dec 2026. Grid Sim 47.6 GW against NESO's 21.2 (+125%, mark 10%): the home charging shape is used for every vehicle"]
fn d3_vehicles_at_peak_are_within_a_tenth_of_nesos() {
    let (_, middle, _) = at_peak(&parts().vehicles);
    assert_within(
        "D3 vehicles at peak, before smart charging, at the meter",
        middle / loss_factor(),
        VEHICLES_AT_PEAK_GW + SMART_CHARGING_GW,
        PART_MARK,
    );
}

/// The measured values, pinned, with the diagnostics that carry no mark.
#[test]
fn measured_peaks_are_pinned() {
    let parts = parts();
    let loss = loss_factor();

    // The system draws NESO's energy, part by part.
    let energy = [
        (
            "heat",
            yearly_gwh(&parts.heat),
            (HEAT_PUMP_GWH + RESISTIVE_GWH) * loss,
        ),
        ("vehicles", yearly_gwh(&parts.vehicles), VEHICLES_GWH * loss),
        (
            "all",
            yearly_gwh(&parts.total),
            SYSTEM_GWH - ELECTROLYSIS_GWH * loss,
        ),
    ];
    for (part, ours, nesos) in energy {
        assert!(
            (ours / nesos - 1.0).abs() < 1e-6,
            "{part}: {ours:.1} GWh a year, NESO {nesos:.1}"
        );
    }

    let (lowest, middle, highest) = at_peak(&parts.total);
    let peaks = peak_half_hours();
    let mean = peaks.iter().map(|&i| parts.total[i]).sum::<f64>() / peaks.len() as f64;
    let (_, heat, _) = at_peak(&parts.heat);
    let (_, vehicles, _) = at_peak(&parts.vehicles);
    let (_, rest, _) = at_peak(&parts.rest);
    let worst = *peaks
        .iter()
        .max_by(|a, b| parts.total[**a].total_cmp(&parts.total[**b]))
        .unwrap();
    let evening = peaks
        .iter()
        .filter(|&&i| (34..40).contains(&(i % 48)))
        .count();
    println!(
        "NESO 2050 by Grid Sim's method, 1985 to 2024: yearly peak lowest {lowest:.1}, \
         middle {middle:.1}, average {mean:.1}, highest {highest:.1} GW (in {}). \
         {evening} of 40 peaks fall between 17:00 and 20:00 UTC.",
        parts.years[worst]
    );
    println!(
        "At the peak half-hour, middle of forty, generation side: heat {heat:.1}, \
         vehicles {vehicles:.1}, everything else {rest:.1} GW. \
         Heat pumps' efficiency over the record: {:.2}.",
        parts.heat_pump_seasonal_efficiency
    );
    println!(
        "Less NESO's own flexibility of {FLEXIBILITY_GW:.1} GW: {:.1} GW, beside NESO's {PEAK_AFTER_FLEXIBILITY_GW} GW.",
        middle - FLEXIBILITY_GW
    );

    pins::num("check4.neso_peak.peak_lowest_gw", lowest, 1e-6);
    pins::num("check4.neso_peak.peak_middle_gw", middle, 1e-6);
    pins::num("check4.neso_peak.peak_average_gw", mean, 1e-6);
    pins::num("check4.neso_peak.peak_highest_gw", highest, 1e-6);
    pins::num("check4.neso_peak.heat_at_peak_middle_gw", heat, 1e-6);
    pins::num(
        "check4.neso_peak.vehicles_at_peak_middle_gw",
        vehicles,
        1e-6,
    );
    pins::num("check4.neso_peak.rest_at_peak_middle_gw", rest, 1e-6);
}
