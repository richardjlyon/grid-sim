//! Which scenario files may be given a price (F-07, F-08, F-09, F-26).
//!
//! The model's prices have been checked against what the market really paid
//! in 2024, for the 2024 reference fleet only. For any other file there is
//! no such check, so a price, a capture price, a cost stack or a cost per
//! MWh is refused. The written list is `data/reference/price-checked-scenarios.toml`.
//! It is built into the program when the program is built; a copy of the
//! list placed beside a run changes nothing. A scenario is known by the
//! digest of its content ([`Scenario::content_sha256`]), not by its name, so
//! a copy with one number changed is refused.
//!
//! The entry points (`price_run`, `cost_stack`, `q9_decomposition`) take the
//! [`PriceChecked`] proof that [`offer_prices`] hands out for a listed file.
//! The arithmetic stays reachable for its own tests under names ending
//! `_unvalidated`; no command in `grid-cli` calls those.

use grid_core::GridError;
use grid_core::scenario::Scenario;
use serde::Deserialize;

/// Where the list is, relative to the repository root. Its text is compiled
/// into the program.
pub const PRICE_CHECKED_SCENARIOS_PATH: &str = "data/reference/price-checked-scenarios.toml";

/// The list, as it was when the program was built.
const BUILT_IN_LIST: &str = include_str!("../../data/reference/price-checked-scenarios.toml");

/// The schema string of the list.
pub const PRICE_CHECKED_SCHEMA: &str = "price-checked-scenarios-v1";

/// One scenario on the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckedScenario {
    /// The scenario's own `name` field (for messages; it is not what the
    /// guard goes by).
    pub name: String,
    /// The SHA-256 of the scenario's content ([`Scenario::content_sha256`]).
    pub content_sha256: String,
    /// The test file the check rests on, then a few words on it.
    pub check: String,
    /// What that check compares with outturn.
    pub what_it_checks: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: String,
    scenario: Vec<CheckedScenario>,
}

/// The written list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceCheckedScenarios {
    entries: Vec<CheckedScenario>,
}

impl PriceCheckedScenarios {
    /// The list built into this program.
    ///
    /// Errors: [`GridError::InvalidScenario`] when the compiled-in text does
    /// not parse or has another schema (a test keeps that from happening).
    pub fn built_in() -> Result<Self, GridError> {
        Self::from_text(BUILT_IN_LIST)
    }

    /// Read a list from text. Only the compiled-in list is ever used to
    /// offer a price; this is public for the tests of the format.
    ///
    /// Errors: as [`PriceCheckedScenarios::built_in`].
    pub fn from_text(text: &str) -> Result<Self, GridError> {
        let invalid = |why: String| GridError::InvalidScenario {
            reason: format!("{PRICE_CHECKED_SCENARIOS_PATH}: {why}"),
        };
        let raw: Raw = toml::from_str(text).map_err(|e| invalid(e.to_string()))?;
        if raw.schema != PRICE_CHECKED_SCHEMA {
            return Err(invalid(format!(
                "schema {:?}, expected {PRICE_CHECKED_SCHEMA:?}",
                raw.schema
            )));
        }
        Ok(Self {
            entries: raw.scenario,
        })
    }

    /// The names on the list, in file order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    /// The entries, in file order.
    #[must_use]
    pub fn entries(&self) -> &[CheckedScenario] {
        &self.entries
    }
}

/// Proof that a scenario is on the list. Only [`offer_prices`] makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceChecked {
    scenario: String,
    check: String,
}

impl PriceChecked {
    /// The scenario's name.
    #[must_use]
    pub fn scenario(&self) -> &str {
        &self.scenario
    }

    /// The check the scenario's prices rest on.
    #[must_use]
    pub fn check(&self) -> &str {
        &self.check
    }
}

/// Offer prices for a scenario, or refuse.
///
/// The scenario is known by the digest of its content. A copy of a listed
/// file with a number changed, or with the name changed, is not listed.
///
/// Errors: [`GridError::PriceNotOffered`] when the scenario's content is not
/// on the list, saying why; [`GridError::InvalidScenario`] when the built-in
/// list cannot be read.
pub fn offer_prices(scenario: &Scenario) -> Result<PriceChecked, GridError> {
    let list = PriceCheckedScenarios::built_in()?;
    let digest = scenario.content_sha256()?;
    match list.entries.iter().find(|e| e.content_sha256 == digest) {
        Some(entry) => Ok(PriceChecked {
            scenario: entry.name.clone(),
            check: entry.check.clone(),
        }),
        None => Err(GridError::PriceNotOffered {
            scenario: scenario.name.clone(),
            reason: format!(
                "no check against outturn exists for this file; prices are offered only for the \
                 unchanged files {}",
                list.names().join(", ")
            ),
        }),
    }
}
