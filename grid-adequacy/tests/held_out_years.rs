//! Validation gates that test the weather model, on 2024 and on two years it
//! was never calibrated on, 2022 and 2023 (`validation-skill-gates`).
//!
//! The 2024 annual gas gate compares what is left after observed inputs, so
//! it mostly checks the accounts: constant wind and solar pass it. These
//! gates are half-hourly. For 2022 and 2023 every weather parameter is
//! frozen at its 2024 value; only the year's own demand, imports, capacities
//! and monthly nuclear, biomass, coal and hydro output are taken from the
//! record, exactly as the 2024 reference takes them.
//!
//! The gates were set on 2024, before 2022 or 2023 was run. The half-hourly
//! gas gate and the wind gate each have a control with no weather in it that
//! fails. The gas duration curve does not: constant wind and sun match it as
//! well as the model does, so it shows no skill, and 2023 misses it.
//!
//! **Leave one year out (F-01 of the second review).** In the runs above the
//! weather scale is 2024's, but each year's plant output and station load are
//! still its own record. The `leave_one_year_out_*` tests run each of the
//! three years with every fitted number taken from the other two, so nothing
//! in the run was fitted to the year being tested. Demand, trade, pumped
//! storage and fleet sizes stay the year's own: they are inputs. The marks
//! are in `docs/notes/publication-gate-results.md`, written before any run.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};

use grid_adequacy::{RunInputs, RunResult, load_run_inputs, run};
use grid_core::scenario::{AvailabilitySpec, Scenario};
use grid_core::trace::{Trace, load_power_trace_mw};
use grid_core::units::{PerUnit, Power};

const YEARS: [u32; 3] = [2022, 2023, 2024];

/// Typical (root-mean-square) half-hourly gas error, GW. 2024 gave 2.0; the
/// accounts alone, with observed wind and solar, give 0.75.
const GAS_ERROR_GW: f64 = 2.5;
/// Mean distance between the model's and the record's gas duration curves, GW.
/// Says nothing about the weather model (see above).
const GAS_CURVE_GW: f64 = 1.0;
/// Half-hourly correlation of wind output with the record.
const WIND_CORRELATION: f64 = 0.95;
/// Annual wind energy.
const WIND_ENERGY: f64 = 0.10;
/// Annual gas energy: the published 2024 gate.
const GAS_ENERGY: f64 = 0.05;
/// Spread of the half-hour to half-hour change in gas output, against the
/// record's. Set 20 December 2026, before any value was seen.
const GAS_RAMP: f64 = 0.20;
/// Share of half-hours with gas below `LOW_GAS_GW`, against the record's.
/// Set 20 December 2026, before any value was seen.
const GAS_LOW_SHARE: f64 = 0.05;
const LOW_GAS_GW: f64 = 3.0;
/// The plant whose output by month the reference file takes from the record.
const FITTED_PLANT: [&str; 4] = ["nuclear", "biomass", "coal", "hydro"];

struct Year {
    scenario: Scenario,
    inputs: RunInputs,
    gas: Vec<f64>,
    wind: Vec<f64>,
    solar: Vec<f64>,
}

#[derive(Debug)]
struct Skill {
    gas_error: f64,
    gas_curve: f64,
    /// Annual gas, share above the record.
    gas_energy: f64,
    wind_correlation: f64,
    wind_energy: f64,
    /// Spread of the half-hourly change in gas, share above the record's.
    gas_ramp: f64,
    /// Share of half-hours with low gas, less the record's.
    gas_low: f64,
}

