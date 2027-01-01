//! The reliability measure with unit breakdowns (`reliability-with-breakdowns`).
//!
//! The model's old test of a fleet ran the forty weather years once with
//! every plant at its average availability. The real standard also counts
//! breakdowns: units fail at random, so some winter evenings have more
//! plant out than the average and some fewer. This module counts them with
//! arithmetic and no random numbers.
//!
//! - **Units** ([`units_of`]): a fleet of C GW in units of s GW is as many
//!   whole units of s as fit, plus one smaller unit for what is left over.
//!   Each unit is there or not; the chance it is there is its availability.
//! - **The table** ([`AvailabilityTable`]): the chance that exactly so many
//!   megawatts are there, on a lattice of whole megawatts, built by adding
//!   one unit at a time. It is not trimmed.

use grid_core::GridError;
use grid_core::units::{PerUnit, Power};

/// One unit of plant: there with probability `availability`, otherwise gone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unit {
    /// Its size.
    pub size: Power,
    /// The chance it is there.
    pub availability: PerUnit,
}

/// A power as whole megawatts, or an error naming `what`.
fn whole_megawatts(power: Power, what: &str) -> Result<u64, GridError> {
    let mw = power.as_gigawatts() * 1000.0;
    let rounded = mw.round();
    if !mw.is_finite() || mw < 0.0 || (mw - rounded).abs() > 1e-6 {
        return Err(GridError::InvalidScenario {
            reason: format!(
                "{what} of {} GW is not a whole number of megawatts: the table of available \
                 capacity is built on whole megawatts",
                power.as_gigawatts()
            ),
        });
    }
    // A checked, finite, non-negative whole number.
    Ok(rounded as u64)
}

fn check_availability(availability: PerUnit) -> Result<(), GridError> {
    let value = availability.value();
    if value.is_nan() || !(0.0..=1.0).contains(&value) {
        return Err(GridError::InvalidScenario {
            reason: format!("a unit availability of {value} is outside 0 to 1"),
        });
    }
    Ok(())
}

/// The units of a fleet of `capacity`: as many whole units of `unit_size`
/// as fit, and one smaller unit for what is left over.
///
/// Errors: [`GridError::InvalidScenario`] for a size or capacity that is not
/// a whole number of megawatts, a size of zero, or an availability outside
/// 0 to 1.
pub fn units_of(
    capacity: Power,
    unit_size: Power,
    availability: PerUnit,
) -> Result<Vec<Unit>, GridError> {
    check_availability(availability)?;
    let capacity_mw = whole_megawatts(capacity, "a fleet capacity")?;
    let size_mw = whole_megawatts(unit_size, "a unit size")?;
    if size_mw == 0 {
        return Err(GridError::InvalidScenario {
            reason: "a unit size of zero cannot be counted".to_owned(),
        });
    }
    let whole = capacity_mw / size_mw;
    let rest = capacity_mw % size_mw;
    let unit = |mw: u64| Unit {
        size: Power::megawatts(mw as f64),
        availability,
    };
    let mut units: Vec<Unit> = (0..whole).map(|_| unit(size_mw)).collect();
    if rest > 0 {
        units.push(unit(rest));
    }
    Ok(units)
}

/// A sum that does not drift with its order of magnitude (Neumaier's
/// compensated sum). Deterministic: it adds in the order given.
pub(crate) fn stable_sum(values: impl Iterator<Item = f64>) -> f64 {
    let (mut sum, mut compensation) = (0.0_f64, 0.0_f64);
    for value in values {
        let next = sum + value;
        compensation += if sum.abs() >= value.abs() {
            (sum - next) + value
        } else {
            (value - next) + sum
        };
        sum = next;
    }
    sum + compensation
}

/// The chance that exactly so many megawatts are there, for a whole fleet.
#[derive(Debug, Clone, PartialEq)]
pub struct AvailabilityTable {
    /// `chance[mw]` is the chance that exactly `mw` megawatts are there.
    chance: Vec<f64>,
}

