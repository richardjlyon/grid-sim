//! The [`grid_adequacy::run_multi_lp_min_cost`] objective dispatches
//! priced plant cheapest-first (pypsa-benchmark F1: the cost-dispatch
//! LP leg for the PyPSA cross-validation).
//!
//! The fixture prices OCGT BELOW CCGT — the inverse of both the merit
//! ladder and every real 2024 price — so the test fails if the split is
//! ladder-ordered or vertex-determined instead of SRMC-ordered.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use grid_adequacy::{MultiZoneInputs, PricingInputs, RunInputs, ZoneInputs, run_multi_lp_min_cost};
use grid_core::scenario::{
    DemandSpec, Dispatch, DispatchPolicyKind, FleetEntry, Horizon, Scenario, TechId, WeatherYears,
    ZoneId, ZoneSpec,
};
use grid_core::time::UtcInstant;
use grid_core::trace::Trace;
use grid_core::units::{Power, Price};

const START: &str = "2024-01-01T00:00:00Z";

fn start() -> UtcInstant {
    UtcInstant::parse(START).unwrap()
}

fn thermal(tech: &str, capacity_gw: f64) -> FleetEntry {
    FleetEntry {
        technology: TechId::new(tech),
        capacity_gw: Power::gigawatts(capacity_gw),
        capacity_factor_scale: None,
        minimum_output: None,
        capacity_factor_trace: None,
        availability: None,
        reliability: None,
        inertia_h: None,
        synchronous: None,
        energy_budget: None,
    }
}

fn scenario(periods: usize) -> Scenario {
    Scenario {
        schema_version: 6,
        name: "synthetic-lp-min-cost".to_owned(),
        description: None,
        horizon: Horizon {
            start: START.to_owned(),
            end: start().plus_periods(periods as i64 - 1).to_string(),
            weather_years: WeatherYears::Years(vec![2024]),
        },
        zones: vec![ZoneSpec {
            pricing: None,
            id: ZoneId::new("Z"),
            demand: DemandSpec {
                base_profile: "unused-in-synthetic-runs".into(),
                column: "underlying_demand".to_owned(),
                extra_profiles: vec![],
                annual_scale: 1.0,
                extra_demand_gw: Power::gigawatts(0.0),
                heating: None,
                ev: None,
                electrolysis: None,
            },
            exogenous_supply: vec![],
            fleet: vec![thermal("ccgt", 10.0), thermal("ocgt", 10.0)],
            storage: vec![],
        }],
        links: vec![],
        dispatch: Dispatch {
            flow_signal: Default::default(),
            policy: DispatchPolicyKind::RuleBased,
        },
        constraints: None,
        solver: None,
        pricing: None,
    }
}

fn inputs(demand_gw: &[f64]) -> MultiZoneInputs {
    MultiZoneInputs {
        zones: vec![ZoneInputs {
            pricing: None,
            id: ZoneId::new("Z"),
            inputs: RunInputs {
                demand: Trace::from_parts(
                    start(),
                    demand_gw.iter().map(|&v| Power::gigawatts(v)).collect(),
                )
                .unwrap(),
                capacity_factors: BTreeMap::new(),
                exogenous: vec![],
                availability: BTreeMap::new(),
                heating: None,
                ev: None,
            },
            budgets: BTreeMap::new(),
        }],
        link_capabilities: vec![],
    }
}

fn pricing(prices: &[(&str, f64)], periods: usize) -> PricingInputs {
    PricingInputs {
        srmc: prices
            .iter()
            .map(|&(tech, p)| {
                (
                    TechId::new(tech),
                    Trace::from_parts(start(), vec![Price::pounds_per_megawatt_hour(p); periods])
                        .unwrap(),
                )
            })
            .collect(),
        ef_electric_co2: BTreeMap::new(),
        ef_electric_co2e: BTreeMap::new(),
        observed_price: None,
        price_takers: Vec::new(),
    }
}

/// Demand [10, 15] GW against ccgt 10 GW @ £100/MWh and ocgt 10 GW @
/// £20/MWh: the cheap plant must carry all it can (10 GW both periods)
/// and the dear plant only the residual (0, then 5 GW). Vertex luck or
/// ladder order would put CCGT first.
#[test]
fn min_cost_dispatches_cheapest_first() {
    let periods = 2;
    let scenario = scenario(periods);
    let inputs = inputs(&[10.0, 15.0]);
    let pricing = pricing(&[("ccgt", 100.0), ("ocgt", 20.0)], periods);

    let result = run_multi_lp_min_cost(&scenario, &inputs, &pricing).expect("solves");
    let r = &result.zones[0].result;
    let series = |tech: &str| -> Vec<f64> {
        r.thermal
            .iter()
            .find(|s| s.tech.as_str() == tech)
            .expect("series present")
            .power
            .iter()
            .map(|p| p.as_gigawatts())
            .collect()
    };

    let tol = 1e-6;
    for (t, (ocgt, ccgt)) in series("ocgt").iter().zip(series("ccgt")).enumerate() {
        let (want_ocgt, want_ccgt) = if t == 0 { (10.0, 0.0) } else { (10.0, 5.0) };
        assert!(
            (ocgt - want_ocgt).abs() < tol && (ccgt - want_ccgt).abs() < tol,
            "period {t}: ocgt {ocgt}, ccgt {ccgt} (want {want_ocgt}, {want_ccgt})"
        );
    }
    for u in &r.unserved {
        assert!(u.as_gigawatts().abs() < tol, "unserved must stay zero");
    }
}
