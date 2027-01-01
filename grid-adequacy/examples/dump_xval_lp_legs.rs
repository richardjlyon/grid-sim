//! Dump the perfect-foresight LP legs of a scenario for the PyPSA
//! cross-validation harness (openspec `pypsa-benchmark`, group 3).
//!
//! Runs BOTH whole-horizon LP objectives on the scenario and writes one
//! half-hourly dispatch CSV per leg:
//!
//! - `lp_min_unserved_<zone>.csv` — [`run_multi_lp`], the feasibility
//!   oracle (min unserved + the storage cycling tie-break). It writes
//!   unserved energy only (F-16): that run does not determine which plant
//!   ran, what was curtailed or what the stores did, so none of that is
//!   written for this leg.
//! - `lp_min_curtailment.csv` — [`run_multi_lp_min_curtailment`], the
//!   least-waste economic dispatch.
//! - `lp_min_cost.csv` — [`run_multi_lp_min_cost`], SRMC-priced cost
//!   dispatch: PyPSA's own question on the same inputs, so this is the
//!   sharp LP-vs-LP leg for per-technology dispatch and storage duty
//!   (findings F1/F6). Emitted only when the scenario has a `[pricing]`
//!   block.
//!
//! Both legs use the CYCLIC storage boundary (`solver-parity` D1 —
//! PyPSA's `e_cyclic` like-for-like). Columns carry the same shortest
//! round-trip float formatting as the PyPSA export (`Display` on f64),
//! so nothing is quantised on the way out.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example dump_xval_lp_legs -- \
//!     scenarios/gb-2024-reference.toml . scripts/pypsa-xval/output/lp-legs
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::fmt::Write as _;
use std::path::PathBuf;

use grid_adequacy::{
    LeastUnserved, MultiZoneInputs, MultiZoneRunResult, load_multi_zone_inputs,
    load_pricing_inputs, run_multi_lp, run_multi_lp_min_cost, run_multi_lp_min_curtailment,
};
use grid_core::scenario::Scenario;

fn main() {
    let mut args = std::env::args().skip(1);
    let scenario_path = PathBuf::from(args.next().expect("arg 1: scenario TOML"));
    let base_dir = PathBuf::from(args.next().expect("arg 2: base dir"));
    let out_dir = PathBuf::from(args.next().expect("arg 3: output dir"));

    let scenario = Scenario::load(&scenario_path).expect("scenario loads");
    let inputs = load_multi_zone_inputs(&scenario, &base_dir).expect("inputs load");
    std::fs::create_dir_all(&out_dir).expect("output dir");

    // The least-unserved leg: unserved energy only.
    let least = run_multi_lp(&scenario, &inputs).expect("min-unserved LP solves");
    for (zone_index, zone) in least.zones.iter().enumerate() {
        let csv = unserved_csv(&inputs, &least, zone_index);
        let path = out_dir.join(format!("lp_min_unserved_{}.csv", zone.id));
        std::fs::write(&path, csv).expect("write CSV");
        println!("wrote {} (unserved energy only)", path.display());
    }

    let mut legs = vec![(
        "lp_min_curtailment",
        run_multi_lp_min_curtailment(&scenario, &inputs).expect("min-curtailment LP solves"),
    )];
    // The min-cost leg (PyPSA's own question) needs the scenario's
    // [pricing] block; a scenario without one gets the two legs above.
    if let Some(spec) = &scenario.pricing {
        let pricing = load_pricing_inputs(&scenario, spec, &base_dir).expect("pricing inputs load");
        legs.push((
            "lp_min_cost",
            run_multi_lp_min_cost(&scenario, &inputs, &pricing).expect("min-cost LP solves"),
        ));
    }

    for (name, result) in legs {
        for (zone_index, zone) in result.zones.iter().enumerate() {
            let csv = zone_csv(&inputs, &result, zone_index);
            let path = out_dir.join(format!("{name}_{}.csv", zone.id));
            std::fs::write(&path, csv).expect("write CSV");
            println!("wrote {}", path.display());
        }
    }
}

/// One zone's half-hourly unserved energy as CSV (unserved energy only: the
/// least-unserved run does not determine anything else), floats
/// shortest-round-trip.
fn unserved_csv(inputs: &MultiZoneInputs, result: &LeastUnserved, zone_index: usize) -> String {
    let zone = &result.zones[zone_index];
    let demand_trace = &inputs.zones[zone_index].inputs.demand;
    let mut out = String::from("timestamp,unserved\n");
    for (t, unserved) in zone.unserved.iter().enumerate() {
        let _ = writeln!(
            out,
            "{},{}",
            demand_trace.timestamp_at(t).expect("timestamp"),
            unserved.as_gigawatts()
        );
    }
    out
}

/// One zone's half-hourly dispatch as CSV, floats shortest-round-trip.
fn zone_csv(inputs: &MultiZoneInputs, result: &MultiZoneRunResult, zone_index: usize) -> String {
    let zone = &result.zones[zone_index];
    let r = &zone.result;
    let demand_trace = &inputs.zones[zone_index].inputs.demand;

    let mut header = String::from("timestamp,demand");
    for s in &r.renewables {
        let _ = write!(header, ",{}", s.tech);
    }
    for s in &r.exogenous {
        let _ = write!(header, ",exo-{}", s.label);
    }
    for s in &r.thermal {
        let _ = write!(header, ",{}", s.tech);
    }
    for s in &r.stores {
        let _ = write!(
            header,
            ",{l}-charge,{l}-discharge,{l}-soc",
            l = s.label.as_str()
        );
    }
    header.push_str(",curtailment,unserved\n");

    let mut out = header;
    for t in 0..r.demand.len() {
        let _ = write!(
            out,
            "{},{}",
            demand_trace.timestamp_at(t).expect("timestamp"),
            r.demand[t].as_gigawatts()
        );
        for s in &r.renewables {
            let _ = write!(out, ",{}", s.power[t].as_gigawatts());
        }
        for s in &r.exogenous {
            let _ = write!(out, ",{}", s.power[t].as_gigawatts());
        }
        for s in &r.thermal {
            let _ = write!(out, ",{}", s.power[t].as_gigawatts());
        }
        for s in &r.stores {
            let _ = write!(
                out,
                ",{},{},{}",
                s.charge[t].as_gigawatts(),
                s.discharge[t].as_gigawatts(),
                s.soc[t].as_gigawatt_hours()
            );
        }
        let _ = writeln!(
            out,
            ",{},{}",
            r.curtailment[t].as_gigawatts(),
            r.unserved[t].as_gigawatts()
        );
    }
    out
}