impl AvailabilityTable {
    /// Combine the units one at a time, on a lattice of whole megawatts.
    /// Units fail independently of each other. No state is dropped.
    ///
    /// Errors: [`GridError::InvalidScenario`] for a size that is not a whole
    /// number of megawatts or an availability outside 0 to 1.
    pub fn from_units(units: &[Unit]) -> Result<Self, GridError> {
        let mut chance: Vec<f64> = vec![1.0];
        for unit in units {
            check_availability(unit.availability)?;
            let size = whole_megawatts(unit.size, "a unit size")? as usize;
            if size == 0 {
                continue;
            }
            let there = unit.availability.value();
            let gone = 1.0 - there;
            let old_len = chance.len();
            chance.resize(old_len + size, 0.0);
            // Downwards, so that each state reads the old values below it.
            for state in (0..chance.len()).rev() {
                let stays = if state < old_len { chance[state] } else { 0.0 };
                let arrives = if state >= size && state - size < old_len {
                    chance[state - size]
                } else {
                    0.0
                };
                chance[state] = stays * gone + arrives * there;
            }
        }
        Ok(Self { chance })
    }

    /// The full nameplate of the fleet: the largest state.
    #[must_use]
    pub fn nameplate(&self) -> Power {
        Power::megawatts((self.chance.len() - 1) as f64)
    }

    /// The chance of all states together: 1.
    #[must_use]
    pub fn total_chance(&self) -> PerUnit {
        PerUnit::new(stable_sum(self.chance.iter().copied()))
    }

    /// The average capacity available.
    #[must_use]
    pub fn mean(&self) -> Power {
        let mw = stable_sum(self.chance.iter().enumerate().map(|(s, c)| c * s as f64));
        Power::megawatts(mw)
    }

    /// The spread of the capacity available.
    #[must_use]
    pub fn standard_deviation(&self) -> Power {
        let mean = self.mean().as_gigawatts() * 1000.0;
        let variance = stable_sum(self.chance.iter().enumerate().map(|(s, c)| {
            let d = s as f64 - mean;
            c * d * d
        }));
        Power::megawatts(variance.max(0.0).sqrt())
    }

    /// Every whole-megawatt state from none to all, with its chance, lowest
    /// first.
    pub fn states(&self) -> impl Iterator<Item = (Power, PerUnit)> + '_ {
        self.chance
            .iter()
            .enumerate()
            .map(|(mw, c)| (Power::megawatts(mw as f64), PerUnit::new(*c)))
    }

    /// The chance of each whole-megawatt state, lowest first, for the
    /// crate's own arithmetic.
    pub(crate) fn chances(&self) -> &[f64] {
        &self.chance
    }
}

use grid_core::scenario::{Scenario, TechId};

use crate::availability::AvailabilityModel;
use crate::dispatch::run;
use crate::inputs::{RunInputs, single_zone};
use crate::shortfall::{Shortfall, refuse_cycling};

/// One dispatchable technology of the fleet as the scenario declares it.
#[derive(Debug, Clone, PartialEq)]
pub struct Dispatchable {
    /// The technology.
    pub technology: TechId,
    /// Its nameplate.
    pub capacity: Power,
    /// The availability the scenario declares for it (1 if none).
    pub availability: PerUnit,
    /// Its minimum output as a share of available capacity.
    minimum_output: PerUnit,
}

/// The weather run with all dispatchable plant taken as one pool of exactly
/// `a` GW at availability 1 (`reliability-with-breakdowns`, method point 3).
///
/// Everything else is as [`run`] does it: must-take supply, cables with a
/// `stress_factor`, electrolysis, stores under the scenario's store rule,
/// and the demand as given in the inputs.
///
/// **How the pool is built.** The scenario's fleet is rewritten and the
/// ordinary [`run`] is called on it, so nothing about dispatch is copied.
/// Every dispatchable technology gets availability 1. A technology with a
/// minimum output (nuclear) is held at its average: it becomes a plant of
/// `capacity × availability` with the same minimum, so its floor is the
/// floor it has at average availability, and it takes its share of the pool
/// below the floor. The rest of the pool is the other technologies, scaled
/// in proportion to their nameplates to make up `a`. Only the total matters
/// to the shortfall; the order of the merit stack decides only which plant
/// is credited with the energy.
#[derive(Debug)]
pub struct PooledCase {
    scenario: Scenario,
    inputs: RunInputs,
    dispatchable: Vec<Dispatchable>,
}

