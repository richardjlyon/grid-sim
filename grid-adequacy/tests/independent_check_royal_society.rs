//! Publication gate, check 4, comparison A: the Royal Society's hydrogen
//! store (`docs/notes/independent-check.md`, section 3).
//!
//! The Society's model (AFRY demand, Renewables.ninja weather, its own
//! code) published the smallest hydrogen store that carries a wind, solar
//! and hydrogen system through 1980 to 2016. Grid Sim is given the same
//! published scenario and must reach a comparable answer with its own
//! demand shape, weather and engine.
//!
//! PASS MARK, fixed on 20 December 2026 before the first run (commit
//! d219826) and not to be moved: within 20% of the Society's figure, for
//! each of three store sizes and for the threshold. A case that misses is
//! `#[ignore]`d with the finding; it is never made to pass by changing
//! the mark or the scenario.
//!
//! SOURCE: Royal Society, *Large-scale electricity storage* (2023), ISBN
//! 978-1-78252-666-7, CC BY 4.0: section 1.3.3 (threshold), 2.4 (mix),
//! 2.5.2 (highest demand), 3.2.2 and figure 23 (the three cases), table 5
//! (efficiencies).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use grid_adequacy::{
    ExogenousSupply, RunInputs, SolveOptions, load_run_inputs, min_storage_for_zero_unserved, run,
};
use grid_core::scenario::{ExogenousReliability, Scenario, TraceFiles};
use grid_core::trace::Trace;
use grid_core::units::{Energy, PerUnit, Power};

const TEMPLATE: &str = "scenarios/royal-society-37y.toml";

// --- What the Society published ---

const DEMAND_TWH: f64 = 570.0;
const ELECTROLYSER_EFFICIENCY: f64 = 0.74;
const GENERATION_EFFICIENCY: f64 = 0.55;
const GENERATION_GW: f64 = 100.0;
/// Shares of wind and solar energy: 80% wind, of which 70% offshore.
const SHARES: [(&str, &str, f64); 3] = [
    ("offshore_wind", "offshore", 0.80 * 0.70),
    ("onshore_wind", "onshore", 0.80 * 0.30),
    ("solar", "solar", 0.20),
];
/// The report adds 20% to the smallest store; this takes it off again.
const CONTINGENCY: f64 = 1.2;
const THRESHOLD_TWH: f64 = 703.5;
/// Electrolysers at the threshold, where every surplus has to be stored.
const THRESHOLD_ELECTROLYSER_GW: f64 = 169.0;

/// One published case: (name, wind and solar TWh a year, electrolysers
/// GW, store TWh of hydrogen with the 20% added).
const CASES: [(&str, f64, f64, f64); 3] = [
    ("a1", 741.0, 89.4, 123.1),
    ("a2", 760.0, 77.7, 95.6),
    ("a3", 800.0, 58.0, 76.0),
];

const PASS_MARK: f64 = 0.20;

// --- What Grid Sim brings: its own demand shape and weather ---

/// Which years, and which demand files.
#[derive(Clone, Copy)]
struct Basis {
    name: &'static str,
    last_year: i32,
    demand_pack: &'static str,
}

/// The comparison the pass marks apply to: the years both records share,
/// one demand year repeated, as the Society repeated its one year.
const SHARED_YEARS: Basis = Basis {
    name: "shared_years",
    last_year: 2016,
    demand_pack: "demand-tiled",
};
/// Diagnostic: all forty years.
const FORTY_YEARS: Basis = Basis {
    name: "forty_years",
    last_year: 2024,
    demand_pack: "demand-tiled",
};
/// Diagnostic: demand follows each year's temperature.
const WEATHER_DEMAND: Basis = Basis {
    name: "weather_demand",
    last_year: 2016,
    demand_pack: "demand-weather",
};

const FIRST_YEAR: i32 = 1985;
const PERIODS_PER_YEAR: f64 = 365.25 * 48.0;
const HOURS_PER_YEAR: f64 = 365.25 * 24.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn files(basis: Basis, pattern: impl Fn(i32) -> String) -> TraceFiles {
    TraceFiles::from_paths((FIRST_YEAR..=basis.last_year).map(pattern).collect())
}

