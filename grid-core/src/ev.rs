//! The electric-vehicle demand overlay (schema v9, D10).
//!
//! # Why this exists
//!
//! Vehicle demand rises when it is cold, twice over: battery chemistry
//! degrades, and the cabin has to be heated from the traction pack
//! rather than from waste engine heat. The multiplier is largest in
//! exactly the hours the heating overlay is largest and wind output is
//! lowest — a cold anticyclonic lull raises heat-pump demand, degrades
//! heat-pump efficiency and raises vehicle consumption per kilometre
//! simultaneously. Leaving that out is adequacy-FAVOURABLE precisely at
//! the binding hours.
//!
//! The overlay is driven by the SAME temperature record the heating
//! overlay reads, deliberately, so that the covariance between cold heat
//! demand and cold vehicle demand is a modelled physical effect and not
//! an artefact of two unrelated series.
//!
//! # The quantum is a record mean, never a per-year figure
//!
//! `annual_energy_twh` is the mean annual charging energy over the
//! temperature record's full span. Cold years draw more than it, mild
//! years less, and the inter-annual spread is a reported output.
//! Renormalising within each year would force every year to the same
//! energy, zeroing the very variation a forty-year run exists to
//! measure.
//!
//! # Determinism (ADR-5)
//!
//! `ev(t)` is a pure function of (spec, reference file, temperature
//! trace). No sampling anywhere: the unmanaged profile is a fixed
//! within-day weighting, not a Monte Carlo draw. The normalisation
//! constant is computed over the whole record, so horizon subsetting
//! never changes the series — a window inside the record is identical,
//! period for period, to the same periods of a full-record computation.
//!
//! # What this overlay does NOT model, and which way each biases
//!
//! - **No vehicle-to-grid.** The fleet cannot support the system in a
//!   lull. Adequacy-ADVERSE, against the pathway. Deferred deliberately:
//!   discharge is pseudo-storage under ADR-8 and belongs with the
//!   storage model, not inside a demand overlay. Every result from this
//!   overlay is quoted "with no vehicle-to-grid".
//! - **Daily-mean derating.** The multiplier is a function of the day's
//!   mean temperature, so a cold morning commute's extra draw arrives
//!   via the day's multiplier rather than that half-hour. Smooths the
//!   derating's intraday incidence.
//! - **Managed charging is a perfect level-fill.** Real managed charging
//!   is neither perfectly informed nor perfectly obedient. It is NOT a
//!   best case for the system, as this note claimed until December 2026
//!   (C-02): filling a six-hour window concentrates the fleet's demand,
//!   and in the CCC 2050 scenario it leaves more energy unserved than
//!   unmanaged charging does (1,856 against 1,751 TWh over forty years;
//!   `grid-adequacy/tests/direction.rs`). Never published alone.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::error::GridError;
use crate::scenario::{ChargingProfile, EvSpec};
use crate::time::UtcInstant;
use crate::trace::Trace;
use crate::units::{Power, Temperature};

/// Repo-relative path of the drift-guarded EV reference file. Resolved
/// against the run's base directory by the input loader — the scenario
/// schema deliberately carries no path for it, exactly as for
/// `heating-cop.toml`.
pub const EV_FLEET_REFERENCE_PATH: &str = "data/reference/ev-fleet.toml";

/// The mandatory reference-file schema string, probed before the full
/// parse so a shape change fails with a clear message.
pub const EV_FLEET_SCHEMA: &str = "ev-fleet-v1";

/// Half-hourly settlement periods in a day.
const PERIODS_PER_DAY: usize = 48;

/// Default managed-charging window: 00:30 to 06:30, the overnight trough
/// a tariff would aim at. Overridable per segment, always echoed.
const DEFAULT_WINDOW_START: u32 = 1;
const DEFAULT_WINDOW_PERIODS: u32 = 12;

/// Repo-relative path of the published charging profile, read when a
/// segment uses [`ChargingProfile::Published`].
pub const EV_CHARGING_REFERENCE_PATH: &str = "data/reference/ev-charging-profile.toml";

/// The charging-profile file's schema string.
pub const EV_CHARGING_SCHEMA: &str = "ev-charging-profile-v1";