impl PooledCase {
    /// Prepare the pooled run of a scenario at its inputs.
    ///
    /// Errors: [`GridError::InvalidScenario`] for the `cycling` store
    /// policy (as [`refuse_cycling`]) and for a scenario with several zones;
    /// [`GridError::UnsupportedFeature`] for a monthly availability on a
    /// dispatchable technology.
    pub fn new(scenario: &Scenario, inputs: &RunInputs) -> Result<Self, GridError> {
        refuse_cycling(scenario, "the reliability measure with breakdowns")?;
        let zone = single_zone(scenario)?;
        let mut dispatchable = Vec::new();
        let mut pooled_inputs = inputs.clone();
        for entry in zone
            .fleet
            .iter()
            .filter(|e| e.capacity_factor_trace.is_none())
        {
            let availability = match inputs.availability.get(&entry.technology) {
                None => PerUnit::new(1.0),
                Some(model) => {
                    model
                        .flat_factor()
                        .ok_or_else(|| GridError::UnsupportedFeature {
                            feature: format!(
                                "a monthly availability on {} in the reliability measure with \
                         breakdowns (one table of available capacity covers the whole year)",
                                entry.technology
                            ),
                        })?
                }
            };
            pooled_inputs.availability.insert(
                entry.technology.clone(),
                AvailabilityModel::flat(PerUnit::new(1.0))?,
            );
            dispatchable.push(Dispatchable {
                technology: entry.technology.clone(),
                capacity: entry.capacity_gw,
                availability,
                minimum_output: entry.minimum_output.unwrap_or(PerUnit::new(0.0)),
            });
        }
        Ok(Self {
            scenario: scenario.clone(),
            inputs: pooled_inputs,
            dispatchable,
        })
    }

    /// The dispatchable technologies as the scenario declares them.
    #[must_use]
    pub fn dispatchable(&self) -> &[Dispatchable] {
        &self.dispatchable
    }

    /// The nameplate of all dispatchable plant together.
    #[must_use]
    pub fn nameplate(&self) -> Power {
        Power::gigawatts(
            self.dispatchable
                .iter()
                .map(|d| d.capacity.as_gigawatts())
                .sum(),
        )
    }

    /// The scenario with the pool of `available` GW written into its fleet.
    fn scenario_at(&self, available: Power) -> Result<Scenario, GridError> {
        // Plant held at its average: it has a floor.
        let held = |d: &Dispatchable| d.minimum_output.value() > 0.0;
        let average = |d: &Dispatchable| d.capacity.as_gigawatts() * d.availability.value();
        let held_total: f64 = self
            .dispatchable
            .iter()
            .filter(|d| held(d))
            .map(average)
            .sum();
        let free_total: f64 = self
            .dispatchable
            .iter()
            .filter(|d| !held(d))
            .map(|d| d.capacity.as_gigawatts())
            .sum();
        let a = available.as_gigawatts().max(0.0);
        let spare = a - held_total;
        let (held_scale, free_scale) = if spare < 0.0 {
            // Less than the floors need: the held plant shrinks, nothing else is there.
            (
                if held_total > 0.0 {
                    a / held_total
                } else {
                    0.0
                },
                0.0,
            )
        } else if free_total > 0.0 {
            let scale = spare / free_total;
            // A pool equal to the nameplate is the nameplate, to the bit.
            (
                1.0,
                if (scale - 1.0).abs() < 1e-12 {
                    1.0
                } else {
                    scale
                },
            )
        } else if spare > 1e-9 {
            return Err(GridError::InvalidScenario {
                reason: format!(
                    "a pool of {a} GW is more than the plant held at its average ({held_total} GW) \
                     and no dispatchable technology without a minimum output carries the rest"
                ),
            });
        } else {
            (1.0, 0.0)
        };
        let mut scenario = self.scenario.clone();
        for zone in &mut scenario.zones {
            for entry in zone
                .fleet
                .iter_mut()
                .filter(|e| e.capacity_factor_trace.is_none())
            {
                let Some(d) = self
                    .dispatchable
                    .iter()
                    .find(|d| d.technology == entry.technology)
                else {
                    continue;
                };
                let capacity = if held(d) {
                    average(d) * held_scale
                } else {
                    d.capacity.as_gigawatts() * free_scale
                };
                entry.capacity_gw = Power::gigawatts(capacity);
            }
        }
        Ok(scenario)
    }

