//! Physical sanity checks on what goes into a run and what comes out.
//!
//! The engine's own guards are comparisons (`x > tolerance`), and every
//! comparison with a NaN is false, so a non-finite input used to pass
//! straight through them (M-12). The check belongs at the door: once a
//! run starts, every series it reads is finite and every series that
//! cannot be negative is not.

use grid_core::GridError;
use grid_core::scenario::{StorageSpec, ZoneSpec};
use grid_core::trace::Trace;
use grid_core::units::{Duration, Power};

use crate::inputs::RunInputs;
use crate::result::RunResult;

/// Refuse run inputs no physical system could present: non-finite or
/// negative demand, a capacity factor outside `[0, 1]`, or a non-finite
/// exogenous supply (which is signed: exports and pumping are negative).
/// One exception, by construction rather than by flag: in a zone with no
/// generating fleet, the "demand" series is all the engine has, and the
/// storage attribution ([`crate::attribution`]) replays a *residual*
/// (demand minus renewables) through it. That series
/// is signed, so only finiteness is required there.
pub fn check_run_inputs(spec: &ZoneSpec, inputs: &RunInputs) -> Result<(), GridError> {
    let zone = &spec.id;
    let refuse = |what: String, trace_index: usize, value: f64, rule: &str| {
        Err(GridError::InvalidRunInputs {
            reason: format!("zone {zone}: {what} is {value} at period {trace_index}; {rule}"),
        })
    };
    let residual_replay = spec.fleet.is_empty();
    let (demand_ok, rule): (fn(f64) -> bool, &str) = if residual_replay {
        (f64::is_finite, "a residual-load replay must be finite")
    } else {
        (
            |gw| gw.is_finite() && gw >= 0.0,
            "demand must be finite and non-negative",
        )
    };
    if let Some((index, value)) = first_bad(&inputs.demand, demand_ok) {
        return refuse("demand (GW)".to_owned(), index, value, rule);
    }
    for (tech, trace) in &inputs.capacity_factors {
        let bad = trace
            .values()
            .iter()
            .position(|cf| !(0.0..=1.0).contains(&cf.value()));
        if let Some(index) = bad {
            return refuse(
                format!("the capacity factor of {tech}"),
                index,
                trace.values()[index].value(),
                "a capacity factor must lie in [0, 1]",
            );
        }
    }
    for supply in &inputs.exogenous {
        if let Some((index, value)) = first_bad(&supply.trace, f64::is_finite) {
            return refuse(
                format!("exogenous supply {:?} (GW)", supply.label),
                index,
                value,
                "exogenous supply must be finite",
            );
        }
    }
    Ok(())
}

/// The first period whose value in GW fails `ok`, with that value.
fn first_bad(trace: &Trace<Power>, ok: fn(f64) -> bool) -> Option<(usize, f64)> {
    trace
        .values()
        .iter()
        .map(|p| p.as_gigawatts())
        .enumerate()
        .find(|&(_, gw)| !ok(gw))
}