/// A published charging profile: how a week's charging energy is spread
/// over half-hours of the UK clock, and where the figures come from.
///
/// The source publishes plug-in times and energy per charge. The load shape
/// is derived: every charge starts on plug-in and runs at `charger_kw`.
#[derive(Debug, Clone, PartialEq)]
pub struct EvChargingReference {
    /// Publisher and title, echoed into run outputs.
    pub citation: String,
    /// The licence the figures are reused under.
    pub licence: String,
    /// Share of a day's energy drawn in each clock half-hour; sums to 1.
    half_hour: Vec<f64>,
    /// Energy on each weekday relative to the mean day, Monday first.
    weekday: Vec<f64>,
    /// The file's other patterns, by name (`vehicle-charging-sweep`).
    named: BTreeMap<String, NamedPattern>,
}

/// A named charging pattern: 24 hourly shares of a day's energy on the UK
/// clock, with an optional second row for Saturdays and Sundays. Every day
/// carries the same energy.
#[derive(Debug, Clone, PartialEq)]
struct NamedPattern {
    citation: String,
    licence: String,
    /// Share of the day's energy in each clock half-hour; sums to 1.
    weekday: Vec<f64>,
    weekend: Vec<f64>,
}

/// One pattern of the file, chosen by a segment.
#[derive(Clone, Copy)]
enum Pattern<'a> {
    /// The file's first pattern, given as plug-in times.
    First(&'a EvChargingReference),
    Named(&'a NamedPattern),
}

impl Pattern<'_> {
    /// Share of a mean day's energy drawn in the half-hour starting at
    /// `at`, on the UK clock and weekday of that instant.
    fn weight(self, at: UtcInstant) -> f64 {
        let (weekday, slot) = at.uk_weekday_and_half_hour();
        let of = |v: &[f64], i: usize| v.get(i).copied().unwrap_or(0.0);
        match self {
            Self::First(first) => of(&first.weekday, weekday) * of(&first.half_hour, slot),
            Self::Named(named) if weekday >= 5 => of(&named.weekend, slot),
            Self::Named(named) => of(&named.weekday, slot),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCharging {
    #[allow(dead_code)] // checked by the probe
    schema: String,
    source: RawChargingSource,
    plug_in: RawPlugIn,
    week: RawWeek,
    #[serde(default)]
    patterns: BTreeMap<String, RawPattern>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPattern {
    /// Optional here so that a pattern without one is refused by name.
    source: Option<RawPatternSource>,
    hourly_share: Vec<f64>,
    weekend_hourly_share: Option<Vec<f64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPatternSource {
    title: String,
    publisher: String,
    url: String,
    retrieved: String,
    licence: String,
    #[allow(dead_code)]
    sha256: Option<String>,
    #[allow(dead_code)]
    scope: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChargingSource {
    title: String,
    publisher: String,
    url: String,
    #[allow(dead_code)] // mandatory so that no file omits it
    retrieved: String,
    licence: String,
    #[allow(dead_code)]
    sha256: String,
    #[allow(dead_code)]
    scope: String,
    charger_kw: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPlugIn {
    events: Vec<f64>,
    mean_kwh: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWeek {
    energy_gwh: Vec<f64>,
}

impl EvChargingReference {
    /// Parse the profile and derive its load shape.
    ///
    /// Errors: [`GridError::InvalidEvOverlay`] for a wrong schema, a missing
    /// or empty citation, or figures that are the wrong length, negative or
    /// all zero.
    pub fn from_toml_str(text: &str) -> Result<Self, GridError> {
        let invalid = |reason: String| GridError::InvalidEvOverlay {
            reason: format!("{EV_CHARGING_REFERENCE_PATH}: {reason}"),
        };
        #[derive(Deserialize)]
        struct Probe {
            schema: Option<String>,
        }
        let probe: Probe = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
        if probe.schema.as_deref() != Some(EV_CHARGING_SCHEMA) {
            return Err(invalid(format!(
                "schema {:?}, but this engine reads {EV_CHARGING_SCHEMA}",
                probe.schema
            )));
        }
        let raw: RawCharging = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
        for (field, value) in [
            ("title", &raw.source.title),
            ("publisher", &raw.source.publisher),
            ("url", &raw.source.url),
            ("licence", &raw.source.licence),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(format!("source.{field} is empty")));
            }
        }
        let charger_kw = raw.source.charger_kw;
        let usable = |v: &[f64], n: usize| {
            v.len() == n
                && v.iter().all(|x| x.is_finite() && *x >= 0.0)
                && v.iter().sum::<f64>() > 0.0
        };
        let complete = usable(&[charger_kw], 1)
            && usable(&raw.plug_in.events, 24)
            && usable(&raw.plug_in.mean_kwh, 24)
            && usable(&raw.week.energy_gwh, 7);
        if !complete {
            return Err(invalid(
                "needs a positive charger_kw, 24 plug-in hours and 7 weekdays of non-negative \
                 figures"
                    .to_owned(),
            ));
        }

        // Minute by minute: plug-ins spread evenly inside their hour, each
        // drawing charger_kw until its energy is delivered, wrapping past
        // midnight into the same daily shape.
        const MINUTES: usize = 1440;
        let mut load = vec![0.0_f64; MINUTES];
        for (hour, (events, kwh)) in raw
            .plug_in
            .events
            .iter()
            .zip(&raw.plug_in.mean_kwh)
            .enumerate()
        {
            let duration = kwh / charger_kw * 60.0;
            for start in 0..60 {
                let mut left = duration;
                let mut minute = hour * 60 + start;
                while left > 0.0 {
                    load[minute % MINUTES] += events / 60.0 * left.min(1.0);
                    left -= 1.0;
                    minute += 1;
                }
            }
        }
        let total: f64 = load.iter().sum();
        let mean_day = raw.week.energy_gwh.iter().sum::<f64>() / 7.0;

        // The other patterns: hourly shares, each hour split evenly over
        // its two half-hours.
        let mut named = BTreeMap::new();
        for (name, pattern) in raw.patterns {
            let source = pattern
                .source
                .ok_or_else(|| invalid(format!("pattern {name:?} has no source")))?;
            for (field, value) in [
                ("title", &source.title),
                ("publisher", &source.publisher),
                ("url", &source.url),
                ("retrieved", &source.retrieved),
                ("licence", &source.licence),
            ] {
                if value.trim().is_empty() {
                    return Err(invalid(format!(
                        "pattern {name:?}: source.{field} is empty"
                    )));
                }
            }
            let half_hours = |hourly: &[f64]| -> Result<Vec<f64>, GridError> {
                if !usable(hourly, 24) {
                    return Err(invalid(format!(
                        "pattern {name:?} needs 24 non-negative hourly shares, not all zero"
                    )));
                }
                let sum: f64 = hourly.iter().sum();
                Ok(hourly
                    .iter()
                    .flat_map(|share| [share / sum / 2.0; 2])
                    .collect())
            };
            let weekday = half_hours(&pattern.hourly_share)?;
            let weekend = match &pattern.weekend_hourly_share {
                Some(hourly) => half_hours(hourly)?,
                None => weekday.clone(),
            };
            named.insert(
                name,
                NamedPattern {
                    citation: format!("{}, {}", source.publisher, source.title),
                    licence: source.licence,
                    weekday,
                    weekend,
                },
            );
        }

        Ok(Self {
            citation: format!("{}, {}", raw.source.publisher, raw.source.title),
            licence: raw.source.licence,
            half_hour: load
                .chunks(MINUTES / PERIODS_PER_DAY)
                .map(|c| c.iter().sum::<f64>() / total)
                .collect(),
            weekday: raw.week.energy_gwh.iter().map(|e| e / mean_day).collect(),
            named,
        })
    }

    /// The pattern a segment asks for: the named one, or with no name the
    /// file's first.
    fn pattern(&self, name: Option<&str>) -> Result<Pattern<'_>, GridError> {
        let Some(name) = name else {
            return Ok(Pattern::First(self));
        };
        self.named.get(name).map(Pattern::Named).ok_or_else(|| {
            let held: Vec<&str> = self.named.keys().map(String::as_str).collect();
            GridError::InvalidEvOverlay {
                reason: format!(
                    "a segment names the charging pattern {name:?}, which \
                     {EV_CHARGING_REFERENCE_PATH} does not hold (named patterns there: {held:?})"
                ),
            }
        })
    }

    /// Publisher, title and licence of the pattern a segment asks for.
    ///
    /// Errors: [`GridError::InvalidEvOverlay`] if the file holds no pattern
    /// of that name.
    pub fn source_of(&self, name: Option<&str>) -> Result<(&str, &str), GridError> {
        Ok(match self.pattern(name)? {
            Pattern::First(first) => (&first.citation, &first.licence),
            Pattern::Named(named) => (&named.citation, &named.licence),
        })
    }

    /// Read and parse the file, attaching the path to errors.
    pub fn load(path: &Path) -> Result<Self, GridError> {
        // R3-M11: a reference file under `data/reference/` is held to its
        // checksum in `data/packs/reference.sha256`, as a trace file is.
        crate::integrity::verify_pack_file(path)?;
        let text = std::fs::read_to_string(path).map_err(|source| GridError::InvalidEvOverlay {
            reason: format!("cannot read {}: {source}", path.display()),
        })?;
        Self::from_toml_str(&text)
    }
}

/// One 3 °C band of the published temperature-derating curve.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct DeratingBand {
    /// Band lower bound, °C (inclusive).
    pub from_c: f64,
    /// Band upper bound, °C (exclusive).
    pub to_c: f64,
    /// Percentage increase in consumption per unit distance, relative to
    /// consumption at the optimum temperature.
    pub extra_pct: f64,
}

impl DeratingBand {
    /// The band's midpoint, which is where its value is anchored when
    /// the curve is interpolated.
    #[must_use]
    pub fn midpoint_c(&self) -> f64 {
        0.5 * (self.from_c + self.to_c)
    }
}

/// The validated contents of `data/reference/ev-fleet.toml`.
///
/// Transcribed from Wu, Q. and Zhu, Y. (2025), "Effects of ambient
/// temperature on electric vehicle electricity consumption are reduced
/// in a warming world", iScience 28:113328 — the mean over the 233
/// published 0.5-degree grid cells covering Great Britain, from the
/// authors' own CC BY 4.0 deposit (Zenodo 15755862).
#[derive(Debug, Clone, PartialEq)]
pub struct EvFleetReference {
    /// The schema string; must equal [`EV_FLEET_SCHEMA`].
    pub schema: String,
    /// GB mean optimum temperature, °C.
    pub optimum_c: f64,
    /// Number of published grid cells averaged.
    pub grid_cells: usize,
    /// The curve, ordered by temperature.
    pub bands: Vec<DeratingBand>,
}

#[derive(Deserialize)]
struct RawReference {
    schema: String,
    derating: RawDerating,
}

#[derive(Deserialize)]
struct RawDerating {
    optimum_c: f64,
    grid_cells: usize,
    bands: Vec<DeratingBand>,
    #[serde(default)]
    #[allow(dead_code)]
    basis: String,
}

impl EvFleetReference {
    /// Parse and validate the reference file's text.
    ///
    /// Errors: [`GridError::InvalidEvOverlay`] for a wrong schema
    /// string, an empty or unordered curve, or a non-finite value.
    pub fn from_toml_str(text: &str) -> Result<Self, GridError> {
        let invalid = |reason: String| GridError::InvalidEvOverlay { reason };

        // Probe the schema string first, so a shape change reports as
        // such rather than as a field-level error.
        #[derive(Deserialize)]
        struct Probe {
            schema: Option<String>,
        }
        let probe: Probe = toml::from_str(text).map_err(|source| {
            invalid(format!(
                "{EV_FLEET_REFERENCE_PATH} is not valid TOML: {source}"
            ))
        })?;
        match probe.schema.as_deref() {
            Some(EV_FLEET_SCHEMA) => {}
            other => {
                return Err(invalid(format!(
                    "{EV_FLEET_REFERENCE_PATH} declares schema {other:?}, but this engine \
                     reads {EV_FLEET_SCHEMA}"
                )));
            }
        }

        let raw: RawReference = toml::from_str(text)
            .map_err(|source| invalid(format!("{EV_FLEET_REFERENCE_PATH}: {source}")))?;

        if raw.derating.bands.is_empty() {
            return Err(invalid(
                "the derating curve is empty — at least one band is required".to_owned(),
            ));
        }
        if !raw.derating.optimum_c.is_finite() {
            return Err(invalid("optimum_c must be finite".to_owned()));
        }
        let mut previous = f64::NEG_INFINITY;
        for band in &raw.derating.bands {
            if !band.from_c.is_finite() || !band.to_c.is_finite() || !band.extra_pct.is_finite() {
                return Err(invalid(format!(
                    "band [{}, {}) carries a non-finite value",
                    band.from_c, band.to_c
                )));
            }
            if band.to_c <= band.from_c {
                return Err(invalid(format!(
                    "band [{}, {}) is empty or inverted",
                    band.from_c, band.to_c
                )));
            }
            if band.from_c < previous {
                return Err(invalid(
                    "the derating curve must be ordered by temperature".to_owned(),
                ));
            }
            // Consumption cannot fall below the optimum by definition —
            // the optimum IS the minimum, so a negative extra is a
            // transcription error.
            if band.extra_pct < 0.0 {
                return Err(invalid(format!(
                    "band [{}, {}) has extra_pct {} — consumption cannot be below the \
                     optimum, which is by definition the minimum",
                    band.from_c, band.to_c, band.extra_pct
                )));
            }
            previous = band.from_c;
        }

        Ok(Self {
            schema: raw.schema,
            optimum_c: raw.derating.optimum_c,
            grid_cells: raw.derating.grid_cells,
            bands: raw.derating.bands,
        })
    }

    /// Read and parse the reference file, attaching the path to errors.
    pub fn load(path: &Path) -> Result<Self, GridError> {
        // R3-M11: a reference file under `data/reference/` is held to its
        // checksum in `data/packs/reference.sha256`, as a trace file is.
        crate::integrity::verify_pack_file(path)?;
        let text = std::fs::read_to_string(path).map_err(|source| GridError::InvalidEvOverlay {
            reason: format!("cannot read {}: {source}", path.display()),
        })?;
        Self::from_toml_str(&text)
    }

    /// Extra consumption as a FRACTION of optimum consumption at a
    /// temperature, interpolated linearly between band midpoints so the
    /// curve is continuous rather than a staircase. Flat outside the
    /// published range — the curve is not extrapolated.
    #[must_use]
    pub fn extra_fraction(&self, air: Temperature) -> f64 {
        let celsius = air.as_celsius();
        // `from_toml_str` refuses an empty table; an empty one built by
        // hand has no derating to apply.
        let (Some(first), Some(last)) = (self.bands.first(), self.bands.last()) else {
            return 0.0;
        };
        if celsius <= first.midpoint_c() {
            return first.extra_pct / 100.0;
        }
        if celsius >= last.midpoint_c() {
            return last.extra_pct / 100.0;
        }
        for pair in self.bands.windows(2) {
            let (m0, m1) = (pair[0].midpoint_c(), pair[1].midpoint_c());
            if celsius <= m1 {
                let t = (celsius - m0) / (m1 - m0);
                return (pair[0].extra_pct + (pair[1].extra_pct - pair[0].extra_pct) * t) / 100.0;
            }
        }
        last.extra_pct / 100.0
    }
}

/// One segment's computed series and its effective parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct EvSegmentSeries {
    /// Which profile allocated this segment's energy.
    pub profile: ChargingProfile,
    /// The named pattern a published segment followed, if it named one.
    pub pattern: Option<String>,
    /// Publisher, title and licence of the pattern a published segment
    /// followed; `None` for a test shape, which has no source.
    pub source: Option<String>,
    /// Share of the quantum.
    pub share: f64,
    /// Per-period electrical demand.
    pub electrical: Vec<Power>,
    /// The effective managed-charging window, echoed so an override can
    /// never pass unnoticed. `None` for unmanaged segments.
    pub window: Option<(u32, u32)>,
    /// Which fields this segment overrode.
    pub overridden: Vec<&'static str>,
}

/// The computed EV overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct EvOverlay {
    /// First settlement period of the (horizon-aligned) series.
    pub start: UtcInstant,
    /// Per-period total EV demand — the series added to zone demand.
    pub total: Vec<Power>,
    /// Per-segment series and effective parameters.
    pub segments: Vec<EvSegmentSeries>,
    /// The normalised per-day multipliers over the horizon window.
    /// Mean 1 over the FULL record by construction, not over a window.
    pub daily_multipliers: Vec<f64>,
    /// The normalisation constant divided out: the record mean of the
    /// raw multiplier. Echoed so the normalisation is checkable.
    pub normalisation: f64,
    /// The managed part of the charging, when a share of it has been
    /// moved (`managed_share`, or the managed-charging bookend). Already
    /// inside `total`; the segments then hold only the unmanaged rest.
    pub managed: Option<ManagedCharging>,
}

/// Charging moved into each day's hours of lowest net demand: a limit
/// case, not a forecast (`vehicle-charging-sweep`).
#[derive(Debug, Clone, PartialEq)]
pub struct ManagedCharging {
    /// Share of each day's vehicle energy that was moved.
    pub share: f64,
    /// Per-period electrical demand of the managed part.
    pub electrical: Vec<Power>,
}

/// Compute the EV overlay: the normalisation over the temperature
/// trace's FULL record, the series over the requested horizon window.
/// `charging` is needed only when a segment uses the published profile.
///
/// Errors: [`GridError::InvalidEvOverlay`] for a published segment without
/// its profile, a record that is not
/// whole days, a horizon outside or unaligned to the record, or a
/// degenerate normalisation.
pub fn compute_ev_overlay(
    spec: &EvSpec,
    reference: &EvFleetReference,
    charging: Option<&EvChargingReference>,
    t_pop: &Trace<Temperature>,
    horizon_start: UtcInstant,
    periods: usize,
) -> Result<EvOverlay, GridError> {
    let invalid = |reason: String| GridError::InvalidEvOverlay { reason };

    let values = t_pop.values();
    if !values.len().is_multiple_of(PERIODS_PER_DAY) {
        return Err(invalid(format!(
            "the temperature record is {} periods, not a whole number of days — the \
             daily multiplier is ill-defined otherwise",
            values.len()
        )));
    }
    let record_days = values.len() / PERIODS_PER_DAY;
    if record_days == 0 {
        return Err(invalid("the temperature record is empty".to_owned()));
    }

    // Raw daily multipliers over the FULL record, then one normalisation
    // constant so their record mean is exactly 1 (D10 rule 4).
    let mut raw = Vec::with_capacity(record_days);
    for day in 0..record_days {
        let slice = &values[day * PERIODS_PER_DAY..(day + 1) * PERIODS_PER_DAY];
        let mean_c = slice.iter().map(|t| t.as_celsius()).sum::<f64>() / PERIODS_PER_DAY as f64;
        raw.push(1.0 + reference.extra_fraction(Temperature::celsius(mean_c)));
    }
    let normalisation = raw.iter().sum::<f64>() / record_days as f64;
    if !normalisation.is_finite() || normalisation <= 0.0 {
        return Err(invalid(format!(
            "the record-mean multiplier is {normalisation}, which cannot be normalised"
        )));
    }
    let normalised: Vec<f64> = raw.iter().map(|m| m / normalisation).collect();

    // Horizon-window alignment inside the record.
    let record_start = t_pop.start();
    if horizon_start.unix_micros() < record_start.unix_micros() {
        return Err(invalid(format!(
            "run horizon starts at {horizon_start}, before the temperature record \
             ({record_start})"
        )));
    }
    let offset = record_start
        .periods_until_inclusive(horizon_start)
        .map_err(|_| {
            invalid(format!(
                "run horizon start {horizon_start} is not aligned to the temperature \
                 record's half-hourly periods (record start {record_start})"
            ))
        })?
        - 1;
    if !offset.is_multiple_of(PERIODS_PER_DAY) {
        return Err(invalid(format!(
            "run horizon start {horizon_start} is not aligned to a day boundary of the \
             temperature record — the overlay allocates energy day by day"
        )));
    }
    if offset + periods > values.len() {
        return Err(invalid(format!(
            "the horizon ({periods} periods from {horizon_start}) runs past the end of \
             the temperature record"
        )));
    }

    // Mean daily energy, GWh. The multipliers average to 1 over the
    // record, so the record carries exactly `quantum x record years`.
    let record_years = record_days as f64 / 365.25;
    let annual_gwh = spec.annual_energy_twh.as_gigawatt_hours();
    let mean_daily_gwh = annual_gwh * record_years / record_days as f64;

    let zero = Power::gigawatts(0.0);
    let mut total = vec![zero; periods];
    let mut segments = Vec::with_capacity(spec.segments.len());

    for segment in &spec.segments {
        let mut overridden = Vec::new();
        let window = match segment.profile {
            ChargingProfile::Dumb | ChargingProfile::Published | ChargingProfile::Flat => None,
            ChargingProfile::Smart => {
                let start = segment.window_start_period.unwrap_or(DEFAULT_WINDOW_START);
                if segment.window_start_period.is_some() {
                    overridden.push("window_start_period");
                }
                let length = segment.window_periods.unwrap_or(DEFAULT_WINDOW_PERIODS);
                if segment.window_periods.is_some() {
                    overridden.push("window_periods");
                }
                Some((start, length))
            }
        };
        // Share of the mean day's energy drawn in a half-hour of the
        // record, before the cold-weather multiplier.
        let share_of_day: Box<dyn Fn(usize) -> f64> =
            if segment.profile == ChargingProfile::Published {
                let charging = charging.ok_or_else(|| {
                    invalid(format!(
                        "a segment uses the published charging profile, but \
                     {EV_CHARGING_REFERENCE_PATH} was not loaded"
                    ))
                })?;
                let pattern = charging.pattern(segment.name.as_deref())?;
                // Clock changes and the weekly pattern mean days do not each
                // carry 1: normalise over the whole record, like the quantum.
                let raw = |i: usize| pattern.weight(record_start.plus_periods(i as i64));
                let carried: f64 = (0..values.len())
                    .map(|i| raw(i) * normalised[i / PERIODS_PER_DAY])
                    .sum();
                let correction = record_days as f64 / carried;
                Box::new(move |i| pattern.weight(record_start.plus_periods(i as i64)) * correction)
            } else {
                let weights = within_day_weights(segment.profile, window);
                let weight_sum: f64 = weights.iter().sum();
                Box::new(move |i| weights[i % PERIODS_PER_DAY] / weight_sum)
            };

        let mut series = Vec::with_capacity(periods);
        for (index, slot_total) in total.iter_mut().enumerate().take(periods) {
            let record_index = offset + index;
            let day = record_index / PERIODS_PER_DAY;
            let energy_gwh = mean_daily_gwh * normalised[day] * segment.share.value();
            // GWh in the half-hour to GW.
            let gw = energy_gwh * share_of_day(record_index) / 0.5;
            let power = Power::gigawatts(gw);
            series.push(power);
            *slot_total = *slot_total + power;
        }

        // A published segment got this far, so its pattern is in the file.
        let source = match (segment.profile, charging) {
            (ChargingProfile::Published, Some(charging)) => {
                let (citation, licence) = charging.source_of(segment.name.as_deref())?;
                Some(format!("{citation} ({licence})"))
            }
            _ => None,
        };
        segments.push(EvSegmentSeries {
            profile: segment.profile,
            pattern: segment.name.clone(),
            source,
            share: segment.share.value(),
            electrical: series,
            window,
            overridden,
        });
    }

    let window_multipliers: Vec<f64> = (0..periods.div_ceil(PERIODS_PER_DAY))
        .map(|d| normalised[offset / PERIODS_PER_DAY + d])
        .collect();

    Ok(EvOverlay {
        start: horizon_start,
        total,
        segments,
        daily_multipliers: window_multipliers,
        normalisation,
        managed: None,
    })
}

/// The within-day weighting for a profile. Weights are relative; the
/// caller normalises them, so only their shape matters.
fn within_day_weights(profile: ChargingProfile, window: Option<(u32, u32)>) -> Vec<f64> {
    match profile {
        // Plug-on-arrival. Most vehicles are plugged in as people get
        // home and charge at nominal power, so the load lands on top of
        // the existing evening peak, tapering as batteries fill. A
        // fixed shape, not a sampled one — determinism (ADR-5).
        ChargingProfile::Dumb => (0..PERIODS_PER_DAY)
            .map(|p| {
                let hour = p as f64 * 0.5;
                if (16.5..21.0).contains(&hour) {
                    1.0
                } else if (21.0..24.0).contains(&hour) {
                    0.35
                } else {
                    0.05
                }
            })
            .collect(),
        // Never reached: the published shape depends on the date as well
        // as the half-hour, so it is not a within-day table.
        ChargingProfile::Published => vec![1.0; PERIODS_PER_DAY],
        // The declared test shape: level round the clock.
        ChargingProfile::Flat => vec![1.0; PERIODS_PER_DAY],
        // Managed charging: a flat level-fill across the declared
        // window. Everything outside carries a small residual for
        // vehicles that cannot wait.
        ChargingProfile::Smart => {
            let (start, length) = window.unwrap_or((DEFAULT_WINDOW_START, DEFAULT_WINDOW_PERIODS));
            (0..PERIODS_PER_DAY)
                .map(|p| {
                    let offset_in_window =
                        (p as u32 + PERIODS_PER_DAY as u32 - start) % PERIODS_PER_DAY as u32;
                    if offset_in_window < length { 1.0 } else { 0.02 }
                })
                .collect()
        }
    }
}
