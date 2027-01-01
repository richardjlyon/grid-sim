//! Acceptance pins for the Montford 2010 replication.
//!
//! The claim under replication (public thread, 24 July 2026): the
//! Climate Change Committee's 2050 electricity system fails against the
//! cold, still weather of 2010. The extension this project adds: the
//! same system against all forty weather years, 1985-2024, so the
//! question "was 2010 cherry-picked?" gets a measured answer instead of
//! an assertion.
//!
//! Every number quoted anywhere from this work is pinned here first
//! (the project's standing rule). Two scenarios are run:
//!
//! - `ccc-cb7-bp-2050-40y.toml` — each year's WIND AND SUN, but the
//!   2024 demand shape tiled onto every year, so no year is felt as
//!   COLD. Adequacy-favourable by construction, and kept as the
//!   CONTROL.
//! - `ccc-cb7-bp-2050-40y-heated.toml` — the same fleet with the CCC's
//!   own residential heat electricity lifted out of the flat demand
//!   total and put back as a temperature-driven load, so each year is
//!   felt as its own cold as well as its own wind.
//!
//! The two are identical in fleet, storage, demand basis and loss
//! treatment. They differ ONLY in whether demand responds to
//! temperature, so everything below is attributable to that alone.
//!
//! Both carry network losses: the CCC's published 692.025 TWh is
//! consumption-side and is grossed to a generation-side 767.8308 TWh
//! (docs/notes/research-q5-loss-reconciliation.md).
//!
//! **The headline finding is that the ranking moves.** Unheated, 2010
//! is the third-worst year of forty. Heated, it is the worst. That is a
//! measured result, not a target: the heated run was built and run
//! before the ranking was looked at, and had 2010 stayed mid-table that
//! would have been reported as it stood.
//!
//! Determinism basis (ADR-5): `results = f(scenario, data-pack
//! checksums, engine)`. These pins hold bit-for-bit while the two
//! scenario files, the per-year packs (`data/packs/cf-physical`,
//! `data/packs/demand-tiled`, `data/weather/gb_t2m_pop.parquet`) and
//! the engine are unchanged. A deliberate change to any of them is a
//! knowing re-pin and is recorded, never quietly absorbed.
//!
//! These tests need the fetched per-year packs (not committed). They
//! FAIL LOUDLY (no `#[ignore]`) if anything is missing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::collections::BTreeMap;
use std::path::PathBuf;

use grid_adequacy::{RunResult, load_run_inputs, run};
use grid_core::scenario::{Scenario, TechId};
use grid_core::trace::Trace;
use grid_core::units::{Duration, Energy, PerUnit, Power};

const UNHEATED: &str = "scenarios/ccc-cb7-bp-2050-40y.toml";
const HEATED: &str = "scenarios/ccc-cb7-bp-2050-40y-heated.toml";

/// The full 1985-2024 record: 30 x 365 + 10 x 366 days, half-hourly.
const FULL_RECORD_PERIODS: usize = 701_280;

/// The CCC's published residential heat electricity at 2050, TWh
/// (CB7 full dataset, `Subsector-level data`, rows 29615 + 30343).
/// CONSUMPTION-SIDE — the anchor for the published efficiency gate,
/// which never moves.
const CCC_HEAT_ELECTRICITY_TWH: f64 = 140.091;

/// What the overlay must actually draw, TWh — GENERATION-SIDE, i.e.
/// the above plus its pro-rata share of network losses (15.3458 TWh).
/// Derivation in `examples/heated_calibration.rs`.
const TARGET_ELECTRICITY_TWH: f64 = 155.4368;

/// The road-vehicle quantum the scenario now carries, TWh,
/// generation-side: 149.2579 transcribed x the loss uplift.
const EV_QUANTUM_TWH: f64 = 165.6079;

/// The published bracket on the implied residential seasonal
/// efficiency: at least 1.0, and at most 1 + 176.76/140.091, where
/// 176.76 TWh is the WHOLE ECONOMY's ambient heat at 2050 (CB7
/// Charts-and-data sheet `10.4`, row 104).
const SCOP_CEILING: f64 = 1.0 + 176.76 / CCC_HEAT_ELECTRICITY_TWH;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn load(relative: &str) -> Scenario {
    Scenario::load(&root().join(relative)).expect("scenario loads")
}