    /// The forty-year run with `available` of dispatchable plant, always
    /// there: hours short, energy not served and the deepest half-hour,
    /// each a year.
    ///
    /// Errors: as [`run`], and [`GridError::InvalidScenario`] if the pool
    /// cannot be placed (see [`PooledCase`]).
    pub fn shortfall_at(&self, available: Power) -> Result<Shortfall, GridError> {
        let scenario = self.scenario_at(available)?;
        Ok(Shortfall::of(&run(&scenario, &self.inputs)?))
    }
}

use std::collections::{BTreeMap, BTreeSet};

use grid_core::units::{Duration, Energy};
use rayon::prelude::*;

use crate::sweep::Execution;
use crate::thresholds::STORE_SEARCH_UNSERVED;

/// The step of the grid of available plant, in megawatts: 0.1 GW. The
/// grid hangs from the fleet's full nameplate and steps down.
pub const GRID_STEP_MW: u64 = 100;

/// Expected hours short and expected energy not served, each a year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expected {
    /// Expected hours short a year, over the weather record and unit
    /// breakdowns (NESO's loss of load expectation).
    pub hours_per_year: Duration,
    /// Expected energy not served a year (NESO's expected energy unserved).
    pub energy_per_year: Energy,
}

/// H(a) and E(a): what the forty-year run leaves short with `a` GW of
/// dispatchable plant always there. Worked out on a grid, lazily, and
/// kept, so that every fleet size and unit size of one case reuses them.
///
/// **Combining.** Each state of a table is rounded DOWN to the grid, which
/// errs on the safe side (less plant is never better), and weighted by its
/// chance. States of no chance (below the smallest number the machine can
/// hold) cost no run. Nothing else is dropped.
///
/// The order of every sum is fixed (lowest state first), and the runs are
/// independent, so the answer is the same bits whether the runs go one at a
/// time or in parallel.
#[derive(Debug)]
pub struct ReliabilityCurve {
    case: PooledCase,
    execution: Execution,
    /// Shortfall of the pooled run, by megawatts available.
    cache: BTreeMap<u64, Shortfall>,
}

impl ReliabilityCurve {
    /// A curve for a pooled case.
    #[must_use]
    pub fn new(case: PooledCase, execution: Execution) -> Self {
        Self {
            case,
            execution,
            cache: BTreeMap::new(),
        }
    }

    /// The case the curve runs.
    #[must_use]
    pub fn case(&self) -> &PooledCase {
        &self.case
    }

