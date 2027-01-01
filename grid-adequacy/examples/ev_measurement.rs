//! MEASUREMENT, not a build: does EV temperature response close the peak gap?
//!
//! `openspec/changes/ev-demand-overlay/` proposes a full engine package for
//! this — schema v9, a new module, every scenario migrated. Its own review
//! (`docs/notes/ev-demand-overlay-review.md`) says do not build it yet, on
//! the precedent that `demand-flexibility-rationing` was parked because its
//! headline deliverable came out of a fifty-line diagnostic instead. This
//! is that diagnostic.
//!
//! **These numbers are indicative and must not be published.** The derating
//! curve here is a piecewise-linear reading of published anchors, not the
//! transcribed, licence-checked, drift-guarded reference file the build
//! would carry. What this settles is whether the effect is worth building
//! for, and roughly how big it is.
//!
//! ## The quantum — the gate the proposal deferred, now resolved
//!
//! The CCC publishes surface transport split by subsector at 2050
//! (full dataset, `Subsector-level data`, Balanced Pathway / United
//! Kingdom / `Energy: gross demand electricity`). ALL TRANSCRIBED:
//!
//! | Car 87.4279 | Van 27.7982 | HGV 28.7561 | Rail 10.7430 |
//! | Bus 4.8461 | Other 2.8379 | Motorcycle 0.4296 | **total 162.839** |
//!
//! So no estimate is needed. Two transcribed cases bracket it:
//!
//! - **floor 120.5018 TWh** — car + van + bus + motorcycle. Battery road
//!   vehicles, whose consumption per km rises in cold both from battery
//!   chemistry and from heating the cabin off the traction battery.
//! - **ceiling 149.2579 TWh** — the above plus HGV. Heavy goods will be
//!   part battery and part hydrogen or catenary in the CCC's pathway, and
//!   cabin heating is a smaller share of a large tractive load, so the
//!   true derated quantity sits between the two.
//!
//! **Rail (10.7430) and "other" (2.8379) are excluded from both.** Rail is
//! electrified track, not a battery, and does not derate this way.
//!
//! ## The derating
//!
//! Read from `data/reference/ev-fleet.toml`: the GB-mean response curve
//! of Wu & Zhu (2025), iScience 28:113328, taken from the authors' own
//! CC BY 4.0 deposit (Zenodo 15755862) over the 233 published grid cells
//! covering Great Britain. Percentage extra consumption per unit
//! distance against the optimum, in 3 °C bands from −48 to +60 °C, GB
//! optimum 21.4545 °C. Normalised by one constant so the record mean
//! over 1985–2024 is exactly 1 — cold years therefore draw MORE than the
//! quantum and mild years less, which is the entire point. Never
//! renormalised per year.
//!
//! Driven by the SAME temperature record the heating overlay uses, so the
//! covariance between cold heat demand and cold EV demand is physical and
//! not an artefact of two unrelated series.
//!
//! ## Within-day shape
//!
//! Three cases, because the shape is not settled and the answer depends on
//! it more than on the quantum:
//!
//! - `flat` — the day's energy spread evenly. A lower bound, and not a
//!   real behaviour: it happens to roughly cancel the peak it replaces,
//!   because the 2024 shape it is carved out of is itself peaky.
//! - `overnight` — a 00:30-06:30 plateau, the shape managed charging
//!   would aim at, without modelling an optimiser.
//! - `plug-on-arrival` — most vehicles plugged in as people get home,
//!   charging at nominal power, so the load lands ON TOP OF the existing
//!   evening peak. The realistic unmanaged case and the upper bound.
//!
//! No optimised smart charging here — that needs the water-fill allocator
//! and belongs to the build.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example ev_measurement
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::trace::{Trace, load_temperature_trace_c};
use grid_core::units::{Duration, Power};

const FIRM_DEMAND_TWH: f64 = 692.025;
const RESIDENTIAL_HEAT_TWH: f64 = 140.091;
const LOSS_UPLIFT: f64 = 767.8308 / FIRM_DEMAND_TWH;
const TRACE_2024_TWH: f64 = 261.8258865;
const PERIODS_PER_DAY: usize = 48;