fn run_scenario(relative: &str) -> RunResult {
    let scenario = load(relative);
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    run(&scenario, &inputs).expect("run completes")
}

/// Per-weather-year unserved energy, hours short, and deepest
/// half-hour, keyed by calendar year.
struct PerYear {
    unserved: BTreeMap<i64, f64>,
    hours_short: BTreeMap<i64, f64>,
    deepest_gw: BTreeMap<i64, f64>,
}

fn per_year(result: &RunResult) -> PerYear {
    let dt = Duration::half_hour();
    let mut unserved: BTreeMap<i64, f64> = BTreeMap::new();
    let mut hours_short: BTreeMap<i64, f64> = BTreeMap::new();
    let mut deepest_gw: BTreeMap<i64, f64> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let (year, _, _) = result.timestamp_at(index).civil_date();
        *unserved.entry(year).or_insert(0.0) += (power * dt).as_gigawatt_hours();
        if power > Power::gigawatts(0.0) {
            *hours_short.entry(year).or_insert(0.0) += 0.5;
            let worst = deepest_gw.entry(year).or_insert(0.0);
            *worst = worst.max(power.as_gigawatts());
        }
    }
    PerYear {
        unserved,
        hours_short,
        deepest_gw,
    }
}

/// Years ordered worst-first by unserved energy.
fn ranked(per: &PerYear) -> Vec<(i64, f64)> {
    let mut years: Vec<(i64, f64)> = per.unserved.iter().map(|(y, e)| (*y, *e)).collect();
    years.sort_by(|a, b| b.1.partial_cmp(&a.1).expect("finite energies"));
    years
}

fn rank_of(per: &PerYear, year: i64) -> usize {
    ranked(per)
        .iter()
        .position(|(y, _)| *y == year)
        .expect("the year is in the record")
        + 1
}

/// GWh comparison tolerance. The runs are deterministic, so this is a
/// guard against float-formatting drift, not a real band.
fn close(actual: f64, pinned: f64, tolerance: f64) -> bool {
    (actual - pinned).abs() <= tolerance
}

// ---------------------------------------------------------------------
// 1. The heating overlay reproduces the CCC's own electricity.
// ---------------------------------------------------------------------

/// The heated scenario's heat quantum is CALIBRATED, not transcribed:
/// it is the delivered heat whose record-mean annual electrical draw
/// equals the CCC's published 140.091 TWh. This test is what makes that
/// claim checkable — if the portfolio, the COP reference file or the
/// temperature record moves, the calibration no longer holds and the
/// quantum in the scenario file must be re-derived, not left standing.
#[test]
fn the_heating_overlay_draws_exactly_the_ccc_published_heat_electricity() {
    let scenario = load(HEATED);
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let overlay = inputs
        .heating
        .as_ref()
        .expect("the heated scenario declares a heating overlay");

    let dt = Duration::half_hour();
    let total: Energy = overlay
        .electrical_total
        .iter()
        .fold(Energy::gigawatt_hours(0.0), |acc, &p| acc + p * dt);
    let annual_twh = total.as_gigawatt_hours() / 1000.0 / 40.0;
    assert!(
        close(annual_twh, TARGET_ELECTRICITY_TWH, 0.001),
        "the overlay draws {annual_twh:.6} TWh a year against the generation-side target \
         {TARGET_ELECTRICITY_TWH} — re-derive delivered_heat_twh with \
         `cargo run --release -p grid-adequacy --example heated_calibration`"
    );

    // The published gate (CB7 figure 10.4): the implied residential
    // seasonal efficiency must lie inside the bracket the CCC's own
    // ambient-heat flow allows. An all-heat-pump portfolio implies
    // 2.65 and FAILS this — which is why the CCC's own 13% direct
    // electric share is in the scenario.
    let scop = overlay
        .seasonal_cop()
        .expect("the overlay draws electricity");
    assert!(
        (1.0..=SCOP_CEILING).contains(&scop),
        "implied seasonal efficiency {scop:.4} is outside the CCC's own published bracket \
         [1.00, {SCOP_CEILING:.2}] — this contradicts CB7 figure 10.4 and must be resolved \
         upstream, not recorded"
    );
    pins::num("ccc2050_40y.seasonal_cop", scop, 0.0005);
}

