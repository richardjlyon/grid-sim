//! Storage plausibility diagnostics: what a run must report about each
//! store's behaviour so that an inert store, a horizon-bounded store and
//! an ample store are distinguishable from one another.
//!
//! # Why this exists
//!
//! The engine reported storage as totals — energy charged, energy
//! discharged — which are enough to check conservation and nothing else.
//! A store that carried the system through a crisis and a store that sat
//! idle all year both report plausible-looking totals and neither
//! reports unserved energy. That is how a battery fleet completing
//! roughly 15 full-equivalent cycles a year — about a tenth of what a
//! real GB fleet does — came to sit in a committed acceptance test
//! without anyone noticing.
//!
//! Three long-timescale assumptions compound the blindness, and each is
//! surfaced here as a reported quantity rather than corrected:
//!
//! - **Stores start full** by default ([`crate::policy`], D4). Over a
//!   single year, for a store deep enough to be seasonal, that is a
//!   large adequacy-FAVOURABLE assumption presented as a default.
//! - **The dispatch rule is myopic**: it sees only the current period
//!   and cannot hold energy back for a worse night later.
//! - **Per-year batch runs clamp the horizon to each year**, so a
//!   drought straddling a year boundary is invisible.
//!
//! # Pure accounting over a completed run
//!
//! Everything here is computed from a finished [`RunResult`] plus the
//! zone's declared storage specs. Nothing runs inside the dispatch
//! decision path, so no diagnostic can perturb a result — the same
//! posture as the reliability classification in [`crate::result`] and
//! the cost stack in [`crate::costs`]. The bit-identity obligation is
//! discharged by the acceptance and regression suites, which pin the
//! dispatch digest.
//!
//! # What "binding" means, and what it assumes
//!
//! A store **bound** in a period when its state of charge — not its
//! power rating, and not the size of the deficit — is what stopped it
//! discharging more. Reconstructed from output alone:
//!
//! ```text
//! wanted(i, t)  = Σ_{j > i} discharge(j, t) + unserved(t)
//! soc_limit(i, t) = soc(i, t−1) × √η / Δt          (soc(i, −1) = initial)
//! bound(i, t)   ⟺ wanted(i, t) > 0  ∧  soc_limit(i, t) < power(i)
//! ```
//!
//! The first term is exact for any policy that consults stores in
//! ascending `dispatch_order` and leaves unserved energy only after the
//! last of them — which is the rule-based policy ([`crate::policy`] D4
//! rule 3). Under a foresight policy (the Stage 7 LP) a store may hold
//! energy back by choice, so `wanted` overstates what that store was
//! asked for and the binding count becomes an upper bound. The count is
//! reported either way; the caveat travels in the output.
//!
//! **A zero is not the signal.** Where a store never bound,
//! [`StoreDiagnostics::never_binding`] says so explicitly: a zero count
//! is ambiguous between "never constrained" and "not measured", and
//! removing exactly that ambiguity is the point.

use grid_core::GridError;
use grid_core::analysis::{DecompositionWindows, decompose, residual_load};
use grid_core::scenario::{StorageKind, ZoneSpec};
use grid_core::units::{Duration, Energy, PerUnit, Power};

use crate::attribution::Band;
use crate::costs::horizon_years;
use crate::policy::build_stores;
use crate::result::RunResult;

/// The full-equivalent-cycle definition, emitted alongside every cycle
/// count. "Cycles" is ambiguous — partial cycles, depth-of-discharge
/// weighting and calendar counting all give different answers, and
/// battery-industry figures use several conventions — so a count that
/// travels without its definition cannot be compared with a published
/// one, and a diagnostic that cannot be compared is not a diagnostic.
pub const CYCLE_DEFINITION: &str =
    "full-equivalent cycles = grid-side discharge energy / usable energy capacity";

