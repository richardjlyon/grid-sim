//! What an adequacy figure must state: how much is not served, for how
//! long, and under which storage rule (`storage-and-must-run-dispatch`).
//!
//! The answer depends on when stores are allowed to charge, and no
//! published source settles it. So a figure is reported under both rules:
//!
//! - **surplus only** ([`DispatchPolicyKind::RuleBased`]): stores charge
//!   from surplus wind, solar and must-run plant. The higher shortfall.
//! - **top-up** ([`DispatchPolicyKind::TopUp`]): stores also charge from
//!   spare plant. The lower shortfall, for more fuel.

use grid_core::GridError;
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::units::{Duration, Energy, Power};

use crate::dispatch::run;
use crate::inputs::RunInputs;
use crate::result::RunResult;
use crate::thresholds::{BACKUP_SEARCH_ZERO_LOSS, HALF_HOUR_SHORT};

/// Hours in an average year, leap years included.
pub(crate) const HOURS_PER_YEAR: f64 = 365.25 * 24.0;

/// The shortfall of one run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortfall {
    /// Energy not served, whole horizon.
    pub unserved: Energy,
    /// Energy not served, per average year.
    pub unserved_per_year: Energy,
    /// Time with any load unserved, per average year.
    pub time_short_per_year: Duration,
    /// The largest half-hourly shortfall.
    pub largest: Power,
}

impl Shortfall {
    /// Measure a finished run.
    #[must_use]
    pub fn of(result: &RunResult) -> Self {
        let short = result
            .unserved
            .iter()
            .filter(|p| **p > HALF_HOUR_SHORT)
            .count();
        let years = result.periods() as f64 * 0.5 / HOURS_PER_YEAR;
        let zero = Power::gigawatts(0.0);
        Self {
            unserved: result.total_unserved(),
            unserved_per_year: if years > 0.0 {
                Energy::gigawatt_hours(result.total_unserved().as_gigawatt_hours() / years)
            } else {
                Energy::gigawatt_hours(0.0)
            },
            time_short_per_year: if years > 0.0 {
                Duration::hours(short as f64 * 0.5 / years)
            } else {
                Duration::hours(0.0)
            },
            largest: result
                .unserved
                .iter()
                .fold(zero, |a, b| if *b > a { *b } else { a }),
        }
    }
}

/// One scenario's shortfall under both storage rules.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShortfallUnderBothRules {
    /// Stores charge from surplus only.
    pub surplus_only: Shortfall,
    /// Stores also charge from spare plant.
    pub top_up: Shortfall,
}

/// Run `scenario` under both storage rules, whichever it declares.
///
/// Errors: as [`run`].
pub fn shortfall_under_both_rules(
    scenario: &Scenario,
    inputs: &RunInputs,
) -> Result<ShortfallUnderBothRules, GridError> {
    let under = |policy| {
        let mut scenario = scenario.clone();
        scenario.dispatch.policy = policy;
        run(&scenario, inputs).map(|result| Shortfall::of(&result))
    };
    Ok(ShortfallUnderBothRules {
        surplus_only: under(DispatchPolicyKind::RuleBased)?,
        top_up: under(DispatchPolicyKind::TopUp)?,
    })
}

/// Adequacy figures are not quoted under `cycling` (`storage-cycling`): a
/// store emptied on a small deficit is not there for the shortage, so the
/// functions that size backup and stores refuse a scenario declaring it.
pub(crate) fn refuse_cycling(scenario: &Scenario, what: &str) -> Result<(), GridError> {
    if scenario.dispatch.policy == DispatchPolicyKind::Cycling {
        return Err(GridError::InvalidScenario {
            reason: format!(
                "{what} is an adequacy figure and is not computed under the cycling store \
                 policy: use rule_based or top_up"
            ),
        });
    }
    Ok(())
}

/// The GB reliability standard itself: at most this much time a year, on
/// average, with load unserved (`outages-and-reliability-standard`; source
/// in `data/reference/plant-availability.toml`). A run at average
/// availability is not a test of it: that run is "three hours short a year,
/// plant at average availability". The standard proper counts unit
/// breakdowns too (`reliability-with-breakdowns`, [`crate::breakdowns`]).
pub const GB_RELIABILITY_STANDARD: Duration = Duration::hours(3.0);

impl Shortfall {
    /// Whether this run, with every plant at its average availability, is
    /// three hours short a year or fewer. It is not the GB standard: that
    /// counts unit breakdowns as well (see [`crate::breakdowns`]).
    #[must_use]
    pub fn within_three_hours_at_average_availability(&self) -> bool {
        self.time_short_per_year <= GB_RELIABILITY_STANDARD
    }
}

/// How much of one technology a scenario needs, rounded up to a whole
/// gigawatt of installed capacity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityRequirement {
    /// Enough to serve every half-hour of the horizon.
    pub zero_loss: Power,
    /// Enough to be three hours short a year or fewer, every plant at its
    /// average availability. Not the GB standard, which counts breakdowns.
    pub at_three_hours_average_availability: Power,
}

/// The largest fleet [`capacity_requirement`] looks at, GW.
const LARGEST_FLEET_GW: u32 = 1000;

/// The installed capacity of `technology` the scenario needs, all else
/// unchanged, at its declared availability and under its declared storage
/// rule.
///
/// Errors: as [`run`]; [`GridError::SolveInfeasible`] if 1,000 GW is not
/// enough; [`GridError::InvalidScenario`] if the fleet has no such plant.
pub fn capacity_requirement(
    scenario: &Scenario,
    inputs: &RunInputs,
    technology: &str,
) -> Result<CapacityRequirement, GridError> {
    refuse_cycling(scenario, "a capacity requirement")?;
    let shortfall_at = |gigawatts: u32| -> Result<Shortfall, GridError> {
        let mut sized = scenario.clone();
        let mut found = false;
        for entry in sized.zones.iter_mut().flat_map(|z| &mut z.fleet) {
            if entry.technology.as_str() == technology {
                entry.capacity_gw = Power::gigawatts(f64::from(gigawatts));
                found = true;
            }
        }
        if !found {
            return Err(GridError::InvalidScenario {
                reason: format!("no {technology} in the fleet to size"),
            });
        }
        Ok(Shortfall::of(&run(&sized, inputs)?))
    };
    let smallest = |enough: &dyn Fn(&Shortfall) -> bool| -> Result<Power, GridError> {
        let (mut low, mut high) = (0, LARGEST_FLEET_GW);
        if enough(&shortfall_at(low)?) {
            return Ok(Power::gigawatts(0.0));
        }
        if !enough(&shortfall_at(high)?) {
            return Err(GridError::SolveInfeasible {
                reason: format!("{LARGEST_FLEET_GW} GW of {technology} is not enough"),
            });
        }
        while high - low > 1 {
            let middle = low.midpoint(high);
            if enough(&shortfall_at(middle)?) {
                high = middle;
            } else {
                low = middle;
            }
        }
        Ok(Power::gigawatts(f64::from(high)))
    };
    Ok(CapacityRequirement {
        zero_loss: smallest(&|s| s.unserved <= BACKUP_SEARCH_ZERO_LOSS)?,
        at_three_hours_average_availability: smallest(
            &Shortfall::within_three_hours_at_average_availability,
        )?,
    })
}
