//! What counts as "no unserved energy". Three searches and counts each ask
//! that question at a different scale, so there are three thresholds. They
//! are defined here, once, each with the reason it is not the same as the
//! others. No other file in this crate holds a literal for them.

use grid_core::units::{Energy, Power};

/// Total unserved energy at or below this counts as none, in the store-size
/// search (`solve`).
///
/// Why this one: the search asks a yes-or-no question of a whole run, and
/// a store that serves everything leaves exactly zero apart from rounding
/// in the sums. So the threshold is a millionth of a millionth of a GWh,
/// far below any real shortfall. Anything larger would let a store size
/// pass while leaving a real half-hour unserved.
pub const STORE_SEARCH_UNSERVED: Energy = Energy::gigawatt_hours(1e-9);

/// A half-hour counts as short only if more than this goes unserved.
///
/// Why this one: the hours-short count looks at single half-hours, where
/// the same rounding appears as a power. A millionth of a GW (one
/// kilowatt) is below anything a real shortfall could be, and well above
/// the rounding, so a half-hour is not counted short for dust.
pub const HALF_HOUR_SHORT: Power = grid_core::pricing::ONE_KILOWATT;

/// Unserved energy is never written below zero. A sum that should be zero
/// can come out as about -1e-14 GW; the dispatch checks already refuse
/// anything below zero by more than its rounding tolerance, so what is
/// left here is dust, and it is written as zero.
#[must_use]
pub fn unserved_without_dust(unserved: Power) -> Power {
    if unserved < Power::gigawatts(0.0) {
        Power::gigawatts(0.0)
    } else {
        unserved
    }
}

/// Total unserved energy at or below this counts as none, in the
/// backup-capacity search (`shortfall::capacity_requirement`).
///
/// Why this one: backup is sized in whole gigawatts, and a whole
/// gigawatt of backup changes a year's unserved energy by far more than
/// half a GWh. So this search can accept half a GWh over the whole
/// horizon as none, and needs no tighter figure. It is a coarser
/// question than the store search, which resolves to rounding.
pub const BACKUP_SEARCH_ZERO_LOSS: Energy = Energy::gigawatt_hours(0.5);