    /// Every grid point worked out so far, lowest first.
    pub fn points(&self) -> impl Iterator<Item = (Power, Shortfall)> + '_ {
        self.cache
            .iter()
            .map(|(mw, shortfall)| (Power::megawatts(*mw as f64), *shortfall))
    }

    /// Whether H and E never rise as the plant available rises, at any
    /// grid point worked out. A failure means a fault in dispatch, and the
    /// figures that rest on it are not determined.
    ///
    /// Hours are counted and compared exactly. Energy is a sum of 701,280
    /// half-hours and carries rounding dust, about 1e-13 GWh, in runs that
    /// serve everything: a rise no larger than the engine's own "counts as
    /// none" ([`STORE_SEARCH_UNSERVED`]) is that dust, not a rise.
    #[must_use]
    pub fn never_rises(&self) -> bool {
        cache_never_rises(&self.cache)
    }

    /// The grid point a table state falls on, in megawatts: the state less
    /// the reserve, rounded down to the grid that hangs from `nameplate`.
    fn grid_point(nameplate: u64, state: u64, reserve: u64) -> u64 {
        let lowered = state.saturating_sub(reserve);
        let steps = (nameplate - lowered).div_ceil(GRID_STEP_MW);
        nameplate.saturating_sub(steps * GRID_STEP_MW)
    }

    /// Work out whichever of `points` (megawatts) are not yet kept.
    fn work_out(&mut self, points: &BTreeSet<u64>) -> Result<(), GridError> {
        let missing: Vec<u64> = points
            .iter()
            .copied()
            .filter(|mw| !self.cache.contains_key(mw))
            .collect();
        let one = |mw: &u64| self.case.shortfall_at(Power::megawatts(*mw as f64));
        let done: Vec<Shortfall> = match self.execution {
            Execution::Serial => missing.iter().map(one).collect::<Result<_, _>>()?,
            Execution::Parallel => missing.par_iter().map(one).collect::<Result<_, _>>()?,
        };
        self.cache.extend(missing.into_iter().zip(done));
        Ok(())
    }

    /// Expected hours short and energy not served a year for a table, with
    /// every state lowered by `reserve` (to no less than no plant).
    ///
    /// Errors: as [`PooledCase::shortfall_at`]; [`GridError::InvalidScenario`]
    /// for a reserve that is not a whole number of megawatts.
    pub fn expected(
        &mut self,
        table: &AvailabilityTable,
        reserve: Power,
    ) -> Result<Expected, GridError> {
        let reserve = whole_megawatts(reserve, "a reserve")?;
        let nameplate = (table.chances().len() - 1) as u64;
        let states = || {
            table
                .chances()
                .iter()
                .enumerate()
                .filter(|(_, chance)| **chance > 0.0)
                .map(|(mw, chance)| (Self::grid_point(nameplate, mw as u64, reserve), *chance))
        };
        let needed: BTreeSet<u64> = states().map(|(point, _)| point).collect();
        self.work_out(&needed)?;
        let weighted = |of: &dyn Fn(&Shortfall) -> f64| {
            stable_sum(
                states()
                    .map(|(point, chance)| chance * self.cache.get(&point).map_or(f64::NAN, of)),
            )
        };
        Ok(Expected {
            hours_per_year: Duration::hours(weighted(&|s| s.time_short_per_year.as_hours())),
            energy_per_year: Energy::gigawatt_hours(weighted(&|s| {
                s.unserved_per_year.as_gigawatt_hours()
            })),
        })
    }
}

use grid_core::unit_sizes::UnitSizes;

/// Whether H and E never rise from one kept grid point to the next higher
/// one (see [`ReliabilityCurve::never_rises`]).
fn cache_never_rises(cache: &BTreeMap<u64, Shortfall>) -> bool {
    let points: Vec<&Shortfall> = cache.values().collect();
    points.windows(2).all(|pair| {
        pair[1].time_short_per_year <= pair[0].time_short_per_year
            && pair[1].unserved_per_year.as_gigawatt_hours()
                <= pair[0].unserved_per_year.as_gigawatt_hours()
                    + STORE_SEARCH_UNSERVED.as_gigawatt_hours()
    })
}

/// The words that say how units were counted, printed with every figure.
pub const UNIT_COUNT_RULE: &str = "a fleet of C GW in units of s GW is as many whole units of s as fit, plus one smaller unit for what is left over";

