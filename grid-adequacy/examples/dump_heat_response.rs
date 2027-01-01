//! Dump the heating overlay's internals per half-hour, for the two
//! mechanism figures: heat demand against temperature, and the COP
//! collapse against the hours the record spends at each temperature.
//!
//! WHAT THIS IS FOR. The overlay is a stated function of temperature,
//! not a fudge factor, and the study has to be able to show that. Every
//! column below is the model's own working: the temperature it saw, the
//! heat it decided was needed, and the electricity that took. The
//! implied coefficient of performance is `delivered_heat /
//! electricity` and is left to the consumer to divide rather than
//! emitted, so no rounding happens twice.
//!
//! BASIS. `heat_electricity_gw` is GENERATION-SIDE, as it is inside the
//! run: the CCC's consumption-side residential heat electricity grossed
//! for network losses (docs/notes/research-q5-loss-reconciliation.md).
//! `delivered_heat_gw` is THERMAL — heat at the emitter, not
//! electricity. The two are not comparable magnitudes and must never
//! share an axis.
//!
//! ILLUSTRATIVE SHAPE ONLY. No value emitted here is quoted anywhere.
//! The quoted figures come from
//! `grid-adequacy/tests/acceptance_montford_2010.rs`, and the overlay's
//! calibration target — the CCC's own 140.091 TWh consumption-side — is
//! verified in `examples/heated_calibration.rs`. This dump exists so a
//! reader can SEE the mechanism those tests pin.
//!
//! `ev_gw` travels alongside because it is driven by the SAME
//! temperature trace: the covariance between cold heat demand and cold
//! vehicle demand is physical, not assumed, and a figure that showed
//! heating alone would hide half of what the cold does.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_heat_response > heat-response.csv
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use grid_adequacy::load_run_inputs;
use grid_core::scenario::Scenario;
use grid_core::trace::load_temperature_trace_c;
use grid_core::units::Power;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let scenario = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");
    let inputs = load_run_inputs(&scenario, &root).expect("inputs load");

    let heating = inputs
        .heating
        .as_ref()
        .expect("the heated scenario declares a heating portfolio");

    // The same temperature trace the overlay was computed from, read
    // the same way `load_run_inputs` reads it, so the column below is
    // the temperature the model actually saw and not a second reading
    // of the weather that might differ.
    let spec = scenario.zones[0]
        .demand
        .heating
        .as_ref()
        .expect("heating spec present");
    let t_pop = load_temperature_trace_c(
        &root.join(&spec.temperature_trace.path),
        &spec.temperature_trace.column,
    )
    .expect("temperature trace loads");

    // The overlay's series are horizon-aligned; the temperature trace
    // covers the whole record and may start earlier. Offset by the gap
    // rather than assuming they share an index.
    let offset = t_pop
        .values()
        .len()
        .checked_sub(heating.electrical_total.len())
        .expect("temperature record covers the horizon");

    let ev_total: Option<&Vec<Power>> = inputs.ev.as_ref().map(|overlay| &overlay.total);

    println!("timestamp,t_pop_c,delivered_heat_gw,heat_electricity_gw,ev_gw");
    for index in 0..heating.electrical_total.len() {
        let ev = ev_total.map_or(0.0, |series| series[index].as_gigawatts());
        println!(
            "{},{:.3},{:.6},{:.6},{ev:.6}",
            heating.start.plus_periods(index as i64),
            t_pop.values()[index + offset].as_celsius(),
            heating.delivered_heat[index].as_gigawatts(),
            heating.electrical_total[index].as_gigawatts(),
        );
    }
}
