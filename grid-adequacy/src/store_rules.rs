//! The three store rules side by side (R3-C2).
//!
//! No store rule the engine has both cycles daily and holds energy back for a
//! shortage. `rule_based` and `top_up` never cycle: a store charges and then
//! waits. `cycling` empties stores ahead of the fuel-burning plant, so they
//! may be empty when a shortage comes. The three give different answers on
//! the same file, and none is the right one. So a run that is not the
//! recorded year shows all three, with the scenario's own rule marked.
//!
//! This adds no dispatch arithmetic: it runs the existing engine three times
//! with the store rule changed and adds up what each run gives.

use grid_core::GridError;
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::units::Energy;

use crate::dispatch::run;
use crate::inputs::{MultiZoneInputs, RunInputs};
use crate::multizone::run_multi;
use crate::result::RunResult;

/// The three rules, in the order they are shown.
pub const STORE_RULES: [DispatchPolicyKind; 3] = [
    DispatchPolicyKind::RuleBased,
    DispatchPolicyKind::TopUp,
    DispatchPolicyKind::Cycling,
];

/// What one run gives under one store rule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoreRuleFigures {
    /// The rule.
    pub rule: DispatchPolicyKind,
    /// Energy not served, whole horizon.
    pub unserved: Energy,
    /// Wind and solar thrown away, whole horizon.
    pub curtailment: Energy,
    /// What the stores delivered, whole horizon.
    pub store_output: Energy,
}

/// The three rules side by side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoreRulesSideBySide {
    /// The rule the scenario declares.
    pub own_rule: DispatchPolicyKind,
    /// One row per rule, in [`STORE_RULES`] order.
    pub rows: [StoreRuleFigures; 3],
}

fn figures_of(rule: DispatchPolicyKind, results: &[&RunResult]) -> StoreRuleFigures {
    let zero = Energy::gigawatt_hours(0.0);
    let mut figures = StoreRuleFigures {
        rule,
        unserved: zero,
        curtailment: zero,
        store_output: zero,
    };
    for result in results {
        figures.unserved = figures.unserved + result.total_unserved();
        figures.curtailment = figures.curtailment + result.total_curtailment();
        figures.store_output =
            figures.store_output + RunResult::total_energy(&result.storage_discharge());
    }
    figures
}

/// Run a single-zone scenario under the three store rules.
///
/// Errors: as [`run`].
pub fn store_rules_side_by_side(
    scenario: &Scenario,
    inputs: &RunInputs,
) -> Result<StoreRulesSideBySide, GridError> {
    let mut rows = Vec::with_capacity(3);
    for rule in STORE_RULES {
        let mut changed = scenario.clone();
        changed.dispatch.policy = rule;
        let result = run(&changed, inputs)?;
        rows.push(figures_of(rule, &[&result]));
    }
    Ok(StoreRulesSideBySide {
        own_rule: scenario.dispatch.policy,
        rows: [rows[0], rows[1], rows[2]],
    })
}

/// Run a multi-zone scenario under the three store rules. Each figure is
/// the sum over every zone of the scenario.
///
/// Errors: as [`run_multi`].
pub fn store_rules_side_by_side_multi(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
) -> Result<StoreRulesSideBySide, GridError> {
    let mut rows = Vec::with_capacity(3);
    for rule in STORE_RULES {
        let mut changed = scenario.clone();
        changed.dispatch.policy = rule;
        let result = run_multi(&changed, inputs)?;
        let zones: Vec<&RunResult> = result.zones.iter().map(|z| &z.result).collect();
        rows.push(figures_of(rule, &zones));
    }
    Ok(StoreRulesSideBySide {
        own_rule: scenario.dispatch.policy,
        rows: [rows[0], rows[1], rows[2]],
    })
}