/// What per-year batch mode does to storage, stated wherever a per-year
/// batch result is reported.
///
/// The ordinary engine carries state of charge across year boundaries —
/// annual resets are exactly how "a few days of storage" errors happen
/// ([`crate::policy`], D4). Per-year batch mode
/// ([`crate::sweep::per_year_requirements`]) deliberately does not: it
/// clamps the horizon to each calendar year and each year's run starts
/// the stores at their initial state of charge. That is a real
/// limitation on what such a run can say, and it is
/// adequacy-FAVOURABLE, so it must not be silent.
pub const PER_YEAR_BATCH_STORAGE_BASIS: &str = "per-year batch mode clamps the horizon to each calendar year and restarts every store at \
     its initial state of charge, so storage state does NOT carry across year boundaries: a \
     drought straddling a boundary is not represented, and consecutive poor weather years \
     cannot drain a seasonal store as they would in a continuous run";

/// The binding-count caveat: what the count assumes about the policy.
pub const BINDING_BASIS: &str = "a store is binding in a period when its state of charge, not its power rating, \
     limited its discharge while more was still wanted; exact under the rule-based \
     policy, an upper bound under a foresight policy that holds energy back by choice";

/// One store's realised behaviour over a completed run.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreDiagnostics {
    /// Output label (matches [`crate::result::StoreSeries::label`]).
    pub label: String,
    /// Storage kind.
    pub kind: StorageKind,
    /// Usable energy capacity, as declared.
    pub energy_capacity: Energy,
    /// Symmetric charge/discharge power rating, as declared.
    pub power_rating: Power,
    /// Total grid-side energy charged over the horizon.
    pub charged: Energy,
    /// Total grid-side energy discharged over the horizon.
    pub discharged: Energy,
    /// Full-equivalent cycles over the horizon ([`CYCLE_DEFINITION`]).
    pub full_equivalent_cycles: f64,
    /// The same figure per calendar year of horizon.
    pub full_equivalent_cycles_per_year: f64,
    /// Smallest end-of-period state of charge reached.
    pub min_soc: Energy,
    /// Period index of the first occurrence of [`Self::min_soc`].
    pub min_soc_period: usize,
    /// Largest end-of-period state of charge reached.
    pub max_soc: Energy,
    /// Period index of the first occurrence of [`Self::max_soc`].
    pub max_soc_period: usize,
    /// Periods in which state of charge limited discharge (module docs).
    pub periods_soc_limited_discharge: usize,
    /// Periods in which the store could not absorb more — its headroom,
    /// not its power rating, capped charging — while the system was
    /// curtailing surplus.
    pub periods_full_during_curtailment: usize,
    /// Whether, after some period in which it discharged, the store held
    /// less than it could deliver in one more period at full rating.
    pub nearly_emptied: bool,
    /// Whether the store's state of charge NEVER limited its discharge
    /// over the horizon — so this run does not establish where the
    /// store's limit is, whatever its unserved energy says. See
    /// [`Self::verdict`] for the three-way distinction that matters:
    /// never binding covers BOTH an inert store and an ample one.
    pub never_binding: bool,
    /// State of charge the store started from.
    pub initial_soc: Energy,
    /// Whether that value was declared in the scenario (`true`) or taken
    /// from the full-store default (`false`).
    pub initial_soc_declared: bool,
    /// Whether the store's energy capacity exceeds what the horizon
    /// could accumulate at its power rating — the condition under which
    /// the initial state of charge, not the weather, decides the result.
    pub initial_state_dominates: bool,
    /// Whether the store's minimum state of charge falls in the final
    /// period: it may have continued falling had the horizon continued.
    pub horizon_bounded: bool,
    /// The store's realised work, decomposed across the four timescale
    /// bands (see [`RealisedWork`]); `None` where the horizon is too
    /// short to decompose (fewer than two periods).
    pub realised_work: Option<RealisedWork>,
}

