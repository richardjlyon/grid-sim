//! The measured daily shape of heat demand (`heat-profile-disclosure`).
//!
//! Spreads a day's space heat and hot water over its half-hours as GB field
//! trials measured them, in place of space heat that follows the air
//! temperature (and so peaks before dawn) and flat hot water. Daily totals
//! do not change. One shape serves every heating technology, so that
//! portfolios are still compared on the same heat delivered; it was measured
//! on heat pumps, and gas boilers are peakier.

use std::path::Path;

use serde::Deserialize;

use crate::GridError;
use crate::units::Temperature;

/// Repo-relative path of the measured profile.
pub const HEAT_PROFILE_REFERENCE_PATH: &str = "data/reference/heat-daily-profile.toml";

/// The profile file's schema string.
pub const HEAT_PROFILE_SCHEMA: &str = "heat-daily-profile-v1";

const HALF_HOURS: usize = 48;

/// A measured daily heat shape, with where it comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatDailyProfile {
    /// Publisher and title, echoed into run outputs.
    pub citation: String,
    /// The licence the figures are reused under.
    pub licence: String,
    /// Warmest daily mean of each band, coldest band first.
    band_upper: Vec<Temperature>,
    /// Share of the day's space heat in each half-hour, by band.
    space: Vec<Vec<f64>>,
    /// Share of the day's hot water in each half-hour.
    hot_water: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: String,
    source: RawSource,
    space: RawSpace,
    hot_water: RawHotWater,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    publisher: String,
    title: String,
    url: String,
    licence: String,
    #[allow(dead_code)] // mandatory so that no file omits it
    retrieved: String,
    #[allow(dead_code)]
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpace {
    band_upper_c: Vec<f64>,
    half_hours: Vec<Vec<f64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHotWater {
    half_hours: Vec<f64>,
}

/// A day's shape rescaled to sum to exactly one, if it is usable.
fn shape(figures: &[f64]) -> Option<Vec<f64>> {
    let total: f64 = figures.iter().sum();
    let usable = figures.len() == HALF_HOURS
        && figures.iter().all(|x| x.is_finite() && *x >= 0.0)
        && (total - 1.0).abs() < 1e-3;
    usable.then(|| figures.iter().map(|x| x / total).collect())
}

impl HeatDailyProfile {
    /// Parse the profile.
    ///
    /// Errors: [`GridError::InvalidHeatingOverlay`] for a wrong schema, an
    /// empty citation, bands out of order, or a day that is not 48
    /// non-negative shares summing to one.
    pub fn from_toml_str(text: &str) -> Result<Self, GridError> {
        let invalid = |reason: String| GridError::InvalidHeatingOverlay {
            reason: format!("{HEAT_PROFILE_REFERENCE_PATH}: {reason}"),
        };
        let raw: Raw = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
        if raw.schema != HEAT_PROFILE_SCHEMA {
            return Err(invalid(format!(
                "schema {:?}, but this engine reads {HEAT_PROFILE_SCHEMA}",
                raw.schema
            )));
        }
        for (field, value) in [
            ("publisher", &raw.source.publisher),
            ("title", &raw.source.title),
            ("url", &raw.source.url),
            ("licence", &raw.source.licence),
        ] {
            if value.trim().is_empty() {
                return Err(invalid(format!("source.{field} is empty")));
            }
        }
        let bands = &raw.space.band_upper_c;
        let in_order = !bands.is_empty() && bands.windows(2).all(|w| w[0] < w[1]);
        let space: Option<Vec<Vec<f64>>> =
            raw.space.half_hours.iter().map(|day| shape(day)).collect();
        match (space, shape(&raw.hot_water.half_hours)) {
            (Some(space), Some(hot_water)) if in_order && space.len() == bands.len() => Ok(Self {
                citation: format!("{}, {}", raw.source.publisher, raw.source.title),
                licence: raw.source.licence,
                band_upper: bands.iter().map(|&c| Temperature::celsius(c)).collect(),
                space,
                hot_water,
            }),
            _ => Err(invalid(
                "needs one day of 48 shares summing to one for each band, bands in order, \
                 and one for hot water"
                    .to_owned(),
            )),
        }
    }

    /// Read and parse the file.
    pub fn load(path: &Path) -> Result<Self, GridError> {
        // R3-M11: a reference file under `data/reference/` is held to its
        // checksum in `data/packs/reference.sha256`, as a trace file is.
        crate::integrity::verify_pack_file(path)?;
        let text =
            std::fs::read_to_string(path).map_err(|source| GridError::InvalidHeatingOverlay {
                reason: format!("cannot read {}: {source}", path.display()),
            })?;
        Self::from_toml_str(&text)
    }

    /// Space heat in half-hour `slot` relative to the day's mean, on a day
    /// of this mean temperature.
    pub(crate) fn space_weight(&self, day_mean: Temperature, slot: usize) -> f64 {
        let band = self
            .band_upper
            .iter()
            .position(|upper| day_mean.as_celsius() <= upper.as_celsius())
            .unwrap_or(self.space.len().saturating_sub(1));
        let share = self.space.get(band).and_then(|day| day.get(slot));
        share.map_or(1.0, |s| s * HALF_HOURS as f64)
    }

    /// Hot water in half-hour `slot` relative to the day's mean.
    pub(crate) fn hot_water_weight(&self, slot: usize) -> f64 {
        let share = self.hot_water.get(slot);
        share.map_or(1.0, |s| s * HALF_HOURS as f64)
    }
}