/// (label, road-EV quantum TWh consumption-side) — both transcribed.
const QUANTA: [(&str, f64); 2] = [("road excl. HGV", 120.5018), ("road incl. HGV", 149.2579)];

/// The GB derating curve, loaded from the drift-guarded reference file.
/// `(band_from_c, band_to_c, percentage extra consumption)`.
fn load_curve(root: &Path) -> Vec<(f64, f64, f64)> {
    let text = std::fs::read_to_string(root.join("data/reference/ev-fleet.toml"))
        .expect("ev-fleet.toml is readable");
    let mut bands = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("{ from_c") {
            continue;
        }
        let number = |key: &str| -> f64 {
            let after = line.split(key).nth(1).expect("key present");
            after
                .trim_start_matches([' ', '='])
                .split([',', ' ', '}'])
                .next()
                .expect("value")
                .parse()
                .expect("number")
        };
        bands.push((number("from_c"), number("to_c"), number("extra_pct")));
    }
    assert_eq!(bands.len(), 36, "expected 36 temperature bands");
    bands
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let scenario = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");
    let temperatures =
        load_temperature_trace_c(&root.join("data/weather/gb_t2m_pop.parquet"), "t2m_pop")
            .expect("temperature trace loads");

    let curve = load_curve(&root);
    // Daily multipliers, normalised once over the whole record.
    let daily = daily_multipliers(&temperatures, &curve);

    println!("EV MEASUREMENT — indicative only, NOT for publication\n");
    println!(
        "  {:<34} {:>10} {:>11} {:>13} {:>9}",
        "case", "2010 peak", "record peak", "2010 GWh", "years/40"
    );

    let base_scenario = scenario.clone();
    let base_inputs = load_run_inputs(&base_scenario, &root).expect("inputs load");
    let base_result = run(&base_scenario, &base_inputs).expect("run completes");
    report("no EV response (committed)", &base_result, &base_inputs);

    for (label, road_twh) in QUANTA {
        for shape in ["flat", "overnight", "plug-on-arrival"] {
            let mut this = scenario.clone();
            // Carve the road-EV quantum out of the flat remainder.
            this.zones[0].demand.annual_scale =
                (FIRM_DEMAND_TWH - RESIDENTIAL_HEAT_TWH - road_twh) * LOSS_UPLIFT / TRACE_2024_TWH;
            let mut inputs = load_run_inputs(&this, &root).expect("inputs load");

            let ev = ev_series(
                &daily,
                road_twh * LOSS_UPLIFT,
                shape,
                inputs.demand.values().len(),
            );
            let combined: Vec<Power> = inputs
                .demand
                .values()
                .iter()
                .zip(&ev)
                .map(|(d, e)| *d + *e)
                .collect();
            inputs.demand =
                Trace::from_parts(inputs.demand.start(), combined).expect("demand with EV");

            let result = run(&this, &inputs).expect("run completes");
            report(&format!("{label}, {shape} charging"), &result, &inputs);
        }
    }

    println!(
        "\nMontford's published claim is a 2010 peak of \"over 200 GW\" \
         (docs/notes/montford-2010-claim.md). Non-residential building heat is STILL \
         weather-blind in every row above — worth a further 7-25 GW on the 2010 peak by \
         the bracket already measured — so these are not the final figures either."
    );
}

fn report(label: &str, result: &grid_adequacy::RunResult, inputs: &grid_adequacy::RunInputs) {
    let dt = Duration::half_hour();
    let (mut y2010, mut peak_2010, mut record_peak) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut short: BTreeMap<i64, bool> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let year = result.timestamp_at(index).civil_date().0;
        let entry = short.entry(year).or_insert(false);
        if power.as_gigawatts() > 0.0 {
            *entry = true;
        }
        let demand = inputs.demand.values()[index].as_gigawatts();
        record_peak = record_peak.max(demand);
        if year == 2010 {
            y2010 += (power * dt).as_gigawatt_hours();
            peak_2010 = peak_2010.max(demand);
        }
    }
    println!(
        "  {label:<34} {peak_2010:>10.2} {record_peak:>11.2} {y2010:>13.1} {:>9}",
        short.values().filter(|v| **v).count()
    );
}