/// The Society's system on Grid Sim's demand shape and weather: demand of
/// 570 TWh a year, wind and solar of `supply_twh` a year in the Society's
/// shares, and its hydrogen store.
fn society_system(basis: Basis, supply_twh: f64, store_gw: f64) -> (Scenario, RunInputs) {
    let mut scenario = Scenario::load(&root().join(TEMPLATE)).unwrap();
    scenario.horizon.end = format!("{}-12-31T23:30:00Z", basis.last_year);
    let zone = &mut scenario.zones[0];
    zone.demand.base_profile = files(basis, |y| {
        format!("data/packs/{}/demand_{y}.parquet", basis.demand_pack)
    });
    zone.demand.annual_scale = 1.0;
    for (tech, file, _) in SHARES {
        let entry = zone
            .fleet
            .iter_mut()
            .find(|e| e.technology.as_str() == tech)
            .unwrap();
        entry.capacity_factor_trace = Some(files(basis, |y| {
            format!("data/packs/cf-physical/gb_{file}_cf_{y}.parquet")
        }));
        entry.capacity_factor_scale = None;
    }
    let store = &mut zone.storage[0];
    store.power_gw = Power::gigawatts(store_gw);
    store.round_trip_efficiency = PerUnit::new(ELECTROLYSER_EFFICIENCY * GENERATION_EFFICIENCY);

    // Scale demand and each fleet to the Society's yearly totals.
    let unscaled = load_run_inputs(&scenario, &root()).unwrap();
    let years = unscaled.demand.len() as f64 / PERIODS_PER_YEAR;
    let demand_twh = unscaled
        .demand
        .values()
        .iter()
        .map(|p| p.as_gigawatts() * 0.5)
        .sum::<f64>()
        / 1000.0
        / years;
    let zone = &mut scenario.zones[0];
    zone.demand.annual_scale = DEMAND_TWH / demand_twh;
    for (tech, _, share) in SHARES {
        let entry = zone
            .fleet
            .iter_mut()
            .find(|e| e.technology.as_str() == tech)
            .unwrap();
        let cf = &unscaled.capacity_factors[&entry.technology];
        let mean = cf.values().iter().map(|f| f.value()).sum::<f64>() / cf.len() as f64;
        entry.capacity_gw = Power::gigawatts(share * supply_twh * 1000.0 / (mean * HOURS_PER_YEAR));
    }
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    (scenario, inputs)
}

/// Wind and solar output, GW, each half-hour.
fn wind_and_solar(scenario: &Scenario, inputs: &RunInputs) -> Vec<f64> {
    let mut total = vec![0.0; inputs.demand.len()];
    for entry in &scenario.zones[0].fleet {
        if let Some(cf) = inputs.capacity_factors.get(&entry.technology) {
            for (sum, factor) in total.iter_mut().zip(cf.values()) {
                *sum += entry.capacity_gw.as_gigawatts() * factor.value();
            }
        }
    }
    total
}

/// The engine gives a store one power rating for both directions. A
/// smaller electrolyser is given by taking away, before the store sees
/// it, any surplus above the electrolyser's size.
fn limit_electrolysers(scenario: &Scenario, inputs: &mut RunInputs, electrolyser_gw: f64) {
    let beyond: Vec<Power> = wind_and_solar(scenario, inputs)
        .iter()
        .zip(inputs.demand.values())
        .map(|(supply, demand)| {
            let surplus = supply - demand.as_gigawatts();
            Power::gigawatts(-(surplus - electrolyser_gw).max(0.0))
        })
        .collect();
    inputs.exogenous.push(ExogenousSupply {
        label: "beyond_electrolysers".to_owned(),
        imports: false,
        reliability: ExogenousReliability::Excluded,
        trace: Trace::from_parts(inputs.demand.start(), beyond).unwrap(),
    });
}

/// Grid Sim's store units, GWh, as TWh of hydrogen: what the store can
/// deliver as electricity, divided by the Society's generating efficiency.
fn as_hydrogen_twh(store: Energy) -> f64 {
    let round_trip = ELECTROLYSER_EFFICIENCY * GENERATION_EFFICIENCY;
    store.as_gigawatt_hours() / 1000.0 * round_trip.sqrt() / GENERATION_EFFICIENCY
}

/// The smallest hydrogen store, TWh of hydrogen, that meets all demand.
fn smallest_store_twh(basis: Basis, supply_twh: f64, electrolyser_gw: f64) -> f64 {
    let (scenario, mut inputs) = society_system(basis, supply_twh, GENERATION_GW);
    limit_electrolysers(&scenario, &mut inputs, electrolyser_gw);
    let solved = min_storage_for_zero_unserved(&scenario, &inputs, 0, &SolveOptions::default())
        .unwrap_or_else(|e| {
            panic!(
                "{}: no store meets demand with {GENERATION_GW} GW of generating plant at \
                 {supply_twh} TWh a year: {e}",
                basis.name
            )
        });
    let peak = inputs
        .demand
        .values()
        .iter()
        .map(|p| p.as_gigawatts())
        .fold(0.0, f64::max);
    let store = as_hydrogen_twh(solved.naive.requirement);
    println!(
        "{} {supply_twh} TWh/yr, {electrolyser_gw} GW electrolysers: smallest store {store:.1} \
         TWh hydrogen ({:.0} GWh engine units); lowest on {}; leans on the full start: {}; \
         after one year's run-in: {}; highest demand {peak:.1} GW",
        basis.name,
        solved.naive.requirement.as_gigawatt_hours(),
        solved.min_soc_at,
        solved.initial_condition_sensitive,
        solved
            .burn_in
            .as_ref()
            .map_or("not needed".to_owned(), |b| {
                format!("{:.1} TWh", as_hydrogen_twh(b.requirement))
            }),
    );
    store
}