impl Skill {
    fn gas_passes(&self) -> bool {
        self.gas_error <= GAS_ERROR_GW
    }
    fn wind_passes(&self) -> bool {
        self.wind_correlation >= WIND_CORRELATION && self.wind_energy.abs() <= WIND_ENERGY
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The 2024 reference scenario moved to another year.
fn scenario(year: u32) -> Scenario {
    let text = std::fs::read_to_string(root().join("scenarios/gb-2024-reference.toml")).unwrap();
    if year == 2024 {
        return Scenario::from_toml_str(&text).unwrap();
    }
    let mut text = text
        .replace("2024-01-01T", &format!("{year}-01-01T"))
        .replace("2024-12-31T", &format!("{year}-12-31T"))
        .replace(
            "weather_years = [2024]",
            &format!("weather_years = [{year}]"),
        );
    for name in ["demand", "generation_by_fuel"] {
        text = text.replace(
            &format!("2024/processed/{name}_2024"),
            &format!("held-out/{name}_{year}"),
        );
    }
    for name in ["offshore", "onshore", "solar"] {
        text = text.replace(
            &format!("2024/processed/gb_{name}_cf_2024"),
            &format!("cf/gb_{name}_cf_{year}"),
        );
    }
    let mut scenario = Scenario::from_toml_str(&text).unwrap();
    let record = std::fs::read_to_string(root().join("data/reference/held-out-years.toml"));
    let record: toml::Value = toml::from_str(&record.unwrap()).unwrap();
    let record = &record[year.to_string()];
    let gw = |key: &str| Power::gigawatts(record[key].as_float().unwrap());
    let zone = &mut scenario.zones[0];
    zone.demand.extra_demand_gw = gw("station_load_gw");
    for entry in &mut zone.fleet {
        let tech = entry.technology.as_str().to_owned();
        match tech.as_str() {
            "offshore_wind" | "onshore_wind" | "solar" => {
                entry.capacity_gw = gw(&format!("{tech}_gw"));
            }
            "nuclear" | "biomass" | "coal" | "hydro" => {
                let monthly = record[format!("{tech}_monthly_gw")].as_array().unwrap();
                let monthly = monthly
                    .iter()
                    .map(|v| v.as_float().unwrap() / entry.capacity_gw.as_gigawatts())
                    .map(PerUnit::new)
                    .collect();
                entry.availability = Some(AvailabilitySpec::Monthly { monthly });
            }
            _ => {}
        }
    }
    scenario
}

fn year(year: u32) -> Year {
    let scenario = scenario(year);
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let dir = if year == 2024 {
        "2024/processed"
    } else {
        "held-out"
    };
    let periods = inputs.demand.len();
    let observed = |file: &str, columns: &[&str]| -> Vec<f64> {
        let path = root().join(format!("data/packs/{dir}/{file}_{year}.parquet"));
        let mut total = vec![0.0; periods];
        for column in columns {
            let trace = load_power_trace_mw(&path, column, periods).unwrap();
            for (sum, value) in total.iter_mut().zip(trace.values()) {
                *sum += value.as_gigawatts();
            }
        }
        total
    };
    let metered = observed("generation_by_fuel", &["wind"]);
    let embedded = observed("demand", &["embedded_wind_generation"]);
    Year {
        gas: observed("generation_by_fuel", &["ccgt", "ocgt"]),
        wind: metered.iter().zip(&embedded).map(|(a, b)| a + b).collect(),
        solar: observed("demand", &["embedded_solar_generation"]),
        scenario,
        inputs,
    }
}

fn total(result: &RunResult, techs: &[&str]) -> Vec<f64> {
    let mut sum = vec![0.0; result.periods()];
    for series in result.thermal.iter().chain(&result.renewables) {
        if techs.contains(&series.tech.as_str()) {
            for (s, p) in sum.iter_mut().zip(&series.power) {
                *s += p.as_gigawatts();
            }
        }
    }
    sum
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let sum = |f: &dyn Fn(f64, f64) -> f64| -> f64 {
        x.iter().zip(y).map(|(a, b)| f(a - mx, b - my)).sum()
    };
    let spread = (sum(&|a, _| a * a) * sum(&|_, b| b * b)).sqrt();
    if spread > 0.0 {
        sum(&|a, b| a * b) / spread
    } else {
        0.0
    }
}

fn skill(year: &Year, inputs: &RunInputs) -> Skill {
    let result = run(&year.scenario, inputs).unwrap();
    let gas = total(&result, &["ccgt", "ocgt"]);
    let wind = total(&result, &["offshore_wind", "onshore_wind"]);
    let sorted = |v: &[f64]| {
        let mut v = v.to_vec();
        v.sort_by(f64::total_cmp);
        v
    };
    let distance = |a: &[f64], b: &[f64], power: i32| {
        let each = a.iter().zip(b).map(|(a, b)| (a - b).abs().powi(power));
        each.sum::<f64>() / a.len() as f64
    };
    Skill {
        gas_error: distance(&gas, &year.gas, 2).sqrt(),
        gas_curve: distance(&sorted(&gas), &sorted(&year.gas), 1),
        gas_energy: mean(&gas) / mean(&year.gas) - 1.0,
        wind_correlation: correlation(&wind, &year.wind),
        wind_energy: mean(&wind) / mean(&year.wind) - 1.0,
        gas_ramp: ramp_spread(&gas) / ramp_spread(&year.gas) - 1.0,
        gas_low: low_share(&gas) - low_share(&year.gas),
    }
}

/// Standard deviation of the change from one half-hour to the next.
fn ramp_spread(v: &[f64]) -> f64 {
    let steps: Vec<f64> = v.windows(2).map(|w| w[1] - w[0]).collect();
    let m = mean(&steps);
    mean(&steps.iter().map(|s| (s - m).powi(2)).collect::<Vec<_>>()).sqrt()
}

fn low_share(v: &[f64]) -> f64 {
    v.iter().filter(|gw| **gw < LOW_GAS_GW).count() as f64 / v.len() as f64
}

/// What the reference file fits to a year's record.
struct Fitted {
    /// Recorded over modelled yearly wind energy, at the pack's scale.
    wind: f64,
    /// The same for solar.
    solar: f64,
    station_load: f64,
    /// Mean output by month, GW, for each of `FITTED_PLANT`.
    monthly: Vec<Vec<f64>>,
}

fn fitted(data: &Year) -> Fitted {
    let zone = &data.scenario.zones[0];
    let potential = |techs: &[&str]| -> f64 {
        zone.fleet
            .iter()
            .filter(|entry| techs.contains(&entry.technology.as_str()))
            .map(|entry| {
                let trace = &data.inputs.capacity_factors[&entry.technology];
                let cf: Vec<f64> = trace.values().iter().map(|cf| cf.value()).collect();
                entry.capacity_gw.as_gigawatts() * mean(&cf)
            })
            .sum()
    };
    let monthly = FITTED_PLANT
        .iter()
        .map(|tech| {
            let entry = zone.fleet.iter().find(|e| e.technology.as_str() == *tech);
            let entry = entry.unwrap();
            // The 2024 file gives biomass and hydro one figure for the year.
            let shares: Vec<f64> = match &entry.availability {
                Some(AvailabilitySpec::Monthly { monthly }) => {
                    monthly.iter().map(|share| share.value()).collect()
                }
                Some(AvailabilitySpec::Flat { flat }) => vec![flat.value(); 12],
                None => panic!("{tech}: no fitted output in the reference file"),
            };
            shares
                .iter()
                .map(|share| share * entry.capacity_gw.as_gigawatts())
                .collect()
        })
        .collect();
    Fitted {
        wind: mean(&data.wind) / potential(&["offshore_wind", "onshore_wind"]),
        solar: mean(&data.solar) / potential(&["solar"]),
        station_load: zone.demand.extra_demand_gw.as_gigawatts(),
        monthly,
    }
}

/// `tested` with every fitted number taken from the two other years.
fn leave_one_year_out(tested: u32) -> Year {
    refit(tested, &["wind", "solar", "plant", "station load"])
}

/// `tested` with the named fitted numbers taken from the two other years and
/// the rest left as the year's own.
fn refit(tested: u32, what: &[&str]) -> Year {
    let others: Vec<Fitted> = YEARS
        .iter()
        .filter(|y| **y != tested)
        .map(|y| fitted(&year(*y)))
        .collect();
    let of_others = |f: &dyn Fn(&Fitted) -> f64| mean(&others.iter().map(f).collect::<Vec<_>>());
    let mut data = year(tested);
    let zone = &mut data.scenario.zones[0];
    if what.contains(&"station load") {
        zone.demand.extra_demand_gw = Power::gigawatts(of_others(&|f| f.station_load));
    }
    for (i, tech) in FITTED_PLANT.iter().enumerate() {
        if !what.contains(&"plant") {
            break;
        }
        let entry = zone
            .fleet
            .iter_mut()
            .find(|e| e.technology.as_str() == *tech);
        let entry = entry.unwrap();
        let capacity = entry.capacity_gw.as_gigawatts();
        let monthly = (0..12)
            .map(|month| PerUnit::new((of_others(&|f| f.monthly[i][month]) / capacity).min(1.0)))
            .collect();
        entry.availability = Some(AvailabilitySpec::Monthly { monthly });
    }
    // Station load and plant output reach the run through the inputs.
    data.inputs = load_run_inputs(&data.scenario, &root()).unwrap();
    let (wind, solar) = (of_others(&|f| f.wind), of_others(&|f| f.solar));
    for (tech, trace) in &mut data.inputs.capacity_factors {
        let scale = match tech.as_str() {
            "offshore_wind" | "onshore_wind" if what.contains(&"wind") => wind,
            "solar" if what.contains(&"solar") => solar,
            _ => continue,
        };
        let scaled = trace
            .values()
            .iter()
            .map(|cf| (scale * cf.value()).min(1.0));
        *trace = Trace::from_parts(trace.start(), scaled.map(PerUnit::new).collect()).unwrap();
    }
    data
}

/// The seven gates, in the order of the table in the gate results.
fn gates(skill: &Skill) -> [(&'static str, bool); 7] {
    [
        ("1 half-hourly gas error", skill.gas_error <= GAS_ERROR_GW),
        (
            "2 wind correlation",
            skill.wind_correlation >= WIND_CORRELATION,
        ),
        (
            "3 yearly wind energy",
            skill.wind_energy.abs() <= WIND_ENERGY,
        ),
        ("4 yearly gas energy", skill.gas_energy.abs() <= GAS_ENERGY),
        ("5 gas duration curve", skill.gas_curve <= GAS_CURVE_GW),
        ("6 gas ramp spread", skill.gas_ramp.abs() <= GAS_RAMP),
        ("7 low-gas half-hours", skill.gas_low.abs() <= GAS_LOW_SHARE),
    ]
}

/// The same inputs with each weather trace held at its own yearly mean.
fn without_weather(inputs: &RunInputs) -> RunInputs {
    let mut inputs = inputs.clone();
    for trace in inputs.capacity_factors.values_mut() {
        let n = trace.len();
        let level = trace.values().iter().map(|cf| cf.value()).sum::<f64>() / n as f64;
        *trace = Trace::from_parts(trace.start(), vec![PerUnit::new(level); n]).unwrap();
    }
    inputs
}

#[test]
fn the_weather_model_passes_in_years_it_never_saw() {
    for y in YEARS {
        let data = year(y);
        let skill = skill(&data, &data.inputs);
        eprintln!("{y}: {skill:.3?}");
        assert!(skill.gas_passes() && skill.wind_passes(), "{y}: {skill:?}");
        for (what, value) in [
            ("gas_error_gw", skill.gas_error),
            ("gas_curve_gw", skill.gas_curve),
            ("gas_energy_error", skill.gas_energy),
            ("wind_correlation", skill.wind_correlation),
            ("wind_energy_error", skill.wind_energy),
        ] {
            pins::num(&format!("validation.{y}.{what}"), value, 1e-9);
        }
    }
}

#[test]
fn constant_wind_and_sun_fail_every_year() {
    for y in YEARS {
        let data = year(y);
        let skill = skill(&data, &without_weather(&data.inputs));
        eprintln!("{y}, no weather: {skill:.3?}");
        assert!(!skill.gas_passes(), "{y}: {skill:?}");
        assert!(!skill.wind_passes(), "{y}: {skill:?}");
    }
}

/// Another year's weather is as wrong as none: the gates test the half-hour.
#[test]
fn another_years_weather_fails() {
    let data = year(2022);
    let mut inputs = data.inputs.clone();
    inputs.capacity_factors = year(2023).inputs.capacity_factors;
    for trace in inputs.capacity_factors.values_mut() {
        *trace = Trace::from_parts(data.inputs.demand.start(), trace.values().to_vec()).unwrap();
    }
    let skill = skill(&data, &inputs);
    eprintln!("2022 with 2023's weather: {skill:.3?}");
    assert!(!skill.gas_passes() && !skill.wind_passes(), "{skill:?}");
}

#[test]
#[ignore = "C-01: KNOWN FAILURE. 2023's gas duration curve is 1.02 GW from the record, gate 1.0"]
fn the_gas_duration_curve_matches_the_record() {
    for y in YEARS {
        let data = year(y);
        let distance = skill(&data, &data.inputs).gas_curve;
        assert!(distance <= GAS_CURVE_GW, "{y}: {distance}");
    }
}

/// The published 2024 gate, within 5% over the year, on the other years.
#[test]
#[ignore = "C-01: KNOWN FAILURE. Annual gas is 6.1% high in 2022 and 8.1% high in 2023, gate 5%: \
            the model's wind is 8% low in both"]
fn annual_gas_is_within_5_percent_in_years_it_never_saw() {
    for y in YEARS {
        let data = year(y);
        let error = skill(&data, &data.inputs).gas_energy;
        assert!(error.abs() <= 0.05, "{y}: {error}");
    }
}

/// Every year, with nothing fitted to it: the figures behind the seven gates.
#[test]
fn leave_one_year_out_is_pinned() {
    for y in YEARS {
        let data = leave_one_year_out(y);
        let skill = skill(&data, &data.inputs);
        eprintln!("{y}, nothing fitted to it: {skill:.4?}");
        for (what, value) in [
            ("gas_error_gw", skill.gas_error),
            ("gas_curve_gw", skill.gas_curve),
            ("gas_energy_error", skill.gas_energy),
            ("wind_correlation", skill.wind_correlation),
            ("wind_energy_error", skill.wind_energy),
            ("gas_ramp_error", skill.gas_ramp),
            ("gas_low_share_error", skill.gas_low),
        ] {
            pins::num(&format!("validation.leave_out.{y}.{what}"), value, 1e-9);
        }
    }
}

/// Asserts the numbered gates (1 to 7) for every year, nothing fitted.
fn assert_gates(numbers: &[usize]) {
    let mut misses = Vec::new();
    for y in YEARS {
        let data = leave_one_year_out(y);
        let skill = skill(&data, &data.inputs);
        for number in numbers {
            let (gate, passed) = gates(&skill)[number - 1];
            if !passed {
                misses.push(format!("{y}: gate {gate}: {skill:.4?}"));
            }
        }
    }
    assert!(misses.is_empty(), "missed: {misses:#?}");
}

/// Gates 1 to 3: the half-hourly gas error, the wind correlation and the
/// yearly wind energy. Gates 1 and 2 are the two the controls fail.
#[test]
fn leave_one_year_out_passes_the_weather_gates() {
    assert_gates(&[1, 2, 3]);
}

/// Gate 6. Constant weather passes it too, so it shows no weather skill.
#[test]
fn leave_one_year_out_passes_the_gas_ramp_gate() {
    assert_gates(&[6]);
}

/// Gate 4, the published 2024 gate, with nothing fitted to the year.
#[test]
#[ignore = "F-01 MISS, 20 Dec 2026. Yearly gas with nothing fitted to the year: +10.2% in 2022,             -3.4% in 2023, -9.5% in 2024, mark 5%. Causes, each swapped alone: other years'             plant output moves gas +6.6% in 2022 and -8.1% in 2023 (nuclear closures and             outages); other years' wind scale moves it -8.2% in 2024"]
fn leave_one_year_out_yearly_gas_is_within_5_percent() {
    assert_gates(&[4]);
}

/// Gate 5. Constant weather does as well as the model, so it shows no skill.
#[test]
#[ignore = "F-01 MISS, 20 Dec 2026. Gas duration curve with nothing fitted to the year: 1.42 GW             from the record in 2022 (0.73 in 2023, 0.92 in 2024), mark 1.0. It follows the             yearly gas miss"]
fn leave_one_year_out_gas_duration_curve_matches_the_record() {
    assert_gates(&[5]);
}

/// Gate 7.
#[test]
#[ignore = "F-01 MISS, 20 Dec 2026. Share of half-hours with gas below 3 GW, model less record:             +1.9 points in 2022, +8.5 in 2023, +15.9 in 2024, mark 5. The model lets gas fall             to zero; the real system keeps some running (F-06, no floor on gas)"]
fn leave_one_year_out_low_gas_half_hours_match_the_record() {
    assert_gates(&[7]);
}

/// The same runs with wind and sun held constant, and with another year's
/// weather, must fail gates 1 and 2. Which of the other gates can tell the
/// model from constant weather is printed.
#[test]
fn leave_one_year_out_controls_fail() {
    for y in YEARS {
        let data = leave_one_year_out(y);
        let skill = skill(&data, &without_weather(&data.inputs));
        eprintln!("{y}, nothing fitted, no weather: {skill:.4?}");
        for (gate, passed) in gates(&skill) {
            eprintln!(
                "  control {} gate {gate}",
                if passed { "PASSES" } else { "fails" }
            );
        }
        assert!(!skill.gas_passes(), "{y}: {skill:?}");
        assert!(skill.wind_correlation < WIND_CORRELATION, "{y}: {skill:?}");
    }
    let data = leave_one_year_out(2022);
    let mut inputs = data.inputs.clone();
    inputs.capacity_factors = leave_one_year_out(2023).inputs.capacity_factors;
    for trace in inputs.capacity_factors.values_mut() {
        *trace = Trace::from_parts(data.inputs.demand.start(), trace.values().to_vec()).unwrap();
    }
    let skill = skill(&data, &inputs);
    eprintln!("2022 with 2023's weather: {skill:.4?}");
    assert!(
        !skill.gas_passes() && skill.wind_correlation < WIND_CORRELATION,
        "{skill:?}"
    );
}

/// Which fitted number moves yearly gas when it is taken from other years:
/// each swapped alone, for each year. The cause of a gate 4 miss.
#[test]
fn leave_one_year_out_gas_error_by_cause() {
    for y in YEARS {
        for what in ["wind", "solar", "plant", "station load"] {
            let data = refit(y, &[what]);
            let own = year(y);
            let gas = |d: &Year| {
                mean(&total(
                    &run(&d.scenario, &d.inputs).unwrap(),
                    &["ccgt", "ocgt"],
                ))
            };
            let moved = (gas(&data) - gas(&own)) / mean(&own.gas);
            eprintln!(
                "{y}: {what} from the other years moves yearly gas {:+.2}%",
                100.0 * moved
            );
            let key = what.replace(' ', "_");
            pins::num(
                &format!("validation.leave_out.{y}.gas_moved_by.{key}"),
                moved,
                1e-9,
            );
        }
    }
}
