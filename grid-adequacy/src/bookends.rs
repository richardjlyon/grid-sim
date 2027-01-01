//! The adversarial BOOKENDS: advantages granted to a published pathway
//! before any of this project's findings about it are quoted.
//!
//! # Why these live in the library
//!
//! A finding against someone else's published pathway is only worth
//! printing if it survives that pathway being handed every advantage it
//! could reasonably ask for. Three such advantages are modelled here,
//! and each is applied by a transform rather than by a second scenario
//! file, so that the case under test differs from the committed
//! scenario in exactly one declared respect and in nothing else.
//!
//! They were written three times over in `examples/` before they were
//! promoted here. That is the reason for the move: a water-fill load
//! shifter whose defining property is that it conserves energy EXACTLY
//! must have that property tested once, not re-implemented per study
//! and trusted.
//!
//! # What they are, and which way each one biases
//!
//! - [`shift_load`] — demand flexibility. It SHIFTS load and never
//!   sheds it: energy removed from a window's peaks is returned to the
//!   same window's troughs, to the last MWh. The distinction matters
//!   more than anything else here, because the CCC publishes no split
//!   between demand that is shifted — moved to another hour, and which
//!   must therefore reappear in the trough — and demand that is SHED,
//!   which never returns and is unserved energy under another name.
//!   Modelling it as shed would flatter the pathway by relabelling its
//!   failures.
//! - [`firm_imports`] — interconnection at full published capacity in
//!   every period. Deliberately a CEILING and not an estimate: it
//!   assumes the exporting market always has power to spare (a European
//!   cold, still anticyclone is the same weather event on both sides of
//!   every cable), that no cable is ever out, and that Britain's own
//!   export obligation does not exist.
//! - [`managed_charging`] — each day's vehicle energy moved to that day's
//!   lowest residual demand. Identical energy, perfect information, no
//!   plug-in or charger limits: the limit case for any one-day scheme.
//!
//! Perfect foresight is the fourth bookend and is NOT here: it is a
//! dispatch policy, not an input transform, and it is applied by
//! running [`crate::run_multi_lp_rolling`] in place of the rule-based
//! engine.
//!
//! Every transform is pure and deterministic (ADR-5): no wall-clock, no
//! globals, no randomness.

use grid_core::GridError;
use grid_core::ev::ManagedCharging;
use grid_core::scenario::{ExogenousReliability, ZoneSpec};
use grid_core::trace::Trace;
use grid_core::units::{PerUnit, Power};

use crate::inputs::{ExogenousSupply, RunInputs};

/// Level demand within non-overlapping windows of `window` periods:
/// remove at most `cap` from any one half-hour and return exactly that
/// energy to the same window's troughs.
///
/// ENERGY IS CONSERVED WINDOW BY WINDOW, so nothing is shed and nothing
/// is conjured — the shift-versus-shed distinction in the module docs.
/// The level is the water-fill line at which the energy removed from
/// everything above it equals the headroom below it; returned energy is
/// distributed in proportion to that headroom.
///
/// THE WINDOW IS THE WHOLE QUESTION. A shortfall lasting longer than
/// the window cannot be shifted out of, because there is no trough
/// inside the window to shift into. A caller that does not know the
/// right window should run several and report the saturation rather
/// than pick one.
///
/// A window with no headroom (perfectly flat, or every period already
/// at or above the line) is left untouched rather than being forced.
///
/// Errors: [`GridError`] only if the rebuilt trace is malformed, which
/// cannot happen for a same-length rebuild and is propagated rather
/// than unwrapped because a library crate must not panic.
pub fn shift_load(
    demand: &Trace<Power>,
    window: usize,
    cap: Power,
) -> Result<Trace<Power>, GridError> {
    if window == 0 {
        return Err(GridError::InvalidRunInputs {
            reason: "demand-flexibility window must be at least one period".to_owned(),
        });
    }
    let cap_gw = cap.as_gigawatts();
    let mut values: Vec<f64> = demand.values().iter().map(|p| p.as_gigawatts()).collect();
    for chunk in values.chunks_mut(window) {
        let lo = chunk.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = chunk.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if hi - lo < 1e-12 {
            continue;
        }
        // out(level) falls with the level, in(level) rises with it; the
        // water-fill line is where they meet.
        let net = |level: f64| -> f64 {
            let out: f64 = chunk.iter().map(|d| (d - level).max(0.0).min(cap_gw)).sum();
            let into: f64 = chunk.iter().map(|d| (level - d).max(0.0)).sum();
            out - into
        };
        let (mut a, mut b) = (lo, hi);
        for _ in 0..100 {
            let mid = 0.5 * (a + b);
            if net(mid) > 0.0 {
                a = mid;
            } else {
                b = mid;
            }
        }
        let level = 0.5 * (a + b);
        let removed: f64 = chunk.iter().map(|d| (d - level).max(0.0).min(cap_gw)).sum();
        let headroom: f64 = chunk.iter().map(|d| (level - d).max(0.0)).sum();
        if headroom <= 0.0 {
            continue;
        }
        for d in chunk.iter_mut() {
            if *d > level {
                *d -= (*d - level).min(cap_gw);
            } else {
                // Returned in proportion to headroom, so the window's
                // total is unchanged to the last MWh.
                *d += (level - *d) * removed / headroom;
            }
        }
    }
    Trace::from_parts(
        demand.start(),
        values.into_iter().map(Power::gigawatts).collect(),
    )
}

