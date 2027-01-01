//! M-12: every physical scalar in a scenario must be finite and, where
//! the quantity cannot be negative, non-negative. Table-driven: each
//! field is set to -1, NaN, +inf and -inf in an otherwise valid scenario.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use grid_core::GridError;
use grid_core::scenario::Scenario;
use grid_core::units::{Energy, PerUnit, Power};

type Setter = fn(&mut Scenario, f64);
type TextSetter = fn(&mut Scenario, &str);

fn base(rel: &str) -> Scenario {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    Scenario::load(&path).unwrap()
}

/// Fields that can be neither negative nor non-finite.
const NON_NEGATIVE: &[(&str, Setter)] = &[
    ("annual_scale", |s, v| s.zones[0].demand.annual_scale = v),
    ("fleet capacity_gw", |s, v| {
        s.zones[0].fleet[0].capacity_gw = Power::gigawatts(v);
    }),
    ("storage power_gw", |s, v| {
        s.zones[0].storage[0].power_gw = Power::gigawatts(v);
    }),
    ("storage energy_gwh", |s, v| {
        s.zones[0].storage[0].energy_gwh = Energy::gigawatt_hours(v);
    }),
    ("storage round_trip_efficiency", |s, v| {
        s.zones[0].storage[0].round_trip_efficiency = PerUnit::new(v);
    }),
    ("storage initial_soc", |s, v| {
        s.zones[0].storage[0].initial_soc = Some(PerUnit::new(v));
    }),
    ("exogenous scale", |s, v| {
        s.zones[0].exogenous_supply[0].scale = v;
    }),
    ("link capacity_gw", |s, v| {
        s.links[0].capacity_gw = Power::gigawatts(v);
    }),
    ("link availability", |s, v| {
        s.links[0].availability = PerUnit::new(v);
    }),
    ("link loss", |s, v| s.links[0].loss = PerUnit::new(v)),
];

#[test]
fn unphysical_scalars_are_rejected() {
    let good = base("scenarios/gb-2024-reference.toml");
    good.validate().unwrap();
    let mut accepted = Vec::new();
    for (field, set) in NON_NEGATIVE {
        for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut bad = good.clone();
            set(&mut bad, value);
            match bad.validate() {
                Err(GridError::InvalidScenario { .. }) => {}
                other => accepted.push(format!("{field} = {value}: {other:?}")),
            }
        }
    }
    assert!(accepted.is_empty(), "accepted: {accepted:#?}");
}

/// The constant demand adder is a signed wedge correction, so it may be
/// negative; it may not be non-finite. (Demand itself going negative is
/// caught when a run starts.)
#[test]
fn a_non_finite_demand_adder_is_rejected() {
    let good = base("scenarios/gb-2024-reference.toml");
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad = good.clone();
        bad.zones[0].demand.extra_demand_gw = Power::gigawatts(value);
        assert!(
            matches!(bad.validate(), Err(GridError::InvalidScenario { .. })),
            "extra_demand_gw = {value} accepted"
        );
    }
}

/// Zero is a legitimate value everywhere a capacity is asked for.
#[test]
fn zero_capacities_stay_legal() {
    let mut s = base("scenarios/gb-2024-reference.toml");
    s.zones[0].fleet[0].capacity_gw = Power::gigawatts(0.0);
    s.zones[0].storage[0].power_gw = Power::gigawatts(0.0);
    s.links[0].capacity_gw = Power::gigawatts(0.0);
    s.validate().unwrap();
}

/// m-02: zone ids, link names, technologies and series labels become TOML
/// keys, CSV headers and file names. A quote, comma, dot, slash or line
/// break in one corrupts the output, so it is refused at validation.
#[test]
fn labels_that_would_corrupt_an_output_file_are_rejected() {
    use grid_core::scenario::{TechId, ZoneId};
    let good = base("scenarios/gb-2024-reference.toml");
    let setters: [(&str, TextSetter); 3] = [
        ("zone id", |s, v| {
            let old = s.zones[0].id.clone();
            s.zones[0].id = ZoneId::new(v);
            for link in &mut s.links {
                if link.from == old {
                    link.from = ZoneId::new(v);
                }
                if link.to == old {
                    link.to = ZoneId::new(v);
                }
            }
        }),
        ("technology", |s, v| {
            s.zones[0].fleet[0].technology = TechId::new(v);
        }),
        ("exogenous label", |s, v| {
            s.zones[0].exogenous_supply[0].label = v.to_owned();
        }),
    ];
    let mut accepted = Vec::new();
    for (field, set) in setters {
        for bad in ["", "a,b", "a.b", "a b", "../x", "x = 1\n[evil]", "a\"b"] {
            let mut scenario = good.clone();
            set(&mut scenario, bad);
            if scenario.validate().is_ok() {
                accepted.push(format!("{field} {bad:?}"));
            }
        }
    }
    assert!(accepted.is_empty(), "accepted: {accepted:#?}");
}

/// m-01: a declared weather-year list that contradicts the horizon used
/// to be ignored. The horizon is what runs; the list must agree with it.
#[test]
fn weather_years_must_agree_with_the_horizon() {
    use grid_core::scenario::WeatherYears;
    let good = base("scenarios/gb-2024-reference.toml");
    for wrong in [
        WeatherYears::Years(vec![1066]),
        WeatherYears::Years(vec![2023, 2024]),
        WeatherYears::Years(vec![]),
        // Documented as "per the engine's adequacy metric"; no engine has one.
        WeatherYears::WorstOnRecord,
    ] {
        let mut bad = good.clone();
        bad.horizon.weather_years = wrong.clone();
        assert!(bad.validate().is_err(), "accepted {wrong:?}");
    }
    for right in [WeatherYears::Years(vec![2024]), WeatherYears::All] {
        let mut s = good.clone();
        s.horizon.weather_years = right;
        s.validate().unwrap();
    }
}

/// m-01: the constraint-cost model is parsed but no engine reads it, so
/// setting one is refused rather than silently doing nothing.
#[test]
fn an_unimplemented_constraint_cost_model_is_rejected() {
    let mut s = base("scenarios/gb-2024-reference.toml");
    s.constraints = Some(grid_core::scenario::Constraints {
        b6_cost_model: Some("scottish_wind_keyed".to_owned()),
    });
    let err = s.validate().unwrap_err().to_string();
    assert!(err.contains("b6_cost_model"), "{err}");
}

/// m-03: an availability table takes `flat` or `monthly`, not both and
/// not a misspelling. The extra key used to be dropped in silence.
#[test]
fn availability_tables_reject_unknown_and_conflicting_keys() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scenarios/gb-2024-reference.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let anchor = "[zones.fleet.availability]\n";
    assert!(text.contains(anchor), "fixture anchor moved");
    for extra in ["monthyl = [0.5]", "flat = 0.5"] {
        let bad = text.replacen(anchor, &format!("[zones.fleet.availability]\n{extra}\n"), 1);
        let err = Scenario::from_toml_str(&bad).unwrap_err().to_string();
        assert!(err.contains("flat"), "{extra}: {err}");
    }
}