/// One normalised multiplier per day of the record.
fn daily_multipliers(
    temperatures: &Trace<grid_core::units::Temperature>,
    curve: &[(f64, f64, f64)],
) -> Vec<f64> {
    let values = temperatures.values();
    let days = values.len() / PERIODS_PER_DAY;
    let mut raw = Vec::with_capacity(days);
    for day in 0..days {
        let slice = &values[day * PERIODS_PER_DAY..(day + 1) * PERIODS_PER_DAY];
        let mean_c = slice.iter().map(|t| t.as_celsius()).sum::<f64>() / PERIODS_PER_DAY as f64;
        raw.push(1.0 + extra_fraction(mean_c, curve));
    }
    let mean = raw.iter().sum::<f64>() / raw.len() as f64;
    raw.into_iter().map(|m| m / mean).collect()
}

/// Extra consumption as a FRACTION (not a percentage), interpolated
/// linearly between the midpoints of the published 3 °C bands so the
/// curve is continuous rather than a staircase. Flat outside the range.
fn extra_fraction(celsius: f64, curve: &[(f64, f64, f64)]) -> f64 {
    let midpoint = |b: &(f64, f64, f64)| 0.5 * (b.0 + b.1);
    let first = &curve[0];
    let last = &curve[curve.len() - 1];
    if celsius <= midpoint(first) {
        return first.2 / 100.0;
    }
    if celsius >= midpoint(last) {
        return last.2 / 100.0;
    }
    for pair in curve.windows(2) {
        let (m0, m1) = (midpoint(&pair[0]), midpoint(&pair[1]));
        if celsius <= m1 {
            let t = (celsius - m0) / (m1 - m0);
            return (pair[0].2 + (pair[1].2 - pair[0].2) * t) / 100.0;
        }
    }
    last.2 / 100.0
}

/// The EV demand series: the day's energy, scaled by that day's
/// multiplier, allocated within the day by the chosen shape.
fn ev_series(daily: &[f64], quantum_twh: f64, shape: &str, periods: usize) -> Vec<Power> {
    let days = periods / PERIODS_PER_DAY;
    // Mean daily energy in GWh. The quantum is a record-mean ANNUAL
    // figure and the multipliers already average to 1 over the record,
    // so the whole record must carry 40 x quantum:
    //   mean_daily = 40 x quantum_GWh / days_in_record.
    let mean_daily_gwh = 40.0 * quantum_twh * 1000.0 / daily.len() as f64;
    // Within-day weights.
    let weights: Vec<f64> = (0..PERIODS_PER_DAY)
        .map(|p| {
            let hour = p as f64 * 0.5;
            match shape {
                // Spread evenly: a lower bound on the peak contribution.
                "flat" => 1.0,
                // Overnight plateau — the shape managed charging would
                // aim at, without modelling the optimiser.
                "overnight" => {
                    if !(0.5..6.5).contains(&hour) {
                        0.05
                    } else {
                        1.0
                    }
                }
                // Plug-on-arrival: most vehicles plug in as people get
                // home and charge at nominal power, so the load lands
                // ON TOP OF the existing evening peak. This is the
                // upper bound, and the case that matters.
                _ => {
                    if (16.5..21.0).contains(&hour) {
                        1.0
                    } else if (21.0..24.0).contains(&hour) {
                        0.35
                    } else {
                        0.05
                    }
                }
            }
        })
        .collect();
    let weight_sum: f64 = weights.iter().sum();

    let mut series = Vec::with_capacity(periods);
    for day in 0..days {
        let energy = mean_daily_gwh * daily.get(day).copied().unwrap_or(1.0);
        for weight in &weights {
            // GWh in the half-hour -> GW.
            series.push(Power::gigawatts(energy * weight / weight_sum / 0.5));
        }
    }
    series.resize(periods, Power::gigawatts(0.0));
    series
}