/// One fleet size in the scan either side of an answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScanPoint {
    /// The sized technology's capacity.
    pub fleet: Power,
    /// Expected hours short a year at that capacity.
    pub hours_per_year: Duration,
}

/// What the plant of one technology was taken to be.
#[derive(Debug, Clone, PartialEq)]
pub struct TechnologyUnits {
    /// The technology.
    pub technology: TechId,
    /// The capacity counted.
    pub capacity: Power,
    /// The size of one unit.
    pub unit_size: Power,
    /// The chance a unit is there.
    pub availability: PerUnit,
    /// Where the unit size comes from: a source, an assumption, the sweep
    /// of the sized technology, or "always there".
    pub basis: String,
}

/// A fleet at the GB standard: the smallest whole number of gigawatts of
/// one technology at which expected hours short a year, with breakdowns,
/// are three or fewer; with everything stated beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct FleetAtStandard {
    /// The sized technology.
    pub technology: TechId,
    /// The smallest whole number of gigawatts at the standard.
    pub fleet: Power,
    /// The expected hours short and energy not served at that fleet.
    pub expected: Expected,
    /// The unit size of the sized technology.
    pub sized_unit: Power,
    /// Every dispatchable technology as counted at that fleet.
    pub technologies: Vec<TechnologyUnits>,
    /// The step of the grid of available plant.
    pub grid_step: Power,
    /// The reserve every table state was lowered by.
    pub reserve: Power,
    /// The scan from twenty gigawatts below the answer to twenty above.
    pub scan: Vec<ScanPoint>,
    /// Whether expected hours never rose along the scan.
    pub scan_never_rises: bool,
    /// Whether H and E never rose at any grid point worked out.
    pub curves_never_rise: bool,
    /// Whether one gigawatt less is over the standard.
    pub one_less_is_over: bool,
}

impl FleetAtStandard {
    /// Whether the answer is determined: the scan and the curves never
    /// rose, and one gigawatt less is over three hours. Otherwise the answer
    /// is reported as not determined (mark 5).
    #[must_use]
    pub fn determined(&self) -> bool {
        self.scan_never_rises && self.curves_never_rise && self.one_less_is_over
    }
}

/// How far either side of the answer the scan goes, in whole gigawatts.
const SCAN_GW: u32 = 20;

/// The largest fleet looked at, in whole gigawatts.
const LARGEST_FLEET_GW: u32 = 1000;

