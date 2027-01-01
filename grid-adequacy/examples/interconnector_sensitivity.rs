//! THE ATTACK: "you caused the shortfall by deleting imports."
//!
//! The committed CCC 2050 scenarios carry 27.938 GW of interconnection
//! at zero availability — Britain modelled as an island. That is the
//! single strongest criticism available against this study, and until
//! it is measured we cannot answer it.
//!
//! This measures it, by supplying imports as a firm exogenous source at
//! a range of availabilities up to the full published capacity. That is
//! DELIBERATELY GENEROUS — more generous than reality allows:
//!
//! - It assumes the exporting market always has the power to spare. A
//!   European cold, still anticyclone is the same weather event on both
//!   sides of every cable; the hours Britain needs imports most are the
//!   hours its neighbours need them too.
//! - It assumes no cable is out. NESO cut interconnector availability
//!   to zero in a recent system event; Montford's own thread notes
//!   their status as "firm" is highly debatable.
//! - It ignores the direction of trade entirely: Britain exports in
//!   surplus hours, and none of that is netted off here.
//!
//! So the numbers below are a CEILING on what interconnection could
//! contribute, not an estimate of what it would. If the pathway still
//! fails with the full 27.938 GW flowing whenever it is short, the
//! attack is answered and the autarky assumption is shown not to be
//! load-bearing.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example interconnector_sensitivity
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use grid_adequacy::{ExogenousSupply, load_run_inputs, run};
use grid_core::scenario::{ExogenousReliability, Scenario};
use grid_core::trace::Trace;
use grid_core::units::{Duration, Power};

/// The published aggregate interconnection in the CCC 2050 fleet, GW.
const PUBLISHED_GW: f64 = 27.938;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");
    let scenario = Scenario::load(&path).expect("scenario loads");
    let base = load_run_inputs(&scenario, &root).expect("inputs load");
    let periods = base.demand.values().len();

    println!("INTERCONNECTOR SENSITIVITY — answering \"you deleted the imports\"\n");
    println!("Published capacity {PUBLISHED_GW} GW, currently modelled at zero.\n");
    println!(
        "  {:<34} {:>14} {:>13} {:>10} {:>9}",
        "imports available", "record GWh", "2010 GWh", "hours 2010", "years/40"
    );

    for fraction in [0.0, 0.25, 0.50, 0.75, 1.00] {
        let mut inputs = base.clone();
        if fraction > 0.0 {
            let gw = PUBLISHED_GW * fraction;
            let trace = Trace::from_parts(base.demand.start(), vec![Power::gigawatts(gw); periods])
                .expect("import trace");
            inputs.exogenous.push(ExogenousSupply {
                label: "interconnection-generous".to_owned(),
                imports: true,
                reliability: ExogenousReliability::Firm,
                trace,
            });
        }
        let result = run(&scenario, &inputs).expect("run completes");

        let dt = Duration::half_hour();
        let mut y2010 = 0.0_f64;
        let mut hours = 0.0_f64;
        let mut short: BTreeMap<i64, bool> = BTreeMap::new();
        for (index, &power) in result.unserved.iter().enumerate() {
            let year = result.timestamp_at(index).civil_date().0;
            let entry = short.entry(year).or_insert(false);
            if power.as_gigawatts() > 0.0 {
                *entry = true;
                if year == 2010 {
                    hours += 0.5;
                }
            }
            if year == 2010 {
                y2010 += (power * dt).as_gigawatt_hours();
            }
        }
        let label = format!(
            "{:>3.0}%  ({:.2} GW, always on)",
            fraction * 100.0,
            PUBLISHED_GW * fraction
        );
        println!(
            "  {label:<34} {:>14.1} {y2010:>13.1} {hours:>10.1} {:>9}",
            result.total_unserved().as_gigawatt_hours(),
            short.values().filter(|v| **v).count()
        );
    }

    println!(
        "\nThe top row is the committed scenario. The bottom row hands the pathway the \
         FULL published interconnection, firm, in every half-hour of forty years, with no \
         outage, no correlated European scarcity and no export obligation. It is a \
         ceiling, not a forecast."
    );
}
