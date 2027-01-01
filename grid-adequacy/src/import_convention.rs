//! Import-convention bracketing for capacity sweeps (Package B,
//! ratified 2026-07-03) — tier 1 of the frozen-imports-under-sweep
//! deviation (memory/project-state.md): three EXOGENOUS-TRACE
//! transformations that bracket what interconnector behaviour could do
//! at swept capacities far from the 2024 anchor, without any change to
//! the dispatch engine. The endogenous alternative (pricing on the
//! multi-zone engine) is tier 2, at Q10/Q2 revision time.
//!
//! # The three conventions, in prose (D4 precedent: the contestable
//! # rules live in the code)
//!
//! - **FROZEN** — the identity. The imports-flagged exogenous series
//!   stay at their observed values at every swept capacity (the
//!   pre-Package-B behaviour, and the sweep default). Physically wrong
//!   away from the anchor in both directions; kept as the continuity
//!   convention.
//! - **ZERO-IN-SURPLUS** — every imports-flagged series is set to 0 in
//!   *pre-import surplus periods* (defined below), unchanged
//!   elsewhere. This models a counterparty that neither supplies GB
//!   nor absorbs GB surplus when GB is already oversupplied. Note the
//!   documented edge: in surplus periods where the frozen trace
//!   already *exports* (negative values — observed 2024 behaviour in
//!   windy periods), the value is SET TO 0, not clamped — the
//!   convention is "no exchange in surplus", not "no imports in
//!   surplus".
//! - **EXPORT-IN-SURPLUS** — the aggregate imports-flagged supply is
//!   set to `−min(export_capacity, surplus magnitude)` in pre-import
//!   surplus periods, unchanged elsewhere. The `min()` is deliberate
//!   and load-bearing: GB exports **its own pre-import surplus** up to
//!   interconnector capability; exports must never force thermal
//!   dispatch to serve foreign demand (which lies outside this
//!   single-zone model). With the cap, the post-import balance in a
//!   surplus period stays ≥ 0, so the transformation can never create
//!   a deficit the engine would meet with gas.
//!
//! # Pre-import surplus: the pinned definition
//!
//! Derived from the dispatch engine's own must-take convention
//! (`crate::dispatch`, rule 1: `must_take(t) = Σ renewables
//! capacity × cf(t) + Σ exogenous(t)`, surplus iff strictly positive
//! excess over demand):
//!
//! ```text
//! domestic(t) = Σ_fleet-entries-with-CF-trace  capacity_gw × cf(t)
//!             + Σ_fleet-entries-with-minimum-output  minimum(t)
//!             + Σ_exogenous with imports=false  trace(t)
//! s(t)        = domestic(t) − demand(t)
//! surplus period ⇔ s(t) > 0 (strict, matching dispatch's `net > 0`)
//! ```
//!
//! `domestic` is the must-take sum MINUS the imports-flagged series —
//! i.e. what GB supplies before any interconnector exchange, at the
//! swept capacity (the caller passes the swept scenario, so the mask
//! moves with the swept wind capacity, as it must). Boundary periods
//! (`s(t) = 0` exactly) are NOT surplus periods: the export target
//! would be −min(cap, 0) = 0 anyway, but ZERO-IN-SURPLUS would zero a
//! nonzero import there, so the strict inequality is the pinned
//! choice.
//!
//! **Storage subtlety, stated out loud:** the mask is **pre-storage by
//! construction** — it is a trace-level computation made before
//! dispatch runs, so storage charging (which absorbs post-import
//! surplus inside the engine, D4 rule 2) does not and cannot shrink
//! the mask. A store that would have absorbed the surplus still sees
//! it; only the import side changes.
//!
//! # Aggregation over several imports-flagged series
//!
//! The conventions are defined on the AGGREGATE net-import supply.
//! When a scenario flags several series (none in the repo today — the
//! reference scenario carries exactly one), the aggregate target lands
//! on the first flagged series and the others are zeroed in surplus
//! periods; all are unchanged elsewhere. Documented choice, not
//! physics: the aggregate is what dispatch sees.
//!
//! # Export capability from the scenario's links
//!
//! [`link_export_capability`] sums `capacity_gw × availability` over
//! every `[[links]]` entry touching the scenario's single zone (either
//! endpoint) — the same derating the Stage 5 flow rule applies every
//! period. For the 2024 reference scenario: 9.8 GW nameplate ex-
//! Greenlink (availability 0 for the 2024 validation year) × 0.95 =
//! **9.31 GW**. `None` when the scenario declares no links touching
//! the zone: the caller (CLI) must then require an explicit parameter
//! — no silent default.

