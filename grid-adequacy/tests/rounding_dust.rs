//! R3-m3: a half-hour is short only above the one-kilowatt threshold.
//! Rounding dust below it is not a shortfall.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use grid_adequacy::result::RunResult;
use grid_core::time::UtcInstant;
use grid_core::units::Power;

fn result_with_unserved(gw: &[f64]) -> RunResult {
    RunResult {
        start: UtcInstant::parse("2050-01-01T00:00:00Z").unwrap(),
        demand: vec![],
        renewables: vec![],
        exogenous: vec![],
        thermal: vec![],
        stores: vec![],
        curtailment: vec![],
        unserved: gw.iter().map(|&g| Power::gigawatts(g)).collect(),
    }
}

#[test]
fn dust_below_one_kilowatt_is_not_a_short_half_hour() {
    // Dust, exactly the threshold, a real kilowatt and more, a real gap.
    let run = result_with_unserved(&[0.0, 1e-9, 5e-7, 1e-6, 2e-6, 0.3]);
    assert_eq!(run.periods_short(), 2);
}