impl StoreDiagnostics {
    /// What this run establishes about the store (see [`StoreVerdict`]).
    ///
    /// The inert test is "did not move", at f64 dust — deliberately NOT
    /// a magnitude threshold. How much a store that DID move actually
    /// did is [`Self::full_equivalent_cycles_per_year`]'s job, and the
    /// baseline turned up stores that moved a fraction of a GWh across
    /// forty years: those are not inert, and inventing a cut-off that
    /// called them inert would be a judgement dressed as a measurement.
    #[must_use]
    pub fn verdict(&self) -> StoreVerdict {
        let dust = 1e-9 * self.energy_capacity.as_gigawatt_hours().abs().max(1.0);
        let throughput =
            self.charged.as_gigawatt_hours().abs() + self.discharged.as_gigawatt_hours().abs();
        // Throughput is tested FIRST. A store that never moved cannot be
        // "binding" whatever the period counts say — and it can score
        // them: a store parked at an empty floor while demand goes
        // unserved is recorded as SoC-limited in every such period,
        // which would report a motionless store as one that was working
        // to its limit. That is the exact inversion this type exists to
        // prevent, so the cheap test comes first.
        if throughput <= dust {
            StoreVerdict::Inert
        } else if self.never_binding && self.nearly_emptied {
            StoreVerdict::NearlyEmptied
        } else if self.never_binding {
            StoreVerdict::AmpleButUntested
        } else {
            StoreVerdict::Binding
        }
    }
}

/// What a run can be said to have established about one store. The
/// cases the change exists to keep apart — and the reason a zero
/// count is not the signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreVerdict {
    /// The store neither charged nor discharged. It was not used, and no
    /// storage claim can rest on this run.
    Inert,
    /// The store moved, but its state of charge never limited it. It was
    /// never short over this horizon — which is a real finding, and is
    /// NOT the same as having been tested to its limit. A deeper drought
    /// might still empty it. How MUCH it moved is a separate question:
    /// read [`StoreDiagnostics::full_equivalent_cycles_per_year`], which
    /// the baseline shows can be effectively nil.
    AmpleButUntested,
    /// Never short, but at some point it finished a discharge holding less
    /// than one more half-hour at full rating: the run DID reach its
    /// floor, with next to nothing to spare. This is what a store at its
    /// solved minimum size looks like (m-04: it used to be reported as
    /// never tested).
    NearlyEmptied,
    /// The store's state of charge limited its discharge in some
    /// periods: the run reached the store's floor and can say something
    /// about its adequacy.
    Binding,
}

impl StoreVerdict {
    /// One sentence, for output. The wording carries the distinction —
    /// an inert store and an ample one are not the same claim.
    #[must_use]
    pub fn as_sentence(self) -> &'static str {
        match self {
            Self::Inert => {
                "INERT — the store neither charged nor discharged; no storage claim can rest \
                 on this run"
            }
            Self::AmpleButUntested => {
                "NEVER SHORT, NEVER TESTED — the store moved, and its state of charge never \
                 limited it, so this run does not establish where its limit is (how much it \
                 moved is the cycle count's question, not this one)"
            }
            Self::NearlyEmptied => {
                "NEVER SHORT, BUT RUN TO EMPTY — it ended a discharge with less than one more \
                 half-hour at full rating left; this horizon tested it and left no margin"
            }
            Self::Binding => "state of charge limited discharge in some periods",
        }
    }
}

/// A store's realised work over the horizon: the depth it actually used,
/// and how that depth divides across the four timescale bands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RealisedWork {
    /// Store depth actually used — reconstructed by summing the four
    /// band series period by period, which is why it doubles as the
    /// decomposition's validation: it equals the range of the store's
    /// state of charge including the value it started from, and that
    /// identity is asserted by test.
    pub depth: Energy,
    /// The per-band depths, `[diurnal, synoptic, seasonal,
    /// inter_annual]`.
    pub bands: [RealisedBand; 4],
}

