//! How much dispatchable plant would the CCC 2050 fleet need to serve
//! every half-hour of the weather record?
//!
//! WHY THIS IS A SOLVE AND NOT A SUBTRACTION. The obvious answer is to
//! read the deepest shortfall off the record and add it to the existing
//! fleet. That is wrong in a knowable direction: extra firm capacity
//! changes the dispatch. Storage that was being emptied to cover a
//! deficit is no longer drained, so it arrives at the next deficit with
//! charge it did not have before, and the requirement lands BELOW the
//! naive sum. The only way to know by how much is to run it.
//!
//! So this bisects the `low_carbon_dispatchable` capacity until the
//! forty-year run sheds nothing, re-running the full 701,280-period
//! dispatch at each step.
//!
//! WHAT THE ANSWER MEANS, AND WHAT IT DOES NOT. The added plant
//! inherits this scenario's encoding of the deep backup: no fuel chain,
//! no fuel cost, no supply constraint, available in every period. It is
//! therefore the SMALLEST fleet that could work under assumptions
//! generous to the pathway, not a construction estimate. A real fleet
//! carrying outages, a fuel limit or a supply chain needs more.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example solve_backup_capacity
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::PathBuf;

use grid_adequacy::{load_run_inputs, run};
use grid_core::scenario::Scenario;
use grid_core::units::Power;

const BACKUP: &str = "low_carbon_dispatchable";

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let base = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");

    let published = base.zones[0]
        .fleet
        .iter()
        .find(|u| u.technology.as_str() == BACKUP)
        .expect("the fleet carries low_carbon_dispatchable")
        .capacity_gw
        .as_gigawatts();

    // Unserved energy, GWh across the record, at a given backup capacity.
    let unserved_at = |capacity_gw: f64| -> f64 {
        let mut scenario = base.clone();
        for unit in &mut scenario.zones[0].fleet {
            if unit.technology.as_str() == BACKUP {
                unit.capacity_gw = Power::gigawatts(capacity_gw);
            }
        }
        let inputs = load_run_inputs(&scenario, &root).expect("inputs load");
        run(&scenario, &inputs)
            .expect("run completes")
            .total_unserved()
            .as_gigawatt_hours()
    };

    println!("capacity_gw,unserved_gwh");
    let at_published = unserved_at(published);
    println!("{published:.2},{at_published:.1}");

    // Bracket: the deepest half-hourly shortfall is an upper bound on
    // the extra plant needed, since serving it removes that period's
    // deficit outright and can only help every other period.
    let (mut lo, mut hi) = (published, published + 200.0);
    let at_hi = unserved_at(hi);
    println!("{hi:.2},{at_hi:.1}");
    assert!(
        at_hi <= 0.5,
        "200 GW of extra plant still sheds {at_hi:.1} GWh"
    );

    // 20 halvings takes a 200 GW bracket to under 0.2 GW.
    for _ in 0..20 {
        let mid = 0.5 * (lo + hi);
        let shed = unserved_at(mid);
        println!("{mid:.2},{shed:.1}");
        if shed > 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }

    let required = hi;
    eprintln!(
        "\nsmallest deep-backup fleet that sheds nothing: {required:.1} GW \
         ({:.1} GW more than the published {published:.2} GW, a factor of {:.2})",
        required - published,
        required / published
    );
    eprintln!(
        "the added plant is {:.1} GW of firm capacity with unlimited free fuel — \
         a floor, not a construction estimate",
        required - published
    );

    // What that fleet would then be doing: energy, load factor, and the
    // hydrogen it implies at this model's 55% turbine efficiency.
    let mut solved = base.clone();
    for unit in &mut solved.zones[0].fleet {
        if unit.technology.as_str() == BACKUP {
            unit.capacity_gw = Power::gigawatts(required);
        }
    }
    let inputs = load_run_inputs(&solved, &root).expect("inputs load");
    let result = run(&solved, &inputs).expect("run completes");
    let series = result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present");
    let twh_per_year =
        grid_adequacy::RunResult::total_energy(&series.power).as_gigawatt_hours() / 1000.0 / 40.0;
    eprintln!(
        "at {required:.1} GW it generates {twh_per_year:.1} TWh/yr, a load factor of {:.1}%, \
         implying {:.0} TWh/yr of hydrogen at 55% turbine efficiency",
        100.0 * twh_per_year * 1000.0 / (required * 8766.0),
        twh_per_year / 0.55
    );
}