/// The scenario's road-vehicle quantum is the CCC's own transcribed
/// subsector total, grossed for network losses on the same basis as
/// everything else — not an estimate. Pinned so a later edit cannot
/// quietly change what fraction of demand responds to temperature.
#[test]
fn the_ev_overlay_carries_the_transcribed_road_quantum() {
    let scenario = load(HEATED);
    let spec = scenario.zones[0]
        .demand
        .ev
        .as_ref()
        .expect("the heated scenario declares an EV overlay");
    let twh = spec.annual_energy_twh.as_gigawatt_hours() / 1000.0;
    assert!(
        close(twh, EV_QUANTUM_TWH, 0.0001),
        "EV quantum {twh:.4} TWh against the transcribed {EV_QUANTUM_TWH}"
    );

    // And the overlay actually delivers it, record-mean.
    let inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let overlay = inputs.ev.as_ref().expect("EV overlay computed");
    let dt = Duration::half_hour();
    let total: Energy = overlay
        .total
        .iter()
        .fold(Energy::gigawatt_hours(0.0), |acc, &p| acc + p * dt);
    let annual = total.as_gigawatt_hours() / 1000.0 / 40.0;
    assert!(
        close(annual, EV_QUANTUM_TWH, 0.2),
        "the overlay draws {annual:.4} TWh a year against a quantum of {EV_QUANTUM_TWH}"
    );
}

// ---------------------------------------------------------------------
// 2. The forty-year result, unheated and heated.
// ---------------------------------------------------------------------

/// Both runs cover the whole record, and in both of them EVERY ONE of
/// the forty weather years falls short. That is the load-bearing
/// finding: the pathway does not fail only in a picked year.
#[test]
fn every_weather_year_falls_short_in_both_runs() {
    for relative in [UNHEATED, HEATED] {
        let result = run_scenario(relative);
        assert_eq!(result.periods(), FULL_RECORD_PERIODS, "{relative}");
        let per = per_year(&result);
        assert_eq!(per.unserved.len(), 40, "{relative}: forty weather years");
        for (year, energy) in &per.unserved {
            assert!(
                *energy > 0.0,
                "{relative}: {year} has no shortfall — the 'every year falls short' finding \
                 no longer holds and must be restated, not patched"
            );
        }
    }
}

/// The record's pins for one run: the total, 2010's own figures, the
/// worst years and the median.
fn pin_record(name: &str, result: &RunResult, per: &PerYear) {
    let order = ranked(per);
    let key = |what: &str| format!("ccc2050_40y.{name}.{what}");
    pins::num(
        &key("unserved_gwh"),
        result.total_unserved().as_gigawatt_hours(),
        1.0,
    );
    pins::num(&key("2010_unserved_gwh"), per.unserved[&2010], 0.5);
    pins::num(&key("2010_hours_short"), per.hours_short[&2010], 0.01);
    pins::num(&key("2010_deepest_gw"), per.deepest_gw[&2010], 0.01);
    pins::text(&key("2010_rank"), rank_of(per, 2010));
    pins::text(&key("worst_year"), order[0].0);
    pins::num(&key("worst_unserved_gwh"), order[0].1, 0.5);
    pins::text(&key("second_worst_year"), order[1].0);
    pins::num(&key("second_worst_unserved_gwh"), order[1].1, 0.5);
    pins::num(&key("median_unserved_gwh"), order[order.len() / 2].1, 0.5);
    pins::text(
        &key("years_short"),
        per.unserved.values().filter(|e| **e > 0.0).count(),
    );
}

/// The unheated control's pins. 2010 is BAD BUT NOT EXCEPTIONAL here:
/// third of forty. On its own that reading understates the case,
/// because it feels 2010's wind and not its cold.
#[test]
fn unheated_forty_year_pins_are_exact() {
    let result = run_scenario(UNHEATED);
    let per = per_year(&result);
    pin_record("unheated", &result, &per);
}