/// Add `capacity` of firm imports in every period of `inputs`.
///
/// A CEILING, NOT AN ESTIMATE — see the module docs. The supply is
/// labelled `interconnection-generous` so it is identifiable in any
/// result it appears in, and marked as imports so the engine's import
/// convention accounts for it as such.
///
/// Errors: [`GridError`] if the constructed trace is malformed.
pub fn firm_imports(inputs: &mut RunInputs, capacity: Power) -> Result<(), GridError> {
    let periods = inputs.demand.values().len();
    let trace = Trace::from_parts(inputs.demand.start(), vec![capacity; periods])?;
    inputs.exogenous.push(ExogenousSupply {
        label: "interconnection-generous".to_owned(),
        imports: true,
        reliability: ExogenousReliability::Firm,
        trace,
    });
    Ok(())
}

/// Hours a vehicle's charge may move: noon to noon, so that one night is
/// never split between two windows.
const CHARGING_WINDOW: usize = 48;

/// Perfectly managed charging: each noon-to-noon day's vehicle energy is
/// moved into that day's half-hours with the lowest residual demand
/// (everything else that is drawn, less wind, solar and must-take supply).
///
/// A LIMIT CASE, computed rather than assumed. No plug-in times, charger
/// limits or forecast errors are respected, so no real scheme with a
/// one-day horizon can do better on the shortfall that storage then faces.
/// It replaced an invented overnight block that made shortfalls WORSE
/// (`ev-charging-profile`, December 2026).
///
/// Returns whether there were vehicles to manage, so a caller can tell a
/// granted bookend from a scenario without any.
///
/// Errors: [`GridError`] if a fleet trace is missing or a rebuilt series is
/// malformed.
pub fn managed_charging(zone: &ZoneSpec, inputs: &mut RunInputs) -> Result<bool, GridError> {
    managed_charging_share(zone, inputs, PerUnit::new(1.0))
}

/// As [`managed_charging`], for a `share` of each day's vehicle energy
/// (the scenario's `managed_share`, schema v11). The rest keeps the shape
/// it had and counts among everything else that is drawn, so the managed
/// part is placed around it.
///
/// Errors and return value: as [`managed_charging`].
pub fn managed_charging_share(
    zone: &ZoneSpec,
    inputs: &mut RunInputs,
    share: PerUnit,
) -> Result<bool, GridError> {
    let Some(ev) = &mut inputs.ev else {
        return Ok(false);
    };
    let share = share.value();
    let periods = inputs.demand.len();
    let mut fixed: Vec<f64> = inputs
        .demand
        .values()
        .iter()
        .zip(&ev.total)
        .map(|(demand, vehicles)| (*demand - *vehicles * share).as_gigawatts())
        .collect();
    let mut residual = fixed.clone();
    for entry in &zone.fleet {
        if let Some(cf) = inputs.capacity_factors.get(&entry.technology) {
            for (r, cf) in residual.iter_mut().zip(cf.values()) {
                *r -= entry.capacity_gw.as_gigawatts() * cf.value();
            }
        }
    }
    for supply in &inputs.exogenous {
        for (r, p) in residual.iter_mut().zip(supply.trace.values()) {
            *r -= p.as_gigawatts();
        }
    }

    // Windows start at noon UTC; a horizon starting at midnight opens with
    // a half-day window.
    let first = CHARGING_WINDOW / 2;
    let mut bounds = vec![0, first.min(periods)];
    while bounds.last().is_some_and(|b| *b < periods) {
        let next = bounds.last().copied().unwrap_or(periods) + CHARGING_WINDOW;
        bounds.push(next.min(periods));
    }
    let mut managed = vec![0.0_f64; periods];
    for pair in bounds.windows(2) {
        let window = pair[0]..pair[1];
        let energy: f64 = ev.total[window.clone()]
            .iter()
            .map(|p| (*p * share).as_gigawatts())
            .sum();
        let level = fill_level(&residual[window.clone()], energy);
        for t in window {
            managed[t] = (level - residual[t]).max(0.0);
        }
    }
    for (f, m) in fixed.iter_mut().zip(&managed) {
        *f += m;
    }
    inputs.demand = Trace::from_parts(
        inputs.demand.start(),
        fixed.into_iter().map(Power::gigawatts).collect(),
    )?;
    let managed: Vec<Power> = managed.into_iter().map(Power::gigawatts).collect();
    let unmanaged = 1.0 - share;
    ev.total = ev
        .total
        .iter()
        .zip(&managed)
        .map(|(vehicles, moved)| *vehicles * unmanaged + *moved)
        .collect();
    // The per-segment series describe the unmanaged shape: what is left of it.
    if unmanaged > 0.0 {
        for segment in &mut ev.segments {
            segment.share *= unmanaged;
            for power in &mut segment.electrical {
                *power = *power * unmanaged;
            }
        }
    } else {
        ev.segments.clear();
    }
    ev.managed = Some(ManagedCharging {
        share,
        electrical: managed,
    });
    Ok(true)
}