/// How much fuller the store ends the record than it began, GWh, with a
/// store too large to fill or empty and electrolysers of the Society's
/// threshold size.
fn store_gain_gwh(basis: Basis, supply_twh: f64) -> f64 {
    let (mut scenario, inputs) = society_system(basis, supply_twh, THRESHOLD_ELECTROLYSER_GW);
    let store = &mut scenario.zones[0].storage[0];
    store.energy_gwh = Energy::gigawatt_hours(2.0e7);
    store.initial_soc = Some(PerUnit::new(0.5));
    let result = run(&scenario, &inputs).unwrap();
    assert_eq!(result.total_unserved().as_gigawatt_hours(), 0.0);
    let soc = &result.stores[0].soc;
    soc[soc.len() - 1].as_gigawatt_hours() - 1.0e7
}

/// The threshold: the wind and solar supply, TWh a year, at which the
/// store ends the record as full as it began. Below it no store works.
fn threshold_twh(basis: Basis) -> f64 {
    let (mut low, mut high) = (DEMAND_TWH, 1000.0);
    assert!(store_gain_gwh(basis, low) < 0.0 && store_gain_gwh(basis, high) > 0.0);
    while high - low > 0.05 {
        let middle = 0.5 * (low + high);
        if store_gain_gwh(basis, middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    let threshold = 0.5 * (low + high);
    println!(
        "{}: threshold {threshold:.1} TWh/yr, {:.1} above demand (the Society: {THRESHOLD_TWH}, \
         {:.1} above)",
        basis.name,
        threshold - DEMAND_TWH,
        THRESHOLD_TWH - DEMAND_TWH
    );
    threshold
}

/// The three stores on the comparison the pass marks apply to.
fn shared_year_stores() -> &'static [f64; 3] {
    static STORES: OnceLock<[f64; 3]> = OnceLock::new();
    STORES.get_or_init(|| {
        CASES.map(|(_, supply, gw, _)| smallest_store_twh(SHARED_YEARS, supply, gw))
    })
}

fn assert_within_mark(case: usize) {
    let (name, supply, electrolysers, with_contingency) = CASES[case];
    let society = with_contingency / CONTINGENCY;
    let ours = shared_year_stores()[case];
    println!(
        "{name}: {supply} TWh/yr, {electrolysers} GW: Grid Sim {ours:.1}, the Society \
         {society:.1} TWh of hydrogen ({:+.0}%)",
        100.0 * (ours / society - 1.0)
    );
    assert!(
        (ours / society - 1.0).abs() <= PASS_MARK,
        "{name}: Grid Sim {ours:.1} TWh against the Society's {society:.1}"
    );
}

#[test]
fn a1_store_at_741_twh_is_within_a_fifth_of_the_societys() {
    assert_within_mark(0);
}

#[test]
fn a2_store_at_760_twh_is_within_a_fifth_of_the_societys() {
    assert_within_mark(1);
}

#[test]
fn a3_store_at_800_twh_is_within_a_fifth_of_the_societys() {
    assert_within_mark(2);
}

#[test]
fn a4_threshold_is_within_a_fifth_of_the_societys() {
    let ours = threshold_twh(SHARED_YEARS) - DEMAND_TWH;
    let society = THRESHOLD_TWH - DEMAND_TWH;
    pins::num(
        "check4.royal_society.shared_years.threshold_twh",
        ours + DEMAND_TWH,
        0.06,
    );
    assert!(
        (ours / society - 1.0).abs() <= PASS_MARK,
        "threshold: Grid Sim {ours:.1} TWh a year above demand against the Society's {society:.1}"
    );
}

/// What Grid Sim measured, pinned whether or not it is inside the mark.
#[test]
fn measured_stores_are_pinned() {
    for (case, (name, ..)) in CASES.iter().enumerate() {
        pins::num(
            &format!("check4.royal_society.shared_years.{name}_store_twh"),
            shared_year_stores()[case],
            1e-6,
        );
    }
}

/// Diagnostics: reported beside the result, and unable to rescue a miss.
#[test]
fn diagnostics_are_pinned() {
    for basis in [FORTY_YEARS, WEATHER_DEMAND] {
        for (name, supply, electrolysers, _) in CASES {
            pins::num(
                &format!("check4.royal_society.{}.{name}_store_twh", basis.name),
                smallest_store_twh(basis, supply, electrolysers),
                1e-6,
            );
        }
        pins::num(
            &format!("check4.royal_society.{}.threshold_twh", basis.name),
            threshold_twh(basis),
            0.06,
        );
    }
}