/// The heated forty-year pins — the study's headline numbers.
///
/// **2010 is the worst year of the forty once cold is modelled.** The
/// shortfall in that year more than quadruples and the deepest
/// half-hour nearly doubles, because the CCC's 2050 system meets a cold
/// still fortnight with a heat-pump-dominated heating fleet whose
/// efficiency falls exactly when its load rises.
#[test]
fn heated_forty_year_pins_are_exact() {
    let result = run_scenario(HEATED);
    let per = per_year(&result);
    pin_record("heated", &result, &per);
}

/// THE CALENDAR OF THE SHORTFALL, for the forty winters page: how many
/// days carry one, in which months, and where the unmet energy falls.
/// Days and months are UTC calendar days; a day carries a shortfall when
/// any of its half-hours has unserved energy.
#[test]
fn the_calendar_of_the_heated_shortfall_is_pinned() {
    let result = run_scenario(HEATED);
    let dt = Duration::half_hour();
    // (year, month, day) -> unserved GWh, and whether any half-hour is short.
    let mut days: BTreeMap<(i64, u32, u32), (f64, bool)> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let (year, month, day) = result.timestamp_at(index).civil_date();
        let entry = days
            .entry((year, u32::from(month), u32::from(day)))
            .or_insert((0.0, false));
        entry.0 += (power * dt).as_gigawatt_hours();
        entry.1 |= power > Power::gigawatts(0.0);
    }
    let all_days = days.len();
    let short_days = days.values().filter(|d| d.1).count();
    let total: f64 = days.values().map(|d| d.0).sum();
    let pct = |part: f64, whole: f64| 100.0 * part / whole;

    // Share of each calendar month's days that carry a shortfall.
    let share_of_days = |month: u32| {
        let of_month: Vec<_> = days.iter().filter(|(k, _)| k.1 == month).collect();
        pct(
            of_month.iter().filter(|(_, d)| d.1).count() as f64,
            of_month.len() as f64,
        )
    };
    let by_month: Vec<(u32, f64)> = (1..=12).map(|m| (m, share_of_days(m))).collect();
    let least = by_month
        .iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("twelve months");
    let most = by_month
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("twelve months");
    // Share of all the unmet energy that falls in the given months.
    let share_of_energy = |months: &[u32]| {
        pct(
            days.iter()
                .filter(|(k, _)| months.contains(&k.1))
                .map(|(_, d)| d.0)
                .sum(),
            total,
        )
    };

    let key = |what: &str| format!("ccc2050_40y.heated.calendar.{what}");
    pins::text(&key("days"), all_days);
    pins::text(&key("days_short"), short_days);
    pins::num(
        &key("days_short_pct"),
        pct(short_days as f64, all_days as f64),
        0.05,
    );
    pins::text(&key("month_with_fewest_days_short"), least.0);
    pins::num(&key("fewest_days_short_in_a_month_pct"), least.1, 0.05);
    pins::text(&key("month_with_most_days_short"), most.0);
    pins::num(&key("most_days_short_in_a_month_pct"), most.1, 0.05);
    pins::num(
        &key("energy_nov_to_mar_pct"),
        share_of_energy(&[11, 12, 1, 2, 3]),
        0.05,
    );
    pins::num(&key("energy_january_pct"), share_of_energy(&[1]), 0.05);
    pins::num(
        &key("energy_jun_to_aug_pct"),
        share_of_energy(&[6, 7, 8]),
        0.05,
    );
}

/// The direction the cold moves things, stated as a relationship rather
/// than a level so it survives a re-pin: modelling temperature makes
/// every year worse, and makes 2010 worse than it makes the record.
#[test]
fn modelling_cold_moves_2010_up_the_ranking() {
    let unheated = per_year(&run_scenario(UNHEATED));
    let heated = per_year(&run_scenario(HEATED));

    for year in unheated.unserved.keys() {
        assert!(
            heated.unserved[year] > unheated.unserved[year],
            "{year}: heating did not raise the shortfall — check the decomposition before \
             reading anything else here"
        );
    }
    assert!(
        rank_of(&heated, 2010) < rank_of(&unheated, 2010),
        "2010 did not climb the ranking when cold was modelled: unheated rank {}, heated \
         rank {}. That is a reportable finding, not a bug to be silenced.",
        rank_of(&unheated, 2010),
        rank_of(&heated, 2010)
    );
}

