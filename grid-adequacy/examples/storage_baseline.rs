//! Print the storage plausibility diagnostics for every committed
//! scenario — the baseline against which the other `montford-2010`
//! changes are watched landing.
//!
//! Each of `lcd-fuel-budget`, `network-losses` and `asymmetric-storage`
//! will move storage behaviour substantially, and the point of the
//! `storage-diagnostics` change is that they should be *observed* doing
//! so rather than inferred. Re-run this after each and diff.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example storage_baseline
//! ```
//!
//! Why an example and not `grid-cli run`: the CLI prices every run whose
//! scenario declares a `[pricing]` block, and pricing refuses a period
//! that has unserved energy but no SRMC-bearing technology to bound its
//! price. The CCC 2050 scenario has both, so it cannot currently be run
//! through the CLI at all — a pre-existing gap, recorded here rather
//! than worked around silently. This harness runs the engine directly
//! and never prices.

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use grid_adequacy::{
    StoreDiagnostics, diagnose_storage, load_multi_zone_inputs, load_run_inputs,
    residual_demand_bins, run, run_multi,
};
use grid_core::scenario::Scenario;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root.join("scenarios"))
        .expect("scenarios/ is readable")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    paths.sort();

    println!("# Storage diagnostics baseline");
    println!();
    println!("Every committed scenario, run through the engine directly.");
    println!();

    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        println!("## {name}");
        match report(&path, &root) {
            Ok(()) => {}
            Err(reason) => println!("  SKIPPED: {reason}"),
        }
        println!();
    }
}

fn report(path: &Path, root: &Path) -> Result<(), String> {
    let scenario = Scenario::load(path).map_err(|e| e.to_string())?;
    if scenario.zones.len() > 1 {
        let inputs = load_multi_zone_inputs(&scenario, root).map_err(|e| e.to_string())?;
        let result = run_multi(&scenario, &inputs).map_err(|e| e.to_string())?;
        for zone in &result.zones {
            let spec = scenario
                .zones
                .iter()
                .find(|z| z.id == zone.id)
                .ok_or_else(|| format!("no spec for zone {}", zone.id))?;
            println!("  zone {}", zone.id);
            print_stores(spec, &zone.result)?;
        }
        return Ok(());
    }
    let inputs = load_run_inputs(&scenario, root).map_err(|e| e.to_string())?;
    let result = run(&scenario, &inputs).map_err(|e| e.to_string())?;
    print_stores(&scenario.zones[0], &result)?;
    let bins = residual_demand_bins(&result).map_err(|e| e.to_string())?;
    for bin in &bins.bins {
        println!(
            "    residual demand {:<14} {:>4} events, {:>9.3} TWh, storage met {:>7.3}%",
            bin.label,
            bin.events,
            bin.residual_demand.as_gigawatt_hours() / 1000.0,
            bin.storage_share * 100.0,
        );
    }
    Ok(())
}

fn print_stores(
    zone: &grid_core::scenario::ZoneSpec,
    result: &grid_adequacy::RunResult,
) -> Result<(), String> {
    let diagnostics = diagnose_storage(zone, result).map_err(|e| e.to_string())?;
    if diagnostics.stores.is_empty() {
        println!("    (no stores)");
        return Ok(());
    }
    println!(
        "    horizon {:.2} calendar years, {} periods",
        diagnostics.horizon_years,
        result.periods()
    );
    for store in &diagnostics.stores {
        print_store(store);
    }
    Ok(())
}

fn print_store(store: &StoreDiagnostics) {
    println!(
        "    {:<16} {:>7.2} GW / {:>8.1} GWh  {:>7.2} cycles/yr  discharged {:>8.3} TWh",
        store.label,
        store.power_rating.as_gigawatts(),
        store.energy_capacity.as_gigawatt_hours(),
        store.full_equivalent_cycles_per_year,
        store.discharged.as_gigawatt_hours() / 1000.0,
    );
    println!(
        "      {}",
        if store.never_binding {
            store.verdict().as_sentence().to_owned()
        } else {
            format!(
                "state of charge limited discharge in {} periods",
                store.periods_soc_limited_discharge
            )
        }
    );
    println!(
        "      SoC min {:.2} GWh (period {}), max {:.2} GWh; full while curtailing in {} periods",
        store.min_soc.as_gigawatt_hours(),
        store.min_soc_period,
        store.max_soc.as_gigawatt_hours(),
        store.periods_full_during_curtailment,
    );
    println!(
        "      initial SoC {:.2} GWh ({})",
        store.initial_soc.as_gigawatt_hours(),
        if store.initial_soc_declared {
            "declared"
        } else {
            "defaulted to full"
        }
    );
    if store.initial_state_dominates {
        println!("      FLAG: initial state dominates — the horizon cannot fill this store");
    }
    if store.horizon_bounded {
        println!("      FLAG: minimum at the horizon end — bounded by the run, not the physics");
    }
    if let Some(work) = &store.realised_work {
        println!(
            "      realised depth {:.2} GWh ({:.2}% of capacity); by band \
             diurnal {:.2} / synoptic {:.2} / seasonal {:.2} / inter-annual {:.2} GWh",
            work.depth.as_gigawatt_hours(),
            100.0 * work.depth.as_gigawatt_hours() / store.energy_capacity.as_gigawatt_hours(),
            work.bands[0].depth.as_gigawatt_hours(),
            work.bands[1].depth.as_gigawatt_hours(),
            work.bands[2].depth.as_gigawatt_hours(),
            work.bands[3].depth.as_gigawatt_hours(),
        );
    }
}