/// One timescale band's share of a store's REALISED work — the
/// counterpart of [`crate::attribution::BandAttribution`], which
/// decomposes the storage *requirement*.
///
/// # Construction, and why it is the depth and not the energy
///
/// The obvious decomposition — split the discharge series into bands and
/// total each band's energy — is worse than useless: the inter-annual
/// band carries the series mean, so it would absorb essentially all the
/// discharge energy in every run, and the other three would report
/// approximately zero however the store behaved.
///
/// What answers the question ("what is this store *for*?") is the
/// **depth** each timescale consumes, in GWh of store — the same unit
/// and the same meaning as a storage requirement, so realised work and
/// computed requirement sit on one axis:
///
/// ```text
/// s(t)      = SoC(t) − SoC(t−1)          the store-side change, SoC(−1) = initial
/// bands     = decompose(s / Δt)          the same four bands, the same windows
/// C_b(t)    = Σ_{u ≤ t} band_b(u) × Δt   what band b alone would have done to the SoC
/// depth_b   = max C_b − min C_b          including the starting zero
/// ```
///
/// **The identity that validates it.** The four bands sum back to `s` by
/// construction, so `Σ_b C_b(t) = SoC(t) − initial` exactly, and the
/// depth of that total is the store's realised depth — the range of its
/// state of charge including where it started. That reconciliation is
/// asserted by test, and is why this needs no separate validation
/// fixture: the construction checks itself against quantities the run
/// already reports.
///
/// **Depths are not shares of a total.** The range of a sum is at most
/// the sum of the ranges, so the four depths sum to AT LEAST the store's
/// realised depth — and a single band's depth can exceed the realised
/// depth outright, when bands swing against one another and cancel. A
/// depth is "what this timescale alone would have demanded of the
/// store", never a slice of a whole; presenting them as a stacked share
/// would be wrong.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RealisedBand {
    /// The band.
    pub band: Band,
    /// Store depth this band's cycling alone consumed.
    pub depth: Energy,
}

// ---------------------------------------------------------------------
// The published benchmark, and the measured figure it stands beside
// ---------------------------------------------------------------------

/// A published outside figure for how much of a system's residual demand
/// storage meets, carried beside our own measurement.
///
/// **The basis is not decoration.** A benchmark quoted without its basis
/// reads as a target, and this one is not one: it describes a different
/// year, a harder weather year, and a bundle of resources wider than we
/// model. Every consumer must carry [`Self::year`],
/// [`Self::weather_basis`] and [`Self::basis_caveat`] with the numbers —
/// [`StorageBenchmark::report_conforms`] is the machine check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageBenchmark {
    /// Source location, precise enough to re-check.
    pub source: &'static str,
    /// The year the published figure describes.
    pub year: i64,
    /// The weather-year basis of the published figure.
    pub weather_basis: &'static str,
    /// What the published figure includes that our scenarios do not.
    pub basis_caveat: &'static str,
    /// Shares by residual-demand event length, shortest first.
    pub bins: [BenchmarkBin; 3],
}

/// One published bin: the share of residual demand met by each resource
/// class, for events of this length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BenchmarkBin {
    /// Bin label, matching [`ResidualDemandBin::label`].
    pub label: &'static str,
    /// Share met by grid storage AND smart demand flexibility together
    /// — the bundle is the caveat.
    pub flexibility_share: f64,
    /// Share met by interconnection.
    pub interconnection_share: f64,
    /// Share met by storable fuels (gas including CCS, hydrogen,
    /// nuclear, bioenergy).
    pub storable_fuels_share: f64,
}

/// The CCC's published contribution of storage and smart demand
/// flexibility to residual demand — transcribed from
/// `data/reference/storage-benchmarks.toml`, which carries the full
/// citation (the `inertia-constants.toml` pattern).
pub const CCC_CB7_RESIDUAL_DEMAND_2040: StorageBenchmark = StorageBenchmark {
    source: "CCC, The Seventh Carbon Budget (Feb 2025), Figure 7.5.5 p.216; \
             charts-and-data workbook v2 sheet 7.5.5",
    year: 2040,
    weather_basis: "1-in-20 adverse weather year (CCC and AFRY analysis)",
    basis_caveat: "2040 not 2050; a 1-in-20 adverse weather year, not an ordinary year; and the \
                   flexibility share bundles grid storage with smart demand flexibility (32.55 GW \
                   at peak in 2050), which our scenarios exclude — indicative, never a target",
    bins: [
        BenchmarkBin {
            label: "up_to_one_day",
            flexibility_share: 0.166_767_490_989_443_1,
            interconnection_share: 0.308_891_185_364_726_15,
            storable_fuels_share: 0.524_341_323_645_830_9,
        },
        BenchmarkBin {
            label: "up_to_one_week",
            flexibility_share: 0.189_087_631_014_058_26,
            interconnection_share: 0.048_565_572_973_056_14,
            storable_fuels_share: 0.762_346_796_012_885_6,
        },
        BenchmarkBin {
            label: "over_a_week",
            flexibility_share: 0.143_867_159_766_978_8,
            interconnection_share: 0.024_724_139_109_153_026,
            storable_fuels_share: 0.831_408_701_123_868_2,
        },
    ],
};