/// Check a finished zone result against what any physical system must
/// satisfy, in every half-hour:
///
/// - energy balances: supply + discharge + unserved = demand + charge +
///   curtailment;
/// - demand, generation, charge, discharge, curtailment and unserved
///   energy are finite and not negative (exogenous supply is signed, so
///   only finite), and no technology exceeds its installed capacity;
/// - each store's state of charge stays within its size and is the
///   previous one plus what its charging and discharging account for.
///
/// Both rule-based engines call this on every run before returning it.
///
/// # Errors
///
/// [`GridError::InvalidDispatchDecision`] naming the zone, the series,
/// the period and the value.
pub fn check_run_result(spec: &ZoneSpec, result: &RunResult) -> Result<(), GridError> {
    let zone = &spec.id;
    let fail = |reason: String| {
        Err(GridError::InvalidDispatchDecision {
            reason: format!("zone {zone}: {reason}"),
        })
    };
    let periods = result.demand.len();
    let residual_replay = spec.fleet.is_empty();
    let signed = |gw: f64| gw.is_finite();
    let unsigned = |gw: f64| gw.is_finite() && gw >= -TOLERANCE;

    // One entry per series: its name, values, and rule.
    let mut series: Vec<(String, &[Power], f64, bool)> = vec![
        (
            "demand".to_owned(),
            &result.demand,
            f64::INFINITY,
            residual_replay,
        ),
        (
            "curtailment".to_owned(),
            &result.curtailment,
            f64::INFINITY,
            false,
        ),
        (
            "unserved".to_owned(),
            &result.unserved,
            f64::INFINITY,
            false,
        ),
    ];
    for tech in result.renewables.iter().chain(&result.thermal) {
        let installed: f64 = spec
            .fleet
            .iter()
            .filter(|entry| entry.technology == tech.tech)
            .map(|entry| entry.capacity_gw.as_gigawatts())
            .sum();
        series.push((tech.tech.to_string(), &tech.power, installed, false));
    }
    for supply in &result.exogenous {
        series.push((supply.label.clone(), &supply.power, f64::INFINITY, true));
    }
    for store in &result.stores {
        series.push((
            format!("{} charge", store.label),
            &store.charge,
            f64::INFINITY,
            false,
        ));
        series.push((
            format!("{} discharge", store.label),
            &store.discharge,
            f64::INFINITY,
            false,
        ));
        if store.soc.len() != periods {
            return fail(format!("{} state of charge has gaps", store.label));
        }
    }
    for (name, values, limit, may_be_negative) in &series {
        if values.len() != periods {
            return fail(format!(
                "{name} has {} periods, demand has {periods}",
                values.len()
            ));
        }
        let bad = values.iter().map(|p| p.as_gigawatts()).position(|gw| {
            let sign_ok = if *may_be_negative {
                signed(gw)
            } else {
                unsigned(gw)
            };
            !sign_ok || gw > limit + TOLERANCE * limit.max(1.0)
        });
        if let Some(t) = bad {
            return fail(format!(
                "{name} is {} GW at period {t} (installed capacity, where one applies: {limit} GW)",
                values[t].as_gigawatts()
            ));
        }
    }

    let at = |values: &[Power], t: usize| values[t].as_gigawatts();
    for t in 0..periods {
        let supply: f64 = result
            .renewables
            .iter()
            .chain(&result.thermal)
            .map(|s| at(&s.power, t))
            .chain(result.exogenous.iter().map(|s| at(&s.power, t)))
            .chain(result.stores.iter().map(|s| at(&s.discharge, t)))
            .sum::<f64>()
            + at(&result.unserved, t);
        let load = at(&result.demand, t)
            + result.stores.iter().map(|s| at(&s.charge, t)).sum::<f64>()
            + at(&result.curtailment, t);
        if (supply - load).abs() > TOLERANCE * load.abs().max(1.0) {
            return fail(format!(
                "the energy balance is out at period {t}: {supply} GW in, {load} GW out"
            ));
        }
    }

    // Results list stores in dispatch order.
    let mut specs: Vec<&StorageSpec> = spec.storage.iter().collect();
    specs.sort_by_key(|s| s.dispatch_order);
    for (store, spec) in result.stores.iter().zip(specs) {
        let size = spec.energy_gwh.as_gigawatt_hours();
        let leg = spec.round_trip_efficiency.value().sqrt();
        let hours = Duration::half_hour().as_hours();
        let slack = TOLERANCE * size.max(1.0);
        let mut previous = size * spec.initial_soc.map_or(1.0, |soc| soc.value());
        for (t, soc) in store.soc.iter().enumerate() {
            let soc = soc.as_gigawatt_hours();
            let (charge, discharge) = (at(&store.charge, t), at(&store.discharge, t));
            let expected = previous + (charge * leg - discharge / leg) * hours;
            if !(-slack..=size + slack).contains(&soc) || (soc - expected).abs() > slack {
                return fail(format!(
                    "{} state of charge is {soc} GWh at period {t}; its size is {size} GWh and \
                     its charging accounts for {expected} GWh",
                    store.label
                ));
            }
            previous = soc;
        }
    }
    Ok(())
}

/// Relative slack for accumulated rounding, per GW or GWh.
const TOLERANCE: f64 = 1e-6;
