//! `weather-responsive-demand`: demand in a multi-year run follows each
//! year's own temperature, and a scenario with its own heat overlay starts
//! from demand with 2024's heating taken out.

#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

use std::path::{Path, PathBuf};

use grid_adequacy::inputs::load_run_inputs;
use grid_core::scenario::Scenario;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed_scenarios() -> Vec<(String, Scenario)> {
    let mut found: Vec<(String, Scenario)> = std::fs::read_dir(root().join("scenarios"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, Scenario::load(&p).unwrap())
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

#[test]
fn no_committed_scenario_copies_2024_demand_into_other_years() {
    let offenders: Vec<String> = committed_scenarios()
        .into_iter()
        .filter(|(_, s)| {
            s.zones.iter().any(|z| {
                let paths = z.demand.base_profile.paths();
                paths.iter().any(|p| p.contains("demand-tiled"))
            })
        })
        .map(|(name, _)| name)
        .collect();
    assert!(
        offenders.is_empty(),
        "still on copied demand: {offenders:?}"
    );
}

#[test]
fn a_heat_overlay_starts_from_demand_without_2024_heating() {
    let mut seen = 0;
    for (name, scenario) in committed_scenarios() {
        for zone in &scenario.zones {
            let weather = zone.demand.base_profile.paths()[0].contains("demand-weather");
            if weather {
                seen += 1;
                let expected = if zone.demand.heating.is_some() {
                    "without_heating"
                } else {
                    "underlying_demand"
                };
                assert_eq!(zone.demand.column, expected, "{name}");
            }
        }
    }
    assert!(seen > 0, "no scenario uses the weather-responsive pack");
}

#[test]
fn the_coldest_day_on_record_has_high_demand() {
    let path = root().join("scenarios/royal-society-37y.toml");
    let scenario = Scenario::load(&path).unwrap();
    let demand = load_run_inputs(&scenario, &root()).unwrap().demand;
    let start = grid_core::time::UtcInstant::parse("1985-01-01T00:00:00Z").unwrap();
    let daily_mean = |date: &str| {
        let day = grid_core::time::UtcInstant::parse(&format!("{date}T00:00:00Z")).unwrap();
        let first = start.periods_until_inclusive(day).unwrap() - 1;
        (first..first + 48)
            .map(|i| demand.values()[i].as_gigawatts())
            .sum::<f64>()
            / 48.0
    };
    // The coldest day on record, a Monday, against a mild Monday in the
    // same week of another January.
    let cold = daily_mean("1987-01-12");
    let ordinary = daily_mean("2020-01-13");
    assert!(
        cold > 1.08 * ordinary,
        "12 January 1987 {cold:.1} GW against 13 January 2020 {ordinary:.1} GW"
    );
}

/// Each year keeps its own calendar (the second hostile review, F-11).
/// The pack used to lay 2024's days onto every year by date, so another
/// year's Saturday could carry a 2024 Wednesday. If a year's weekends are
/// its own, its January and February weekends sit clearly below its
/// weekdays, as they do in the demand record (about a tenth lower).
#[test]
fn every_year_has_its_weekends_on_its_own_saturdays_and_sundays() {
    let path = root().join("scenarios/royal-society-37y.toml");
    let scenario = Scenario::load(&path).unwrap();
    let demand = load_run_inputs(&scenario, &root()).unwrap().demand;
    let start = grid_core::time::UtcInstant::parse("1985-01-01T00:00:00Z").unwrap();
    let mut worst = (0.0_f64, 0);
    for year in 1985..=2021 {
        let new_year =
            grid_core::time::UtcInstant::parse(&format!("{year}-01-01T00:00:00Z")).unwrap();
        let first_day = (start.periods_until_inclusive(new_year).unwrap() - 1) / 48;
        // 3 January to 28 February: clear of the Christmas days.
        let (mut weekend, mut weekday) = ((0.0, 0usize), (0.0, 0usize));
        for day in first_day + 2..first_day + 59 {
            let mean = (day * 48..day * 48 + 48)
                .map(|i| demand.values()[i].as_gigawatts())
                .sum::<f64>()
                / 48.0;
            // 1 January 1985 was a Tuesday: day 0 is weekday 1, Monday 0.
            let slot = if (day + 1) % 7 >= 5 {
                &mut weekend
            } else {
                &mut weekday
            };
            slot.0 += mean;
            slot.1 += 1;
        }
        let ratio = (weekend.0 / weekend.1 as f64) / (weekday.0 / weekday.1 as f64);
        if ratio > worst.0 {
            worst = (ratio, year);
        }
    }
    assert!(
        worst.0 < 0.95,
        "in {} weekends carry {:.3} of weekday demand: not that year's own weekends",
        worst.1,
        worst.0
    );
}

// ---------------------------------------------------------------------
// R3-M13: the rebuilt years carry no artefact minimum, and the fit's
// error is reported the honest way.
// ---------------------------------------------------------------------

/// The lowest half-hour, in MW, of the observed demand (national demand
/// plus NESO's embedded wind and solar estimates, the pack's own
/// convention) over the years the fit used.
fn lowest_recorded_half_hour_mw() -> (f64, i32) {
    let mut lowest = (f64::INFINITY, 0);
    for year in [2015, 2016, 2017, 2018, 2019, 2022, 2023, 2024] {
        let text = std::fs::read_to_string(
            root().join(format!("data/packs/neso-demand/raw/demanddata_{year}.csv")),
        )
        .unwrap();
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().unwrap().split(',').collect();
        let at = |name: &str| header.iter().position(|h| *h == name).unwrap();
        let (nd, wind, solar) = (
            at("ND"),
            at("EMBEDDED_WIND_GENERATION"),
            at("EMBEDDED_SOLAR_GENERATION"),
        );
        for line in lines {
            let cells: Vec<&str> = line.split(',').collect();
            let value = |i: usize| cells[i].parse::<f64>().unwrap();
            let total = value(nd) + value(wind) + value(solar);
            if total < lowest.0 {
                lowest = (total, year);
            }
        }
    }
    lowest
}

#[test]
fn no_rebuilt_year_has_a_lowest_half_hour_more_than_ten_percent_below_any_recorded_year() {
    let (recorded, recorded_year) = lowest_recorded_half_hour_mw();
    let mut faults = Vec::new();
    for year in 1985..=2024 {
        let path = root().join(format!("data/packs/demand-weather/demand_{year}.parquet"));
        let periods = if year % 4 == 0 { 366 * 48 } else { 365 * 48 };
        let trace =
            grid_core::trace::load_power_trace_mw(&path, "underlying_demand", periods).unwrap();
        let lowest = trace.min().unwrap().as_gigawatts() * 1000.0;
        if lowest < 0.9 * recorded {
            faults.push(format!(
                "{year}: lowest half-hour {lowest:.0} MW, more than 10% below the lowest \
                 recorded ({recorded:.0} MW in {recorded_year})"
            ));
        }
    }
    assert!(faults.is_empty(), "{} years: {faults:#?}", faults.len());
}

#[test]
fn the_fit_report_gives_the_error_with_each_years_mean_kept_and_on_the_ten_highest_days() {
    let text =
        std::fs::read_to_string(root().join("data/reference/demand-temperature-fit.json")).unwrap();
    for key in [
        "held_out_daily_error_pct_rms_mean_kept",
        "held_out_winter_daily_error_pct_rms_mean_kept",
        "held_out_ten_highest_days_error_pct_by_year",
        "held_out_ten_highest_days_error_pct_pooled",
    ] {
        assert!(text.contains(&format!("\"{key}\"")), "report lacks {key}");
    }
    // The figure that took each year's mean away is not quoted again.
    assert!(
        !text.contains("\"held_out_daily_error_pct_rms\""),
        "the old de-meaned figure is still in the report"
    );
}