/// The level at which filling `floor` from below absorbs `volume`.
fn fill_level(floor: &[f64], volume: f64) -> f64 {
    let mut sorted = floor.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mut below = 0.0;
    for (index, value) in sorted.iter().enumerate() {
        below += value;
        let count = (index + 1) as f64;
        let level = (volume + below) / count;
        if sorted.get(index + 1).is_none_or(|next| level <= *next) {
            return level;
        }
    }
    0.0
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use grid_core::time::UtcInstant;

    fn trace(values: &[f64]) -> Trace<Power> {
        Trace::from_parts(
            UtcInstant::parse("2024-01-01T00:00:00Z").unwrap(),
            values.iter().map(|v| Power::gigawatts(*v)).collect(),
        )
        .unwrap()
    }

    fn gw(t: &Trace<Power>) -> Vec<f64> {
        t.values().iter().map(|p| p.as_gigawatts()).collect()
    }

    /// THE DEFINING PROPERTY. Flexibility shifts and never sheds, so
    /// every window's total must be unchanged. If this ever fails, the
    /// bookend is quietly forgiving the pathway some of its demand and
    /// every requirement measured under it is too low.
    #[test]
    fn shifting_conserves_energy_in_every_window() {
        let input = [10.0, 40.0, 12.0, 8.0, 30.0, 5.0, 6.0, 35.0];
        let shifted = shift_load(&trace(&input), 4, Power::gigawatts(20.0)).unwrap();
        let out = gw(&shifted);
        for window in 0..2 {
            let from = window * 4;
            let before: f64 = input[from..from + 4].iter().sum();
            let after: f64 = out[from..from + 4].iter().sum();
            assert!(
                (before - after).abs() < 1e-9,
                "window {window}: {before} in, {after} out"
            );
        }
    }

    /// It must actually flatten: the peak comes down and the trough
    /// comes up. A transform that conserved energy by doing nothing
    /// would pass the test above.
    #[test]
    fn shifting_lowers_the_peak_and_raises_the_trough() {
        let input = [10.0, 40.0, 12.0, 8.0];
        let out = gw(&shift_load(&trace(&input), 4, Power::gigawatts(20.0)).unwrap());
        let before_peak = input.iter().copied().fold(f64::MIN, f64::max);
        let after_peak = out.iter().copied().fold(f64::MIN, f64::max);
        let before_trough = input.iter().copied().fold(f64::MAX, f64::min);
        let after_trough = out.iter().copied().fold(f64::MAX, f64::min);
        assert!(after_peak < before_peak, "{after_peak} !< {before_peak}");
        assert!(
            after_trough > before_trough,
            "{after_trough} !> {before_trough}"
        );
    }

    /// The cap binds: no single half-hour may be relieved by more than
    /// the declared flexibility, however deep the peak.
    #[test]
    fn no_half_hour_is_relieved_by_more_than_the_cap() {
        let input = [5.0, 100.0, 5.0, 5.0];
        let cap = 20.0;
        let out = gw(&shift_load(&trace(&input), 4, Power::gigawatts(cap)).unwrap());
        for (before, after) in input.iter().zip(&out) {
            if after < before {
                assert!(
                    before - after <= cap + 1e-9,
                    "relieved by {} > cap {cap}",
                    before - after
                );
            }
        }
    }

    /// A perfectly flat window has no peak to shave and no trough to
    /// fill, and must be returned untouched rather than perturbed.
    #[test]
    fn a_flat_window_is_left_alone() {
        let input = [20.0, 20.0, 20.0, 20.0];
        let out = gw(&shift_load(&trace(&input), 4, Power::gigawatts(20.0)).unwrap());
        for (before, after) in input.iter().zip(&out) {
            assert!((before - after).abs() < 1e-12);
        }
    }

    /// Filling from below: the volume fits exactly, and the lowest places
    /// fill first.
    #[test]
    fn the_fill_level_absorbs_exactly_the_volume() {
        let floor = [5.0, 1.0, 3.0, 10.0];
        for volume in [0.0, 1.0, 2.0, 6.0, 30.0] {
            let level = fill_level(&floor, volume);
            let filled: f64 = floor.iter().map(|f| (level - f).max(0.0)).sum();
            assert!((filled - volume).abs() < 1e-9, "{volume}: {filled}");
        }
        assert!(fill_level(&floor, 2.0) <= 3.0 + 1e-12);
    }

    /// A zero-length window is a caller error and must be a structured
    /// error, never a panic or a silent no-op (the no-panic rule).
    #[test]
    fn a_zero_window_is_rejected_structurally() {
        let result = shift_load(&trace(&[1.0, 2.0]), 0, Power::gigawatts(1.0));
        assert!(matches!(result, Err(GridError::InvalidRunInputs { .. })));
    }
}
