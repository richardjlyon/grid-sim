//! Tier 2 driver, our side (openspec `pypsa-audit-programme` 4.2–4.3):
//! bisect a named dispatchable technology's capacity to the minimum
//! that yields ZERO total unserved energy under the whole-horizon
//! cyclic perfect-foresight LP ([`run_multi_lp`]) — the same
//! candidate-capacity → feasibility → bisect discipline the harness
//! drives PyPSA under (`scripts/pypsa-xval/bisect.py`), so the two
//! requirement figures are like-for-like.
//!
//! Feasibility criterion mirrors `solve::is_feasible`: total unserved
//! ≤ 1e-9 GWh. Bracket: doubling search up from the scenario's declared
//! capacity (or halving down if already feasible at declared), then
//! interval halving to |hi − lo| ≤ max(0.1 GW, 1e-3 × hi) — the
//! `SolveOptions` default tolerances, applied to capacity.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example bisect_backup_lp -- \
//!     scenarios/xval-ccc-2050-2010.toml . low_carbon_dispatchable
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::PathBuf;

use grid_adequacy::{load_multi_zone_inputs, run_multi_lp};
use grid_core::scenario::Scenario;
use grid_core::units::{Energy, Power};

const UNSERVED_FEASIBLE_GWH: f64 = 1e-9;
const ABS_TOL_GW: f64 = 0.1;
const REL_TOL: f64 = 1e-3;
const CAPACITY_CEILING_GW: f64 = 1000.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let scenario_path = PathBuf::from(args.next().expect("arg 1: scenario TOML"));
    let base_dir = PathBuf::from(args.next().expect("arg 2: base dir"));
    let tech = args.next().expect("arg 3: technology id to bisect");

    let scenario = Scenario::load(&scenario_path).expect("scenario loads");
    let inputs = load_multi_zone_inputs(&scenario, &base_dir).expect("inputs load");

    let declared = scenario.zones[0]
        .fleet
        .iter()
        .find(|e| e.technology.as_str() == tech)
        .expect("bisected technology is in the fleet")
        .capacity_gw
        .as_gigawatts();

    let probe = |capacity_gw: f64| -> f64 {
        let mut s = scenario.clone();
        s.zones[0]
            .fleet
            .iter_mut()
            .find(|e| e.technology.as_str() == tech)
            .unwrap()
            .capacity_gw = Power::gigawatts(capacity_gw);
        let result = run_multi_lp(&s, &inputs).expect("LP solves");
        let unserved: Energy = result
            .zones
            .iter()
            .flat_map(|z| z.unserved.iter())
            .fold(Energy::gigawatt_hours(0.0), |acc, &p| {
                acc + p * grid_core::units::Duration::half_hour()
            });
        let gwh = unserved.as_gigawatt_hours();
        println!("probe,{capacity_gw},{gwh}");
        gwh
    };

    println!("column,capacity_gw,unserved_gwh");
    // Bracket the requirement around the declared capacity.
    let (mut lo, mut hi);
    if probe(declared) <= UNSERVED_FEASIBLE_GWH {
        // Declared is feasible: halve down to find an infeasible floor.
        hi = declared;
        lo = declared / 2.0;
        while lo > ABS_TOL_GW && probe(lo) <= UNSERVED_FEASIBLE_GWH {
            hi = lo;
            lo /= 2.0;
        }
        if lo <= ABS_TOL_GW {
            lo = 0.0;
        }
    } else {
        // Declared is infeasible: double up to find a feasible ceiling.
        lo = declared;
        hi = declared * 2.0;
        while probe(hi) > UNSERVED_FEASIBLE_GWH {
            lo = hi;
            hi *= 2.0;
            assert!(
                hi <= CAPACITY_CEILING_GW,
                "no feasible capacity below {CAPACITY_CEILING_GW} GW"
            );
        }
    }
    while (hi - lo) > ABS_TOL_GW.max(REL_TOL * hi) {
        let mid = 0.5 * (lo + hi);
        if probe(mid) <= UNSERVED_FEASIBLE_GWH {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    println!("requirement,{hi},");
    println!("declared,{declared},");
}