use std::collections::BTreeMap;

use grid_core::GridError;
use grid_core::scenario::{Scenario, ZoneSpec};
use grid_core::trace::Trace;
use grid_core::units::{Energy, Power};

use crate::dispatch::run;
use crate::inputs::{ExogenousSupply, MultiZoneInputs, RunInputs, ZoneInputs, single_zone};
use crate::multizone::run_multi;

/// One of the three bracketing import conventions (module docs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImportConvention {
    /// Identity: imports stay at their observed trace values.
    Frozen,
    /// Imports set to zero in pre-import surplus periods.
    ZeroInSurplus,
    /// Imports set to `−min(export_capacity, surplus magnitude)` in
    /// pre-import surplus periods.
    ExportInSurplus {
        /// Total export capability (GW) capping the surplus export.
        export_capacity: Power,
    },
}

impl ImportConvention {
    /// Output/label token for CSV columns and chart legends.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Frozen => "frozen",
            Self::ZeroInSurplus => "zero-in-surplus",
            Self::ExportInSurplus { .. } => "export-in-surplus",
        }
    }
}

/// Apply an import convention to loaded run inputs, returning the
/// transformed inputs (the originals are untouched; FROZEN returns a
/// bit-identical clone). The scenario provides the fleet capacities the
/// mask needs — pass the SWEPT scenario variant so the mask moves with
/// the swept capacity. Full definitions in the module docs.
///
/// Errors with [`GridError::InvalidRunInputs`] when a weather-driven
/// fleet entry has no loaded CF trace or a trace disagrees with the
/// demand trace on period count (the same alignment dispatch enforces).
pub fn apply_import_convention(
    scenario: &Scenario,
    inputs: &RunInputs,
    convention: &ImportConvention,
) -> Result<RunInputs, GridError> {
    if *convention == ImportConvention::Frozen {
        return Ok(inputs.clone());
    }
    let surplus = surplus_before_trade(single_zone(scenario)?, inputs)?;
    let zero = Power::gigawatts(0.0);
    rewrite_imports(inputs, &|t| {
        if surplus[t] <= zero {
            return None;
        }
        Some(match convention {
            // The deliberate min(): export GB's own surplus only, up to
            // capability — never force thermal dispatch.
            ImportConvention::ExportInSurplus { export_capacity } => {
                if surplus[t] < *export_capacity {
                    -surplus[t]
                } else {
                    -*export_capacity
                }
            }
            _ => zero,
        })
    })
}

/// `s(t)` of the module docs: the zone's must-take supply before any trade,
/// less its demand.
fn surplus_before_trade(zone: &ZoneSpec, inputs: &RunInputs) -> Result<Vec<Power>, GridError> {
    let periods = inputs.demand.len();
    let zero = Power::gigawatts(0.0);

    // domestic(t) = weather-driven potential at the swept capacities
    // + minimum plant output + non-import exogenous must-take (module docs).
    let mut domestic = vec![zero; periods];
    for entry in &zone.fleet {
        if entry.capacity_factor_trace.is_none() {
            continue;
        }
        let cf = inputs
            .capacity_factors
            .get(&entry.technology)
            .ok_or_else(|| GridError::InvalidRunInputs {
                reason: format!(
                    "import convention: no capacity-factor trace loaded for weather-driven \
                     technology {}",
                    entry.technology
                ),
            })?;
        if cf.len() != periods {
            return Err(GridError::InvalidRunInputs {
                reason: format!(
                    "import convention: CF trace for {} has {} periods; demand has {periods}",
                    entry.technology,
                    cf.len()
                ),
            });
        }
        for (acc, &factor) in domestic.iter_mut().zip(cf.values()) {
            *acc = *acc + entry.capacity_gw * factor;
        }
    }
    for entry in &zone.fleet {
        let Some(minimum) = entry.minimum_output else {
            continue;
        };
        let floor = entry.capacity_gw * minimum;
        let model = inputs.availability.get(&entry.technology);
        for (t, acc) in domestic.iter_mut().enumerate() {
            let instant = inputs.demand.start().plus_periods(t as i64);
            *acc = *acc + model.map_or(floor, |m| floor * m.factor_at(instant));
        }
    }
    for supply in &inputs.exogenous {
        if supply.imports {
            continue;
        }
        if supply.trace.len() != periods {
            return Err(GridError::InvalidRunInputs {
                reason: format!(
                    "import convention: exogenous series {:?} has {} periods; demand has \
                     {periods}",
                    supply.label,
                    supply.trace.len()
                ),
            });
        }
        for (acc, &p) in domestic.iter_mut().zip(supply.trace.values()) {
            *acc = *acc + p;
        }
    }

    Ok(domestic
        .iter()
        .zip(inputs.demand.values())
        .map(|(&supply, &demand)| supply - demand)
        .collect())
}

