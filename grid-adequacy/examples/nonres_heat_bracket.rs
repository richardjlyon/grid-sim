//! How much does the missing NON-RESIDENTIAL heat matter?
//!
//! The heated CCC 2050 scenario makes only RESIDENTIAL heat respond to
//! temperature, because residential heat electricity is the only figure
//! the CCC publishes separately (140.091 TWh at 2050). Commercial and
//! public buildings keep the flat 2024 shape, so their heating never
//! feels a cold snap. That omission runs one way: it understates the
//! cold-year peak.
//!
//! The CCC does not publish the quantity, so this cannot be a number.
//! It is a BRACKET, and both ends are anchored on published figures:
//!
//! - **FLOOR, 19.99 TWh.** The CCC's own `Energy: additional gross
//!   demand electricity` for non-residential low-carbon heating at 2050
//!   (air-to-water heat pumps +10.75, district heat networks +10.88,
//!   air-to-air −2.19, resistive +0.56). This is a CHANGE against the
//!   CCC's baseline, not a level, so the true level cannot be below it.
//! - **CEILING, 72.06 TWh.** What non-residential heat would be if
//!   commercial and public buildings spent the same share of their
//!   electricity on heat as homes do: homes are 140.091 of 234.709 TWh
//!   = 59.69%, applied to the non-residential total of 120.731 TWh
//!   (commercial 92.659 + public 28.072). Certainly too high — offices
//!   and shops carry far more lighting, IT and refrigeration per unit
//!   of heat — which is what makes it a ceiling.
//! - **MIDPOINT, 46.03 TWh**, carrying no claim beyond being between
//!   the two.
//!
//! Each case moves that much electricity out of the flat remainder and
//! into the heating overlay, grossed for network losses on the same
//! basis as everything else, and re-calibrates the heat quantum.
//!
//! TWO DECLARED SIMPLIFICATIONS, both adequacy-FAVOURABLE:
//!
//! 1. The non-residential heat is given the RESIDENTIAL portfolio. The
//!    CCC's non-residential mix is more heat-network-weighted (22% of
//!    non-residential heat by 2040, against 9% residential) and carries
//!    less direct electric resistance. Less resistance means MORE
//!    temperature sensitivity, so borrowing the residential mix
//!    understates the peak.
//! 2. No separate occupancy profile. Commercial heating is more
//!    sharply diurnal than domestic, so a flat degree-hour treatment
//!    again understates the daily peak.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example nonres_heat_bracket
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::{Duration, Energy, Power};

/// CCC residential heat electricity at 2050, TWh (consumption-side).
const RESIDENTIAL_HEAT_TWH: f64 = 140.091;
/// CCC firm demand at 2050, TWh (consumption-side).
const FIRM_DEMAND_TWH: f64 = 692.025;
/// The generation-side gross-up: 767.8308 / 692.025 (see the scenario
/// header and `heated_calibration`).
const LOSS_UPLIFT: f64 = 767.8308 / FIRM_DEMAND_TWH;
/// Measured total of the 2024 demand trace, TWh.
const TRACE_2024_TWH: f64 = 261.8258865;
/// The committed quantum at zero non-residential heat.
const BASE_QUANTUM_TWH: f64 = 342.8447;
/// Whole-economy ambient heat at 2050, TWh (CB7 sheet `10.4` row 104).
const ECONOMY_AMBIENT_HEAT_TWH: f64 = 176.76;
/// Industrial heat-pump heat output at 2050, TWh (CB7 sheet `7.3.3`
/// row 22 — label says capacity, unit says TWh).
const INDUSTRIAL_HP_HEAT_TWH: f64 = 53.83;