// ---------------------------------------------------------------------
// 3. The non-residential heat bracket.
// ---------------------------------------------------------------------

// The non-residential heat bracket previously pinned here has been
// REMOVED, not silently changed. Its carve-out arithmetic subtracted
// only residential heat from the demand basis, which was right before
// vehicles were carved out too and is double-counting now. The finding
// it recorded still stands — commercial and public building heat is
// weather-blind and its omission understates the peak — and it is
// carried in docs/notes/scenario-guide.md and the scenario header.
// Re-measure against the current construction before quoting a figure.

// ---------------------------------------------------------------------
// 4. The bookends: the pathway granted its own advantages.
// ---------------------------------------------------------------------

/// `cf' = cf^a`, `a` solved so the mean hits `target` — the tail-weighted
/// turbine uplift, which lifts light-wind hours proportionally more than
/// windy ones at identical annual energy. Duplicated from
/// `examples/bookend_turbines.rs` deliberately: the pin must not depend
/// on a diagnostic that could be edited without the test noticing.
fn tail_uplift(trace: &Trace<PerUnit>, target: f64) -> Trace<PerUnit> {
    let mean = |a: f64| -> f64 {
        trace
            .values()
            .iter()
            .map(|v| v.value().powf(a))
            .sum::<f64>()
            / trace.values().len() as f64
    };
    let (mut lo, mut hi) = (0.01_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mean(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let a = 0.5 * (lo + hi);
    Trace::from_parts(
        trace.start(),
        trace
            .values()
            .iter()
            .map(|v| PerUnit::new(v.value().powf(a).min(1.0)))
            .collect(),
    )
    .expect("uplifted trace")
}

/// Level demand within non-overlapping windows, shifting at most
/// `cap_gw` out of any half-hour and returning exactly that energy to the
/// same window. Shift, never shed.
fn shift_load(demand: &Trace<Power>, window: usize, cap_gw: f64) -> Trace<Power> {
    let mut values: Vec<f64> = demand.values().iter().map(|p| p.as_gigawatts()).collect();
    for chunk in values.chunks_mut(window) {
        let lo = chunk.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = chunk.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if hi - lo < 1e-12 {
            continue;
        }
        let net = |level: f64| -> f64 {
            chunk
                .iter()
                .map(|d| (d - level).max(0.0).min(cap_gw))
                .sum::<f64>()
                - chunk.iter().map(|d| (level - d).max(0.0)).sum::<f64>()
        };
        let (mut a, mut b) = (lo, hi);
        for _ in 0..100 {
            let mid = 0.5 * (a + b);
            if net(mid) > 0.0 {
                a = mid;
            } else {
                b = mid;
            }
        }
        let level = 0.5 * (a + b);
        let removed: f64 = chunk.iter().map(|d| (d - level).max(0.0).min(cap_gw)).sum();
        let headroom: f64 = chunk.iter().map(|d| (level - d).max(0.0)).sum();
        if headroom <= 0.0 {
            continue;
        }
        for d in chunk.iter_mut() {
            if *d > level {
                *d -= (*d - level).min(cap_gw);
            } else {
                *d += (level - *d) * removed / headroom;
            }
        }
    }
    Trace::from_parts(
        demand.start(),
        values.into_iter().map(Power::gigawatts).collect(),
    )
    .expect("shifted demand")
}

/// **The test that settles the register's promotion rule.**
///
/// The pathway is handed both advantages it is currently denied: the
/// turbine performance its own 2050 output implies, in the generous
/// tail-weighted shape, AND its own 32.55 GW of demand flexibility,
/// shifting load within a 24-hour window. Between them these are the
/// largest two corrections available to it.
///
/// Every one of the forty weather years still falls short. That is what
/// makes the conclusion robust, and it is why the remaining corrections
/// in `openspec/changes/` stay caveats rather than becoming work.
#[test]
fn every_year_still_falls_short_with_both_bookends_granted() {
    let scenario = load(HEATED);
    let base = load_run_inputs(&scenario, &root()).expect("inputs load");

    // Flexibility alone: the shortfall barely moves, because the holes
    // are longer than the window has trough to give.
    let mut flex_only = base.clone();
    flex_only.demand = shift_load(&base.demand, 96, 32.55);
    let flex = run(&scenario, &flex_only).expect("run completes");
    pins::num(
        "ccc2050_40y.flexibility.unserved_gwh",
        flex.total_unserved().as_gigawatt_hours(),
        1.0,
    );

    // Both granted. The scenario already has the CCC's annual output, as a
    // plain multiplier. The bookend gives the same output in the kinder,
    // tail-weighted shape, so it starts from the unscaled traces.
    let mut unscaled = scenario.clone();
    for entry in &mut unscaled.zones[0].fleet {
        entry.capacity_factor_scale = None;
    }
    let unscaled = load_run_inputs(&unscaled, &root()).expect("inputs load");
    let mut both = base.clone();
    for (tech, target) in [
        ("offshore_wind", 0.4651_f64),
        ("onshore_wind", 0.3278),
        ("solar", 0.0993),
    ] {
        let id = TechId::new(tech);
        let Some(trace) = unscaled.capacity_factors.get(&id) else {
            continue;
        };
        both.capacity_factors.insert(id, tail_uplift(trace, target));
    }
    both.demand = shift_load(&base.demand, 96, 32.55);
    let result = run(&scenario, &both).expect("run completes");

    let per = per_year(&result);
    assert_eq!(per.unserved.len(), 40);
    for (year, energy) in &per.unserved {
        assert!(
            *energy > 0.0,
            "{year} copes once both bookends are granted. THE CONCLUSION IS NO LONGER \
             ROBUST — this is a reportable finding and the caveats in openspec/changes/ \
             must be promoted to work, not left as caveats."
        );
    }
    pin_record("both_bookends", &result, &per);
}

/// **The autarky assumption is not load-bearing, and this proves it.**
///
/// The committed scenarios carry 27.938 GW of interconnection at zero
/// availability — Britain as an island. That is the strongest single
/// criticism available against this study: a reader will say the
/// shortfall was manufactured by deleting imports.
///
/// Hand the pathway the FULL published capacity as firm supply in every
/// half-hour of forty years — no outage, no correlated European
/// scarcity when the same anticyclone sits over both sides of the
/// cable, no export obligation — and every weather year still falls
/// short. The number is a ceiling on what interconnection could
/// contribute, not an estimate of what it would.
#[test]
fn every_year_still_falls_short_with_full_interconnection_granted() {
    let scenario = load(HEATED);
    let mut inputs = load_run_inputs(&scenario, &root()).expect("inputs load");
    let periods = inputs.demand.values().len();
    inputs.exogenous.push(grid_adequacy::ExogenousSupply {
        label: "interconnection-generous".to_owned(),
        imports: true,
        reliability: grid_core::scenario::ExogenousReliability::Firm,
        trace: Trace::from_parts(
            inputs.demand.start(),
            vec![Power::gigawatts(27.938); periods],
        )
        .expect("import trace"),
    });

    let result = run(&scenario, &inputs).expect("run completes");
    let per = per_year(&result);
    for (year, energy) in &per.unserved {
        assert!(
            *energy > 0.0,
            "{year} copes on full firm interconnection. The autarky assumption IS \
             load-bearing after all — that is a reportable finding and the study cannot \
             be published without it."
        );
    }
    pin_record("full_interconnection", &result, &per);
}

// ---------------------------------------------------------------------
// 5. Peak demand, with and without the Committee's flexibility.
// ---------------------------------------------------------------------

/// **The peak figures, pinned — because they are quoted.**
///
/// The 2050 peak is the study's most-quoted single number and it was
/// previously read off a figure script that recomputed it, which made
/// the script a second and untested account of the run. It is pinned
/// here so nothing quotes it from anywhere else.
///
/// Three peaks, all read as the maximum half-hour of ADJUSTED demand —
/// what the fleet must actually meet, generation-side, after every
/// overlay is summed in:
///
/// - the CONTROL, which feels each year's wind but not its cold;
/// - the study's encoding, where cold and vehicles both respond to
///   temperature and charging is UNMANAGED (plug in on arrival home);
/// - the same run granted the Committee's own 32.55 GW of demand
///   flexibility within a 24-hour window. This is flexibility applied to
///   ALL demand, vehicles still on the unmanaged profile. It is NOT
///   managed charging, and was labelled as such until December 2026
///   (TRIAGE, 185.3 GW). With every vehicle on the overnight profile the
///   2010 peak is 211.8 GW; with charging spread flat it is 165.4 GW.
///
/// **The gap between the last two is the finding.** They are the same
/// model, the same fleet and the same weather; the only difference is
/// whether the Committee's demand flexibility is granted, and it is worth
/// more than thirty gigawatts of peak.
#[test]
fn the_peak_with_and_without_the_committees_flexibility_is_pinned() {
    let unheated = load_run_inputs(&load(UNHEATED), &root()).expect("inputs load");
    let heated = load_run_inputs(&load(HEATED), &root()).expect("inputs load");

    // Peak WITHIN one calendar year, and across the whole record. The
    // two are different numbers and have been confused before: 2010 is
    // the year under discussion, but it is not the worst year the record
    // holds.
    let peak_in = |demand: &Trace<Power>, year: Option<i64>| -> f64 {
        demand
            .values()
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                year.is_none_or(|y| demand.start().plus_periods(*index as i64).civil_date().0 == y)
            })
            .map(|(_, p)| p.as_gigawatts())
            .fold(f64::NEG_INFINITY, f64::max)
    };

    let control = peak_in(&unheated.demand, Some(2010));
    let unmanaged = peak_in(&heated.demand, Some(2010));
    let flexible = peak_in(&shift_load(&heated.demand, 48, 32.55), Some(2010));
    let record = peak_in(&heated.demand, None);

    pins::num("ccc2050_40y.unheated.2010_peak_gw", control, 0.05);
    pins::num("ccc2050_40y.heated.2010_peak_gw", unmanaged, 0.05);
    pins::num("ccc2050_40y.flexibility.2010_peak_gw", flexible, 0.05);
    pins::num("ccc2050_40y.heated.record_peak_gw", record, 0.05);
    assert!(
        unmanaged - flexible > 30.0,
        "the flexibility gap closed to {:.1} GW",
        unmanaged - flexible
    );
}