/// The same inputs with the aggregate imports series set to `target(t)`
/// wherever that is `Some` (strict surplus periods, module docs).
fn rewrite_imports(
    inputs: &RunInputs,
    target: &dyn Fn(usize) -> Option<Power>,
) -> Result<RunInputs, GridError> {
    let periods = inputs.demand.len();
    let zero = Power::gigawatts(0.0);

    // Rebuild the imports-flagged series: the aggregate target lands on
    // the FIRST flagged series, later flagged series are zeroed in mask
    // periods (module docs); non-import series are untouched.
    let mut first_import_seen = false;
    let mut exogenous = Vec::with_capacity(inputs.exogenous.len());
    for supply in &inputs.exogenous {
        if !supply.imports {
            exogenous.push(supply.clone());
            continue;
        }
        if supply.trace.len() != periods {
            return Err(GridError::InvalidRunInputs {
                reason: format!(
                    "import convention: imports series {:?} has {} periods; demand has \
                     {periods}",
                    supply.label,
                    supply.trace.len()
                ),
            });
        }
        let carries_aggregate = !first_import_seen;
        first_import_seen = true;
        let values: Vec<Power> = supply
            .trace
            .values()
            .iter()
            .enumerate()
            .map(|(t, &frozen)| match target(t) {
                None => frozen,
                Some(aggregate) => {
                    if carries_aggregate {
                        aggregate
                    } else {
                        zero
                    }
                }
            })
            .collect();
        exogenous.push(ExogenousSupply {
            label: supply.label.clone(),
            imports: supply.imports,
            reliability: supply.reliability,
            trace: Trace::from_parts(supply.trace.start(), values)?,
        });
    }

    Ok(RunInputs {
        demand: inputs.demand.clone(),
        capacity_factors: inputs.capacity_factors.clone(),
        exogenous,
        availability: inputs.availability.clone(),
        // The overlays ride along unchanged: the convention rewrites
        // exogenous imports only, never demand (heating and vehicles
        // included).
        heating: inputs.heating.clone(),
        ev: inputs.ev.clone(),
    })
}

/// The multi-zone form of [`apply_import_convention`]. The surplus is
/// Britain's, summed over the zones, because what stops a cable importing is
/// that the country has too much, not that its landing point does.
///
/// Under export-in-surplus each zone sends its share of the surplus, up to
/// the largest flow in its own trade series. With the wires full, England may
/// then burn gas to export: that end of the range is the LOWEST curtailment
/// trade could give, not a forecast.
pub fn apply_import_rule_multi(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    rule: ImportRule,
) -> Result<MultiZoneInputs, GridError> {
    if rule == ImportRule::Frozen {
        return Ok(inputs.clone());
    }
    let zero = Power::gigawatts(0.0);
    let mut surplus: Vec<Power> = Vec::new();
    for (zone, zone_inputs) in scenario.zones.iter().zip(&inputs.zones) {
        let own = surplus_before_trade(zone, &zone_inputs.inputs)?;
        surplus.resize(own.len().max(surplus.len()), zero);
        for (total, s) in surplus.iter_mut().zip(own) {
            *total = *total + s;
        }
    }
    let capacity = largest_trade(inputs);
    let mut out = inputs.clone();
    for (zone, &own) in out.zones.iter_mut().zip(&capacity.by_zone) {
        zone.inputs = rewrite_imports(&zone.inputs, &|t| {
            if surplus[t] <= zero {
                None
            } else if rule == ImportRule::StopInSurplus || surplus[t] >= capacity.total {
                Some(if rule == ImportRule::StopInSurplus {
                    zero
                } else {
                    -own
                })
            } else {
                Some(-(own * (surplus[t].as_gigawatts() / capacity.total.as_gigawatts())))
            }
        })?;
    }
    Ok(out)
}

/// The three import rules, without a capacity: multi-zone runs take it from
/// the trade series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportRule {
    /// Trade as the scenario gives it.
    Frozen,
    /// No trade while Britain has too much.
    StopInSurplus,
    /// Britain exports its surplus.
    ExportInSurplus,
}

