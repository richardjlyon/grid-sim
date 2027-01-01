//! Calibrate the CCC 2050 heating overlay onto the CCC's own electricity.
//!
//! The problem this solves. Our heating overlay is parameterised on
//! DELIVERED HEAT in TWh. The CCC publishes no delivered-heat figure for
//! buildings at any year, and no coefficient of performance for any
//! technology at any temperature. It publishes only the ELECTRICITY —
//! 140.091 TWh of residential heat electricity at 2050 (Q1,
//! `docs/notes/research-q1-ccc-heat-decomposition.md`). So rather than
//! invent an efficiency the CCC declined to publish, we use its
//! electricity as a CONSTRAINT and solve for the heat quantum that
//! reproduces it.
//!
//! Why one division and not a search: at a fixed portfolio and a fixed
//! temperature record the overlay's electrical draw is exactly linear in
//! `delivered_heat_twh` — the COP at each period depends on temperature
//! alone, never on load. So the quantum that hits the target is the
//! trial quantum times the ratio of target to trial output. The example
//! computes it that way and then VERIFIES by re-running at the answer.
//!
//! The published gate (Q1 section 4, step 4). CB7 Charts-and-data sheet
//! `10.4` row 104 puts the whole economy's ambient heat at 176.76 TWh in
//! 2050. Residential delivered heat therefore cannot exceed
//! 140.091 + 176.76 = 316.85 TWh, and cannot be below 140.091 (no
//! efficiency is under 1). Equivalently the implied residential
//! system-average seasonal efficiency lies in [1.00, 2.26]. A calibrated
//! quantum outside that bracket contradicts the CCC's own Sankey and is
//! a stop, not a result.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example heated_calibration
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use grid_adequacy::load_run_inputs;
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Energy};

/// The CCC's published residential heat electricity at 2050, TWh:
/// `Heat in existing homes` 108.814 + `Heat in new homes` 31.277,
/// CB7 full dataset sheet `Subsector-level data`, rows 29615 and 30343,
/// Balanced Pathway / United Kingdom / `Energy: gross demand
/// electricity` / 2050. TRANSCRIBED, then added.
///
/// **CONSUMPTION-SIDE** — at the meter, before network losses. This is
/// the figure the published efficiency gate is anchored on, and it
/// never moves.
const CCC_HEAT_ELECTRICITY_TWH: f64 = 140.091;

/// The heat electricity the overlay must actually draw, TWh —
/// **GENERATION-SIDE**, i.e. what the fleet has to produce for
/// [`CCC_HEAT_ELECTRICITY_TWH`] to arrive at the meter.
///
/// Derivation (docs/notes/research-q5-loss-reconciliation.md; the
/// mechanism is the interim one sanctioned by the `network-losses`
/// change, which supersedes it without moving the numbers):
///
/// - Losses at 2050 are 85.555 TWh on 866.58 TWh of supply, 9.873%.
/// - They are apportioned between firm demand and surplus electrolysis
///   in proportion to consumption: firm demand is 692.025 of 781.025
///   TWh consumed, so it carries 88.6047% of the losses = 75.8058 TWh,
///   giving a firm-demand target of 767.8308 TWh.
/// - Within firm demand, heat carries its own share pro rata:
///   140.091/692.025 x 75.8058 = 15.3458 TWh.
///
/// Losses are charged to heat as well as to everything else on purpose.
/// Charging them only to the flat non-heat base would leave losses
/// unable to rise in the cold hours when heat load spikes — which is
/// precisely the wrong place to get it wrong.
const TARGET_ELECTRICITY_TWH: f64 = 155.4368;

/// Whole calendar years in the 1985-2024 horizon.
const RECORD_YEARS: f64 = 40.0;