impl StorageBenchmark {
    /// Whether a rendered report of this benchmark carries its basis.
    /// A report that states a share without the year, the weather basis
    /// and the caveat is **non-conforming** — the number alone reads as
    /// a target.
    #[must_use]
    pub fn report_conforms(&self, report: &str) -> bool {
        report.contains(&self.year.to_string())
            && report.contains(self.weather_basis)
            && report.contains(self.basis_caveat)
            && report.contains(self.source)
    }
}

/// Periods in a day and in a week, the two bin boundaries.
const PERIODS_PER_DAY: usize = 48;
const PERIODS_PER_WEEK: usize = 7 * PERIODS_PER_DAY;

/// One bin of residual-demand events, measured from a completed run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResidualDemandBin {
    /// Bin label, matching [`BenchmarkBin::label`].
    pub label: &'static str,
    /// Number of residual-demand events of this length.
    pub events: usize,
    /// Residual demand arising in those events.
    pub residual_demand: Energy,
    /// Storage discharge delivered during those events.
    pub storage_discharge: Energy,
    /// Storage's share of the bin's residual demand; `0.0` where the bin
    /// has no residual demand at all.
    pub storage_share: f64,
}

/// Our measured counterpart to [`StorageBenchmark`]: the share of
/// residual demand storage met, binned by how long the residual-demand
/// period lasted.
///
/// # Construction
///
/// Residual demand is `max(0, demand − must-take supply)` per period —
/// the CCC's own definition (Figure 7.5.5 note 1: "demand required to be
/// met after taking account of generation from variable renewables"). An
/// **event** is a maximal run of consecutive periods with residual
/// demand above zero; events are binned by their length, and within each
/// bin storage's share is its discharge over the residual demand.
///
/// The construction is deliberately the CCC's, so the two sit side by
/// side — but they are NOT like for like, and
/// [`StorageBenchmark::basis_caveat`] says why.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResidualDemandBins {
    /// Bins by event length, shortest first.
    pub bins: [ResidualDemandBin; 3],
}