const CASES: [(&str, f64); 4] = [
    ("residential only (committed)", 0.0),
    ("floor: CCC added non-res", 19.99),
    ("midpoint", 46.03),
    ("ceiling: residential heat share", 72.06),
];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");
    let template = Scenario::load(&path).expect("heated scenario loads");
    let dt = Duration::half_hour();

    println!(
        "Non-residential heat bracket, CCC 2050 fleet, 1985-2024\n\
         (all cases generation-side; loss uplift {LOSS_UPLIFT:.6})\n"
    );
    println!(
        "  {:<32} {:>9} {:>10} {:>11} {:>12} {:>10}",
        "case", "extra TWh", "2010 peak", "record peak", "2010 short", "ambient"
    );

    for (label, extra_twh) in CASES {
        let mut scenario = template.clone();
        let heat_consumption = RESIDENTIAL_HEAT_TWH + extra_twh;
        let non_heat_consumption = FIRM_DEMAND_TWH - heat_consumption;

        scenario.zones[0].demand.annual_scale = non_heat_consumption * LOSS_UPLIFT / TRACE_2024_TWH;
        let quantum = BASE_QUANTUM_TWH * heat_consumption / RESIDENTIAL_HEAT_TWH;
        scenario.zones[0]
            .demand
            .heating
            .as_mut()
            .expect("heating overlay")
            .delivered_heat_twh = Energy::gigawatt_hours(quantum * 1000.0);

        let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
        let result = run(&scenario, &inputs).expect("run completes");

        let mut record_peak = Power::gigawatts(0.0);
        let mut peak_2010 = Power::gigawatts(0.0);
        for (index, &power) in inputs.demand.values().iter().enumerate() {
            if power > record_peak {
                record_peak = power;
            }
            let (year, _, _) = result.timestamp_at(index).civil_date();
            if year == 2010 && power > peak_2010 {
                peak_2010 = power;
            }
        }
        let mut short_2010 = 0.0_f64;
        for (index, &power) in result.unserved.iter().enumerate() {
            let (year, _, _) = result.timestamp_at(index).civil_date();
            if year == 2010 {
                short_2010 += (power * dt).as_gigawatt_hours();
            }
        }

        // The CCC's own consistency check: ambient heat lifted by these
        // heat pumps, on a consumption-side basis, against the whole
        // economy's published ambient-heat flow.
        let scop = inputs
            .heating
            .as_ref()
            .expect("overlay")
            .seasonal_cop()
            .expect("draws electricity");
        let ambient = heat_consumption * (scop - 1.0);

        println!(
            "  {label:<32} {extra_twh:>9.2} {:>9.2} {:>10.2} {:>11.1} {ambient:>9.1}",
            peak_2010.as_gigawatts(),
            record_peak.as_gigawatts(),
            short_2010,
        );
    }

    println!(
        "\nColumns: peaks in GW; 2010 short in GWh; ambient = heat lifted from air and \
         ground by these heat pumps, TWh, consumption-side."
    );

    // The finding this table forces into the open.
    let headroom = ECONOMY_AMBIENT_HEAT_TWH - INDUSTRIAL_HP_HEAT_TWH * (1.0 - 1.0 / 3.0);
    println!(
        "\nCONSISTENCY WARNING. The CCC puts the WHOLE ECONOMY's ambient heat at \
         {ECONOMY_AMBIENT_HEAT_TWH} TWh in 2050, and separately puts industrial heat-pump \
         output at {INDUSTRIAL_HP_HEAT_TWH} TWh — which at a COP of 3 lifts about \
         {:.0} TWh of that, leaving roughly {headroom:.0} TWh for ALL buildings. At our \
         calibrated efficiency, residential heat ALONE lifts {:.1} TWh. So the CCC's own \
         published flows leave little or no room for non-residential building heat pumps \
         at this efficiency. Either its implied building-heat efficiency is lower than our \
         COP curves give, or the 176.76 TWh flow does not carry the meaning taken from it, \
         or the published figures are not mutually consistent. This is a finding about the \
         CCC's dataset and must be reported as one, not silently absorbed.",
        INDUSTRIAL_HP_HEAT_TWH * (1.0 - 1.0 / 3.0),
        RESIDENTIAL_HEAT_TWH * 1.1831,
    );
}