/// **The delivered efficiency figures, pinned — because they are quoted.**
///
/// Two numbers, and they are not the same number:
///
/// - the RECORD SEASONAL COP, total delivered heat over total electricity
///   across all forty years, which is what the fleet averages;
/// - the SINGLE COLDEST HALF-HOUR's ratio, which is the worst the fleet ever
///   does and the one the compounding argument turns on.
///
/// Both are AS-DELIVERED — heat at the emitter over electricity at the
/// generator — so they carry the field-trial deratings and network losses,
/// and both sit below any manufacturer's figure. A published page quoting
/// either must quote it from here.
#[test]
fn the_delivered_efficiency_is_pinned() {
    let inputs = load_run_inputs(&load(HEATED), &root()).expect("inputs load");
    let heating = inputs
        .heating
        .as_ref()
        .expect("heated scenario has a portfolio");

    let scop = heating
        .seasonal_cop()
        .expect("the overlay draws electricity");
    pins::num("ccc2050_40y.seasonal_cop", scop, 0.0005);

    // The worst half-hour: the smallest heat-per-electricity ratio anywhere
    // in the record. Taken over periods that actually draw, so a zero-load
    // summer half-hour cannot masquerade as an efficiency collapse.
    let worst = heating
        .delivered_heat
        .iter()
        .zip(&heating.electrical_total)
        .filter(|(_, e)| e.as_gigawatts() > 1e-9)
        .map(|(h, e)| h.as_gigawatts() / e.as_gigawatts())
        .fold(f64::INFINITY, f64::min);
    pins::num("ccc2050_40y.worst_half_hour_cop", worst, 0.0001);

    assert!(
        scop / worst > 1.3,
        "the efficiency collapse closed to {:.2}x — the compounding argument weakens",
        scop / worst
    );
}