/// Bin a completed run's residual demand by event length and measure
/// storage's share of each bin (see [`ResidualDemandBins`]).
///
/// Errors with [`GridError::InvalidAnalysisInput`] only if the run's
/// series are inconsistent, which the engine does not produce.
pub fn residual_demand_bins(result: &RunResult) -> Result<ResidualDemandBins, GridError> {
    // Variable renewables ONLY — the source's definition, verbatim:
    // "demand required to be met after taking account of generation from
    // variable renewables". Exogenous series are deliberately excluded.
    // Netting interconnector imports off would contradict the source
    // outright, since interconnection is one of the three classes the
    // CCC reports as MEETING residual demand; and netting a pumped-
    // storage trace off would remove storage output from the denominator
    // of a measurement of storage's own share.
    let variable_renewables: Vec<&[Power]> = result
        .renewables
        .iter()
        .map(|s| s.power.as_slice())
        .collect();
    let residual = residual_load(&result.demand, &variable_renewables)?;
    // The event walk below advances only on comparisons, and a NaN fails
    // both `<= 0` and `> 0`: it would never move past one.
    if let Some(index) = residual.iter().position(|p| !p.as_gigawatts().is_finite()) {
        return Err(GridError::InvalidAnalysisInput {
            reason: format!("residual demand is not finite at period {index}"),
        });
    }
    let discharge = result.storage_discharge();
    let dt = Duration::half_hour();
    let zero = Power::gigawatts(0.0);

    let mut totals = [(0usize, zero * dt, zero * dt); 3];
    let mut index = 0usize;
    while index < residual.len() {
        if residual[index] <= zero {
            index += 1;
            continue;
        }
        let start = index;
        let mut demand_in_event = zero * dt;
        let mut discharge_in_event = zero * dt;
        while index < residual.len() && residual[index] > zero {
            demand_in_event = demand_in_event + residual[index] * dt;
            discharge_in_event = discharge_in_event + discharge[index] * dt;
            index += 1;
        }
        let length = index - start;
        let bin = if length <= PERIODS_PER_DAY {
            0
        } else if length <= PERIODS_PER_WEEK {
            1
        } else {
            2
        };
        totals[bin].0 += 1;
        totals[bin].1 = totals[bin].1 + demand_in_event;
        totals[bin].2 = totals[bin].2 + discharge_in_event;
    }

    let labels = ["up_to_one_day", "up_to_one_week", "over_a_week"];
    let bin_of = |i: usize| -> ResidualDemandBin {
        let (events, residual_demand, storage_discharge) = totals[i];
        ResidualDemandBin {
            label: labels[i],
            events,
            residual_demand,
            storage_discharge,
            storage_share: if residual_demand.as_gigawatt_hours() > 0.0 {
                storage_discharge.as_gigawatt_hours() / residual_demand.as_gigawatt_hours()
            } else {
                0.0
            },
        }
    };
    Ok(ResidualDemandBins {
        bins: [bin_of(0), bin_of(1), bin_of(2)],
    })
}

/// Every store's diagnostics for one completed run.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageDiagnostics {
    /// Calendar-year coverage of the horizon (the per-year denominator).
    pub horizon_years: f64,
    /// Per-store diagnostics, in ascending `dispatch_order` — the same
    /// order as [`RunResult::stores`].
    pub stores: Vec<StoreDiagnostics>,
    /// Whether the run's horizon was clamped to a single year by the
    /// caller (per-year batch mode), so storage state does not carry
    /// across year boundaries. Set by the batch runner; `false` for an
    /// ordinary continuous run.
    pub per_year_batch: bool,
}

/// Total energy of a per-period power series (half-hour periods).
fn series_energy(power: &[Power]) -> Energy {
    power
        .iter()
        .map(|&p| p * Duration::half_hour())
        .fold(Energy::gigawatt_hours(0.0), |acc, e| acc + e)
}

/// Diagnose every store of a completed single-zone run against the
/// zone's declared storage portfolio, with the canonical decomposition
/// windows (24 h / 14 d / 365 d).
///
/// Errors with [`GridError::UnsupportedFeature`] for a DSR store (the
/// engine rejects those at run time too), and with
/// [`GridError::InvalidAnalysisInput`] if the result's store series do
/// not match the zone's portfolio — which would mean the caller paired a
/// result with the wrong scenario.
pub fn diagnose_storage(
    zone: &ZoneSpec,
    result: &RunResult,
) -> Result<StorageDiagnostics, GridError> {
    diagnose_storage_with_windows(zone, result, &DecompositionWindows::standard())
}

/// [`diagnose_storage`] for one year of a **per-year batch** run, which
/// clamps the horizon and restarts the stores each year. The caller
/// declares that context because a clamped run is indistinguishable from
/// a genuine single-year run in its result alone — see
/// [`PER_YEAR_BATCH_STORAGE_BASIS`] for what it costs.
pub fn diagnose_storage_per_year_batch(
    zone: &ZoneSpec,
    result: &RunResult,
) -> Result<StorageDiagnostics, GridError> {
    let mut diagnostics = diagnose_storage(zone, result)?;
    diagnostics.per_year_batch = true;
    Ok(diagnostics)
}