/// The smallest whole number of gigawatts of `technology`, in units of
/// `sized_unit`, at which expected hours short a year are three or fewer.
///
/// The search starts from `start`, the answer at average availability, and
/// moves out in doubling steps to a bracket, then halves it: the curves of
/// the case are kept, so the few fleets tried share their weather runs.
/// Other technologies take their unit size from `other_units`; a technology
/// that is always there (availability 1) needs none.
///
/// Errors: as [`ReliabilityCurve::expected`]; [`GridError::InvalidScenario`]
/// if the fleet has no such technology or a unit size is missing;
/// [`GridError::SolveInfeasible`] if 1,000 GW is not enough.
pub fn fleet_at_standard(
    curve: &mut ReliabilityCurve,
    technology: &str,
    sized_unit: Power,
    other_units: &UnitSizes,
    reserve: Power,
    start: Power,
) -> Result<FleetAtStandard, GridError> {
    if !curve
        .case()
        .dispatchable()
        .iter()
        .any(|d| d.technology.as_str() == technology)
    {
        return Err(GridError::InvalidScenario {
            reason: format!("no {technology} in the fleet to size"),
        });
    }
    let limit = Duration::hours(3.0);
    let mut tried: BTreeMap<u32, Expected> = BTreeMap::new();
    let mut hours_at = |curve: &mut ReliabilityCurve, gw: u32| -> Result<Expected, GridError> {
        if let Some(found) = tried.get(&gw) {
            return Ok(*found);
        }
        let counted = counted_units(
            curve.case(),
            technology,
            Power::gigawatts(f64::from(gw)),
            sized_unit,
            other_units,
        )?;
        let units: Vec<Unit> = counted
            .iter()
            .map(|(_, units)| units.clone())
            .collect::<Vec<_>>()
            .concat();
        let table = AvailabilityTable::from_units(&units)?;
        let found = curve.expected(&table, reserve)?;
        tried.insert(gw, found);
        Ok(found)
    };
    let within = |e: &Expected| e.hours_per_year <= limit;

    let start_gw = start
        .as_gigawatts()
        .round()
        .clamp(0.0, f64::from(LARGEST_FLEET_GW)) as u32;
    // A bracket: `low` is over the standard (or below nothing), `high` is within.
    let (mut low, mut high);
    if within(&hours_at(curve, start_gw)?) {
        high = start_gw;
        let mut step = 1;
        loop {
            if high == 0 {
                low = 0;
                break;
            }
            let candidate = high.saturating_sub(step);
            if within(&hours_at(curve, candidate)?) {
                high = candidate;
                step *= 2;
            } else {
                low = candidate;
                break;
            }
        }
        if high == 0 {
            low = 0;
        }
    } else {
        low = start_gw;
        let mut step = 1;
        loop {
            let candidate = (low + step).min(LARGEST_FLEET_GW);
            if within(&hours_at(curve, candidate)?) {
                high = candidate;
                break;
            }
            if candidate == LARGEST_FLEET_GW {
                return Err(GridError::SolveInfeasible {
                    reason: format!("{LARGEST_FLEET_GW} GW of {technology} is not enough"),
                });
            }
            low = candidate;
            step *= 2;
        }
    }
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if within(&hours_at(curve, middle)?) {
            high = middle;
        } else {
            low = middle;
        }
    }
    let answer = high;
    let one_less_is_over = answer == 0 || !within(&hours_at(curve, answer - 1)?);

    let mut scan = Vec::new();
    for gw in answer.saturating_sub(SCAN_GW)..=answer + SCAN_GW {
        scan.push(ScanPoint {
            fleet: Power::gigawatts(f64::from(gw)),
            hours_per_year: hours_at(curve, gw)?.hours_per_year,
        });
    }
    let scan_never_rises = scan
        .windows(2)
        .all(|pair| pair[1].hours_per_year <= pair[0].hours_per_year);
    let technologies = counted_units(
        curve.case(),
        technology,
        Power::gigawatts(f64::from(answer)),
        sized_unit,
        other_units,
    )?
    .into_iter()
    .map(|(description, _)| description)
    .collect();
    Ok(FleetAtStandard {
        technology: TechId::new(technology),
        fleet: Power::gigawatts(f64::from(answer)),
        expected: hours_at(curve, answer)?,
        sized_unit,
        technologies,
        grid_step: Power::megawatts(GRID_STEP_MW as f64),
        reserve,
        scan,
        scan_never_rises,
        curves_never_rise: curve.never_rises(),
        one_less_is_over,
    })
}

/// The units of every dispatchable technology with `technology` at `gw`.
fn counted_units(
    case: &PooledCase,
    technology: &str,
    sized_capacity: Power,
    sized_unit: Power,
    other_units: &UnitSizes,
) -> Result<Vec<(TechnologyUnits, Vec<Unit>)>, GridError> {
    case.dispatchable()
        .iter()
        .map(|d| {
            let sized = d.technology.as_str() == technology;
            let capacity = if sized { sized_capacity } else { d.capacity };
            let (unit_size, basis) = if sized {
                (
                    sized_unit,
                    "assumption: swept, 0.25/0.45/0.9 GW".to_string(),
                )
            } else if let Some(entry) = other_units.get(d.technology.as_str()) {
                (entry.size, entry.basis.clone())
            } else if d.availability.value() >= 1.0 {
                // Always there: one lump is the same as any number of units.
                (capacity, "always there".to_string())
            } else {
                return Err(GridError::InvalidScenario {
                    reason: format!(
                        "no unit size for {} (data/reference/unit-sizes.toml)",
                        d.technology
                    ),
                });
            };
            let units = if unit_size.as_gigawatts() > 0.0 {
                units_of(capacity, unit_size, d.availability)?
            } else {
                Vec::new()
            };
            Ok((
                TechnologyUnits {
                    technology: d.technology.clone(),
                    capacity,
                    unit_size,
                    availability: d.availability,
                    basis,
                },
                units,
            ))
        })
        .collect()
}

