//! The size of one unit of each dispatchable technology
//! (`reliability-with-breakdowns`), from `data/reference/unit-sizes.toml`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::GridError;
use crate::units::Power;

/// Repo-relative path of the unit sizes.
pub const UNIT_SIZES_REFERENCE_PATH: &str = "data/reference/unit-sizes.toml";

/// One technology's unit size and where it comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitSize {
    /// The size of one unit.
    pub size: Power,
    /// A source or an assumption, in words.
    pub basis: String,
}

/// The file's schema string.
pub const UNIT_SIZES_SCHEMA: &str = "unit-sizes-v1";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: String,
    units: BTreeMap<String, RawUnit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawUnit {
    unit_gw: f64,
    #[allow(dead_code)] // a plain-words note for readers of the file
    note: Option<String>,
    source: Option<RawSource>,
    basis: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    publisher: String,
    title: String,
    url: String,
    retrieved: String,
}

/// The unit sizes of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitSizes {
    entries: BTreeMap<String, UnitSize>,
}

impl UnitSizes {
    /// Parse the file.
    ///
    /// Errors: [`GridError::InvalidScenario`] for a wrong schema, a size
    /// that is not above zero, or an entry that does not have exactly one of
    /// a complete source and an assumption with its reason.
    pub fn from_toml_str(text: &str) -> Result<Self, GridError> {
        let invalid = |reason: String| GridError::InvalidScenario {
            reason: format!("{UNIT_SIZES_REFERENCE_PATH}: {reason}"),
        };
        let raw: Raw = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
        if raw.schema != UNIT_SIZES_SCHEMA {
            return Err(invalid(format!(
                "schema {:?}, but this engine reads {UNIT_SIZES_SCHEMA}",
                raw.schema
            )));
        }
        let mut entries = BTreeMap::new();
        for (tech, unit) in raw.units {
            if !(unit.unit_gw.is_finite() && unit.unit_gw > 0.0) {
                return Err(invalid(format!("{tech}: unit_gw must be above zero")));
            }
            let filled = |s: &str| !s.trim().is_empty();
            let basis = match (&unit.source, unit.basis.as_deref(), &unit.reason) {
                (Some(src), None, None)
                    if [&src.publisher, &src.title, &src.url, &src.retrieved]
                        .iter()
                        .all(|f| filled(f)) =>
                {
                    format!(
                        "source: {}, {} ({}), retrieved {}",
                        src.publisher, src.title, src.url, src.retrieved
                    )
                }
                (None, Some("assumption"), Some(reason)) if filled(reason) => {
                    format!("assumption: {reason}")
                }
                _ => {
                    return Err(invalid(format!(
                        "{tech}: needs either a complete [source] (publisher, title, url, \
                         retrieved) or basis = \"assumption\" with a reason, and not both"
                    )));
                }
            };
            entries.insert(
                tech,
                UnitSize {
                    size: Power::gigawatts(unit.unit_gw),
                    basis,
                },
            );
        }
        Ok(Self { entries })
    }

    /// Read and parse the file.
    pub fn load(path: &Path) -> Result<Self, GridError> {
        // R3-M11: a reference file under `data/reference/` is held to its
        // checksum in `data/packs/reference.sha256`, as a trace file is.
        crate::integrity::verify_pack_file(path)?;
        let text = std::fs::read_to_string(path).map_err(|e| GridError::InvalidScenario {
            reason: format!("cannot read {}: {e}", path.display()),
        })?;
        Self::from_toml_str(&text)
    }

    /// The entry for a technology.
    #[must_use]
    pub fn get(&self, technology: &str) -> Option<&UnitSize> {
        self.entries.get(technology)
    }

    /// Every technology with an entry, in name order.
    pub fn technologies(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }
}