/// [`diagnose_storage`] with explicit decomposition windows for the
/// realised-work bands (module docs: pure accounting, no dispatch
/// involvement).
pub fn diagnose_storage_with_windows(
    zone: &ZoneSpec,
    result: &RunResult,
    windows: &DecompositionWindows,
) -> Result<StorageDiagnostics, GridError> {
    let states = build_stores(zone)?;
    if states.len() != result.stores.len() {
        return Err(GridError::InvalidAnalysisInput {
            reason: format!(
                "the run has {} store series but the zone declares {} stores — \
                 result and scenario do not match",
                result.stores.len(),
                states.len()
            ),
        });
    }

    let dt = Duration::half_hour();
    let years = horizon_years(result);
    let periods = result.periods();
    let mut stores = Vec::with_capacity(states.len());

    for (index, state) in states.iter().enumerate() {
        let series = &result.stores[index];
        if series.label != state.label {
            return Err(GridError::InvalidAnalysisInput {
                reason: format!(
                    "store {index} is {:?} in the run and {:?} in the zone — \
                     result and scenario do not match",
                    series.label, state.label
                ),
            });
        }
        // The declared initial state: the scenario's value, else full.
        let declared = zone
            .storage
            .iter()
            .find(|spec| spec.dispatch_order == state.dispatch_order)
            .and_then(|spec| spec.initial_soc);
        let initial_soc = state.energy * declared.unwrap_or(PerUnit::new(1.0));

        let charged = series_energy(&series.charge);
        let discharged = series_energy(&series.discharge);
        let capacity = state.energy.as_gigawatt_hours();
        let cycles = if capacity > 0.0 {
            discharged.as_gigawatt_hours() / capacity
        } else {
            0.0
        };

        let (min_soc_period, min_soc) = extreme(&series.soc, |a, b| a < b);
        let (max_soc_period, max_soc) = extreme(&series.soc, |a, b| a > b);
        let soc_dust = 1e-9 * state.energy.as_gigawatt_hours().abs().max(1.0);

        // Per-period binding and headroom counts. `soc_before` is the
        // state the period opened with: the initial state for period 0,
        // the previous period's end-of-period SoC thereafter.
        let mut soc_limited = 0usize;
        let mut full_during_curtailment = 0usize;
        let rating = state.power.as_gigawatts();
        let mut nearly_emptied = false;
        for t in 0..periods {
            let left = ((series.soc[t] * state.sqrt_efficiency) / dt).as_gigawatts();
            nearly_emptied |= series.discharge[t] > Power::gigawatts(0.0) && left < rating;

            let soc_before = if t == 0 {
                initial_soc
            } else {
                series.soc[t - 1]
            };
            let tolerance = 1e-9 * rating.abs().max(1.0);

            // Discharge: was more wanted, and was it SoC that refused?
            let wanted = result.stores[index + 1..]
                .iter()
                .map(|later| later.discharge[t])
                .fold(result.unserved[t], |acc, p| acc + p);
            if wanted.as_gigawatts() > tolerance {
                let soc_limit = ((soc_before * state.sqrt_efficiency) / dt).as_gigawatts();
                if soc_limit < rating - tolerance {
                    soc_limited += 1;
                }
            }

            // Charge: was surplus going to waste, and was it headroom
            // that refused? Curtailment implies every store was already
            // at its maximum intake, so a maximum below the power rating
            // is a headroom limit.
            if result.curtailment[t].as_gigawatts() > tolerance {
                let headroom = state.energy - soc_before;
                let intake_limit = ((headroom / state.sqrt_efficiency.value()) / dt).as_gigawatts();
                if intake_limit < rating - tolerance {
                    full_during_curtailment += 1;
                }
            }
        }

        // What the horizon could accumulate at the store's rating: below
        // this the store can be filled from empty within the run, above
        // it the initial state dominates whatever the weather does.
        let accumulable = state.power * (dt * periods as f64) * state.sqrt_efficiency;
        let initial_state_dominates =
            state.energy.as_gigawatt_hours() > accumulable.as_gigawatt_hours();

        let realised_work = realised_work_bands(&series.soc, initial_soc, dt, windows)?;

        stores.push(StoreDiagnostics {
            label: series.label.clone(),
            kind: series.kind,
            energy_capacity: state.energy,
            power_rating: state.power,
            charged,
            discharged,
            full_equivalent_cycles: cycles,
            full_equivalent_cycles_per_year: if years > 0.0 { cycles / years } else { 0.0 },
            min_soc,
            min_soc_period,
            max_soc,
            max_soc_period,
            periods_soc_limited_discharge: soc_limited,
            periods_full_during_curtailment: full_during_curtailment,
            never_binding: soc_limited == 0,
            nearly_emptied,
            initial_soc,
            initial_soc_declared: declared.is_some(),
            initial_state_dominates,
            // Bounded by the run, not the physics: the store is still at
            // its lowest when the horizon ends, so it may have gone on
            // falling. Tested on the FINAL state of charge rather than
            // on `min_soc_period`, which is the FIRST occurrence of the
            // minimum — any store that bottoms out repeatedly (every
            // binding store does, at zero) has its first minimum early,
            // so keying on it meant the flag never fired at all.
            horizon_bounded: series
                .soc
                .last()
                .is_some_and(|&last| (last - min_soc).as_gigawatt_hours().abs() <= soc_dust),
            realised_work,
        });
    }

    Ok(StorageDiagnostics {
        horizon_years: years,
        stores,
        per_year_batch: false,
    })
}