/// Published bracket on the implied residential seasonal efficiency
/// (heat delivered ÷ electricity drawn): at least 1.0, and at most
/// 1 + 176.76/140.091 = 2.262 if residential heat pumps lifted every
/// joule of ambient heat in the entire 2050 economy.
///
/// Anchored on the CONSUMPTION-SIDE figure, deliberately: 176.76 TWh of
/// ambient heat is the CCC's own meter-side quantity, so pairing it
/// with the grossed-up target would tighten the ceiling to 2.14 and
/// reject an efficiency the CCC's own numbers permit. The gross-up
/// cancels in the ratio anyway — the overlay's heat and its electricity
/// are both raised by the same factor — so the measured efficiency is
/// unchanged by it and remains directly comparable to this bracket.
const SCOP_FLOOR: f64 = 1.0;
const SCOP_CEILING: f64 = 1.0 + 176.76 / CCC_HEAT_ELECTRICITY_TWH;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");

    let trial = annual_electricity_twh(&root, &path);
    let quantum = quantum_in_file(&path);
    println!("CCC 2050 heating overlay, 1985-2024 ({RECORD_YEARS:.0} weather years)\n");
    println!("  trial quantum in the file        {quantum:>12.4} TWh delivered heat");
    println!("  its record-mean annual draw      {trial:>12.6} TWh electricity");

    let calibrated = quantum * TARGET_ELECTRICITY_TWH / trial;
    let scop = calibrated / TARGET_ELECTRICITY_TWH;
    println!("  target (generation-side)         {TARGET_ELECTRICITY_TWH:>12.4} TWh electricity");
    println!(
        "    = CCC meter-side               {CCC_HEAT_ELECTRICITY_TWH:>12.4} + \
         {:.4} network losses",
        TARGET_ELECTRICITY_TWH - CCC_HEAT_ELECTRICITY_TWH
    );
    println!("\n  CALIBRATED delivered_heat_twh  = {calibrated:.4}");
    println!("  implied seasonal efficiency    = {scop:.4} (as-delivered, over the record)");
    println!("  published bracket              = [{SCOP_FLOOR:.2}, {SCOP_CEILING:.2}]");

    if !(SCOP_FLOOR..=SCOP_CEILING).contains(&scop) {
        println!(
            "\n  STOP: the calibrated quantum implies an efficiency outside the CCC's own \
             published bracket. This contradicts CB7 figure 10.4 and must be resolved \
             upstream, not recorded."
        );
        std::process::exit(1);
    }
    println!("  gate: PASS");

    if (quantum - calibrated).abs() / calibrated < 1e-6 {
        println!("\n  The scenario file already carries the calibrated quantum.");
    } else {
        println!(
            "\n  The scenario file carries a trial quantum. Set delivered_heat_twh = \
             {calibrated:.4} and re-run this example; it should then report the value \
             already in place and an annual draw of {TARGET_ELECTRICITY_TWH:.4} TWh."
        );
    }
}

/// The overlay's record-mean annual electrical draw, TWh, for the
/// scenario exactly as written on disk.
fn annual_electricity_twh(root: &Path, path: &Path) -> f64 {
    let scenario = Scenario::load(path).expect("heated scenario loads");
    let inputs = load_run_inputs(&scenario, root).expect("inputs load");
    let overlay = inputs
        .heating
        .as_ref()
        .expect("the heated scenario declares a heating overlay");
    let dt = Duration::half_hour();
    let total: Energy = overlay
        .electrical_total
        .iter()
        .fold(Energy::gigawatt_hours(0.0), |acc, &p| acc + p * dt);
    total.as_gigawatt_hours() / 1000.0 / RECORD_YEARS
}

/// The `delivered_heat_twh` the file currently declares.
fn quantum_in_file(path: &Path) -> f64 {
    let scenario = Scenario::load(path).expect("heated scenario loads");
    scenario.zones[0]
        .demand
        .heating
        .as_ref()
        .expect("the heated scenario declares a heating overlay")
        .delivered_heat_twh
        .as_gigawatt_hours()
        / 1000.0
}