/// Expected hours short and energy not served for the fleet as it stands,
/// with `technology` at `capacity` (not necessarily a whole gigawatt: the
/// Committee's published fleet is 38.28 GW), and what was counted.
///
/// Errors: as [`fleet_at_standard`].
pub fn expected_at_fleet(
    curve: &mut ReliabilityCurve,
    technology: &str,
    capacity: Power,
    sized_unit: Power,
    other_units: &UnitSizes,
    reserve: Power,
) -> Result<(Expected, Vec<TechnologyUnits>), GridError> {
    let counted = counted_units(curve.case(), technology, capacity, sized_unit, other_units)?;
    let units: Vec<Unit> = counted
        .iter()
        .flat_map(|(_, units)| units.clone())
        .collect();
    let expected = curve.expected(&AvailabilityTable::from_units(&units)?, reserve)?;
    Ok((expected, counted.into_iter().map(|(t, _)| t).collect()))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn shortfall(hours: f64, gwh: f64) -> Shortfall {
        Shortfall {
            unserved: Energy::gigawatt_hours(gwh * 40.0),
            unserved_per_year: Energy::gigawatt_hours(gwh),
            time_short_per_year: Duration::hours(hours),
            largest: Power::gigawatts(0.0),
        }
    }

    fn cache(points: &[(u64, Shortfall)]) -> BTreeMap<u64, Shortfall> {
        points.iter().copied().collect()
    }

    #[test]
    fn a_rise_in_energy_of_a_millionth_of_a_gigawatt_hour_is_a_rise() {
        let rising = cache(&[
            (1000, shortfall(5.0, 10.0)),
            (1100, shortfall(5.0, 10.000001)),
        ]);
        assert!(!cache_never_rises(&rising));
    }

    #[test]
    fn a_rise_in_energy_of_a_million_millionth_is_rounding_dust() {
        let dust = cache(&[
            (1000, shortfall(5.0, 10.0)),
            (1100, shortfall(5.0, 10.0 + 1e-12)),
        ]);
        assert!(cache_never_rises(&dust));
    }

    #[test]
    fn a_rise_of_one_step_in_hours_is_a_rise() {
        let rising = cache(&[(1000, shortfall(5.0, 10.0)), (1100, shortfall(5.5, 10.0))]);
        assert!(!cache_never_rises(&rising));
        let falling = cache(&[(1000, shortfall(5.5, 10.0)), (1100, shortfall(5.0, 9.0))]);
        assert!(cache_never_rises(&falling));
    }

    fn at_standard(scan: bool, curves: bool, one_less: bool) -> FleetAtStandard {
        FleetAtStandard {
            technology: TechId::new("ccgt"),
            fleet: Power::gigawatts(5.0),
            expected: Expected {
                hours_per_year: Duration::hours(2.9),
                energy_per_year: Energy::gigawatt_hours(1.0),
            },
            sized_unit: Power::gigawatts(0.45),
            technologies: Vec::new(),
            grid_step: Power::megawatts(GRID_STEP_MW as f64),
            reserve: Power::gigawatts(0.0),
            scan: Vec::new(),
            scan_never_rises: scan,
            curves_never_rise: curves,
            one_less_is_over: one_less,
        }
    }

    #[test]
    fn an_answer_is_determined_only_when_every_check_holds() {
        assert!(at_standard(true, true, true).determined());
        assert!(!at_standard(false, true, true).determined());
        assert!(!at_standard(true, false, true).determined());
        assert!(!at_standard(true, true, false).determined());
    }
}