/// Decompose one store's realised work into the four timescale bands
/// (see [`RealisedBand`] for the construction and its validating
/// identity). `None` for a horizon of fewer than two periods, which no
/// decomposition can say anything about.
fn realised_work_bands(
    soc: &[Energy],
    initial_soc: Energy,
    dt: Duration,
    windows: &DecompositionWindows,
) -> Result<Option<RealisedWork>, GridError> {
    if soc.len() < 2 {
        return Ok(None);
    }
    // The store-side change per period, as a power series so it can go
    // through the same decomposition the requirement side uses.
    let mut change = Vec::with_capacity(soc.len());
    let mut previous = initial_soc;
    for &value in soc {
        change.push((value - previous) / dt);
        previous = value;
    }
    let decomposition = decompose(&change, windows)?;
    let depth_of = |band: &[Power]| -> Energy {
        // The cumulative starts at zero — the state the store began in —
        // so a store that only ever drained still reports the depth it
        // used.
        let mut running = Energy::gigawatt_hours(0.0);
        let mut lowest = running;
        let mut highest = running;
        for &value in band {
            running = running + value * dt;
            if running < lowest {
                lowest = running;
            }
            if running > highest {
                highest = running;
            }
        }
        highest - lowest
    };
    // The realised depth, reconstructed by SUMMING the four band series
    // rather than by reading the SoC series: that is what makes the
    // reconciliation a test of the decomposition and not a restatement
    // of its input (see `RealisedWork::depth`).
    let total: Vec<Power> = (0..change.len())
        .map(|t| {
            decomposition.diurnal[t]
                + decomposition.synoptic[t]
                + decomposition.seasonal[t]
                + decomposition.inter_annual[t]
        })
        .collect();
    Ok(Some(RealisedWork {
        depth: depth_of(&total),
        bands: [
            RealisedBand {
                band: Band::Diurnal,
                depth: depth_of(&decomposition.diurnal),
            },
            RealisedBand {
                band: Band::Synoptic,
                depth: depth_of(&decomposition.synoptic),
            },
            RealisedBand {
                band: Band::Seasonal,
                depth: depth_of(&decomposition.seasonal),
            },
            RealisedBand {
                band: Band::InterAnnual,
                depth: depth_of(&decomposition.inter_annual),
            },
        ],
    }))
}

/// First index and value satisfying `better` against every other entry;
/// `(0, zero)` for an empty series (never produced by a run).
fn extreme(soc: &[Energy], better: fn(Energy, Energy) -> bool) -> (usize, Energy) {
    let mut best: Option<(usize, Energy)> = None;
    for (index, &value) in soc.iter().enumerate() {
        if best.is_none_or(|(_, current)| better(value, current)) {
            best = Some((index, value));
        }
    }
    best.unwrap_or((0, Energy::gigawatt_hours(0.0)))
}