struct LargestTrade {
    by_zone: Vec<Power>,
    total: Power,
}

/// The largest flow, either way, in each zone's trade series.
fn largest_trade(inputs: &MultiZoneInputs) -> LargestTrade {
    let zero = Power::gigawatts(0.0);
    let by_zone: Vec<Power> = inputs
        .zones
        .iter()
        .map(|zone| {
            let series: Vec<_> = zone.inputs.exogenous.iter().filter(|s| s.imports).collect();
            (0..zone.inputs.demand.len())
                .map(|t| {
                    let net = series
                        .iter()
                        .filter_map(|s| s.trace.values().get(t))
                        .fold(zero, |acc, &p| acc + p);
                    if net < zero { -net } else { net }
                })
                .fold(zero, |a, b| if b > a { b } else { a })
        })
        .collect();
    let total = by_zone.iter().fold(zero, |acc, &p| acc + p);
    LargestTrade { by_zone, total }
}

/// A run's curtailment under all three import conventions: quote them
/// together, never one alone (`import-convention-disclosure`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurtailmentByImportRule {
    /// Trade as the scenario gives it.
    pub frozen: Energy,
    /// No trade while Britain has too much.
    pub stop_in_surplus: Energy,
    /// The surplus is exported, up to `export_capacity`.
    pub export_in_surplus: Energy,
    /// The scenario's own links, or else the largest flow in its trade series.
    pub export_capacity: Power,
}

/// [`CurtailmentByImportRule`] for a single-zone scenario; `None` if it has no
/// trade series, and so nothing to vary.
pub fn curtailment_by_import_rule(
    scenario: &Scenario,
    inputs: &RunInputs,
) -> Result<Option<CurtailmentByImportRule>, GridError> {
    if !inputs.exogenous.iter().any(|s| s.imports) {
        return Ok(None);
    }
    let zone = single_zone(scenario)?;
    let export_capacity = match link_export_capability(scenario)? {
        Some(links) => links,
        None => {
            largest_trade(&MultiZoneInputs {
                zones: vec![ZoneInputs {
                    id: zone.id.clone(),
                    inputs: inputs.clone(),
                    budgets: BTreeMap::new(),
                    pricing: None,
                }],
                link_capabilities: vec![],
            })
            .total
        }
    };
    let under = |convention: ImportConvention| -> Result<Energy, GridError> {
        let inputs = apply_import_convention(scenario, inputs, &convention)?;
        Ok(run(scenario, &inputs)?.total_curtailment())
    };
    Ok(Some(CurtailmentByImportRule {
        frozen: under(ImportConvention::Frozen)?,
        stop_in_surplus: under(ImportConvention::ZeroInSurplus)?,
        export_in_surplus: under(ImportConvention::ExportInSurplus { export_capacity })?,
        export_capacity,
    }))
}

/// [`CurtailmentByImportRule`] for a multi-zone scenario, summed over zones.
pub fn curtailment_by_import_rule_multi(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
) -> Result<Option<CurtailmentByImportRule>, GridError> {
    let traded = |z: &ZoneInputs| z.inputs.exogenous.iter().any(|s| s.imports);
    if !inputs.zones.iter().any(traded) {
        return Ok(None);
    }
    let under = |rule: ImportRule| -> Result<Energy, GridError> {
        let result = run_multi(scenario, &apply_import_rule_multi(scenario, inputs, rule)?)?;
        Ok(result
            .zones
            .iter()
            .map(|z| z.result.total_curtailment())
            .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e))
    };
    Ok(Some(CurtailmentByImportRule {
        frozen: under(ImportRule::Frozen)?,
        stop_in_surplus: under(ImportRule::StopInSurplus)?,
        export_in_surplus: under(ImportRule::ExportInSurplus)?,
        export_capacity: largest_trade(inputs).total,
    }))
}

/// Total link export capability of the scenario's single zone:
/// `Σ capacity_gw × availability` over links with either endpoint in
/// the zone (module docs). `Ok(None)` when no link touches the zone —
/// the caller must then require an explicit capability (no silent
/// default).
pub fn link_export_capability(scenario: &Scenario) -> Result<Option<Power>, GridError> {
    let zone = single_zone(scenario)?;
    let mut total = Power::gigawatts(0.0);
    let mut any = false;
    for link in &scenario.links {
        if link.from != zone.id && link.to != zone.id {
            continue;
        }
        any = true;
        total = total + link.capacity_gw * link.availability;
    }
    Ok(any.then_some(total))
}
