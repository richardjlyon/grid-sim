//! # grid-cli — research CLI
//!
//! Responsibilities per ADR-1 and ADR-11 (`docs/02-architecture.md`): the
//! phase-one research instrument. Subcommands per docs/06: `run`, `sweep`,
//! `solve`, `validate`, `fetch-data`, `plot`, `stability`.
//!
//! Stage 0 implemented `validate` (scenario parse check, plus `--summary`
//! for the demo artefact). Stage 1 implements `run` (chronological
//! dispatch; see the [`run`] module) and `plot` (the monthly-mix demo
//! chart; see the [`plot`] module). Stage 2 extends `run` with the
//! pricing outputs and implements `sweep wind-capacity` (the Module 1
//! demo artefact). Stage 4 implements the generic sweep runner
//! (`sweep grid`), the Q4 per-year batch (`sweep per-year`) and the
//! Module 3(c) decomposition chart (`plot decomposition`) — see the
//! [`sweep`] and [`plot`] modules. `fetch-data` builds the local data
//! pack (the Rust port of the provisional Python builders — see the
//! [`fetchdata`] module). Stage 6 adds `stability` (swing-equation
//! event runner + minimum-inertia hour finder — see the [`stability`]
//! module; docs/06 subcommand list updated and ratified 2026-07-03).
//!
//! Exit codes (docs/06): 0 success, 1 model infeasibility (`solve` and
//! `fetch-data`, via `solve::Failure::exit_code`),
//! 2 usage/scenario error. This is the process top level: `unwrap`/
//! `expect` and direct exits are permitted here (docs/06), and it is the
//! one layer allowed to read the wall clock for output timestamps (ADR-5).

mod engine_version;
mod export;
mod fetchdata;
mod plot;
mod provenance;
mod run;
mod solve;
mod stability;
mod sweep;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use grid_core::GridError;
use grid_core::scenario::Scenario;
use grid_core::trace::{load_per_unit_trace, load_power_trace_mw_concat};

/// grid-sim: GB electricity system simulator (energy adequacy + system
/// stability).
#[derive(Parser)]
#[command(name = "grid-cli", version, about)]
struct Cli {
    /// Accept input files that no data-pack manifest pins. They are
    /// warned about and marked UNPINNED in every output.
    #[arg(long, global = true)]
    allow_unpinned_inputs: bool,

    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Subcommand)]
enum CliCommand {
    /// Run a scenario: chronological half-hourly dispatch, writing CSV +
    /// Parquet dispatch, a monthly-mix table, and a run summary.
    Run(run::RunArgs),
    /// Run a parameter sweep: `grid` (generic 1-D/2-D sweep from a TOML
    /// spec, full response surface persisted), `heating-mix` (the
    /// Q5/Q11 D9 rule-6/6b simplex sweep + decomposition), `per-year`
    /// (the Q4 batch), or `wind-capacity` (the Stage 2 Module 1
    /// artefact).
    Sweep(sweep::SweepArgs),
    /// Solve for a target: `min_storage_for_zero_unserved` bisection
    /// over one store's energy capacity (Stage 3, ADR-10).
    Solve(solve::SolveArgs),
    /// Parse and check a scenario file; with --summary, print the Stage 0
    /// demo artefact (scenario summary and trace statistics).
    Validate(ValidateArgs),
    /// Fetch and build the local data pack (NESO demand, Elexon FUELHH
    /// generation, provisional wind CF, ONS daily gas SAP), then validate
    /// it; optionally compare cell-exact against a reference pack. The
    /// ERA5 CF pipeline stays in Python (scripts/era5-cf) by design.
    FetchData(fetchdata::FetchDataArgs),
    /// Stage 6 stability engine: `event` (swing-equation loss-of-infeed
    /// simulation from an event spec), `inertia` (minimum-inertia hour
    /// finder over a scenario's dispatch), `pathway` (Q8; Stage 6
    /// part 2 stub).
    Stability(stability::StabilityArgs),
    /// Render charts from run outputs (PNG with metadata footer).
    Plot(plot::PlotArgs),
    /// Print a plain-English summary of the grid a scenario describes
    /// (generation, storage, interconnection, weather span, dispatch),
    /// derived from config alone — no data pack needed. For docs and
    /// investigation write-ups.
    Describe(DescribeArgs),

    /// Export a scenario's complete inputs for an external tool:
    /// `pypsa` (the cross-validation export — PyPSA's CSV folder
    /// layout, byte-reproducible, round-trip-exact floats; openspec
    /// `pypsa-benchmark`).
    Export(export::ExportArgs),

    /// Emit the CAPACITY BRIDGE between two scenarios' generating
    /// fleets as CSV: what would have to be built, and what retired,
    /// to get from one to the other. Derived from config alone — no
    /// data pack and no dispatch run. The orienting figure a study
    /// needs before it reports what the second system does.
    Bridge(BridgeArgs),
}

#[derive(Args)]
struct BridgeArgs {
    /// Scenario TOML the bridge starts from (typically today's fleet).
    #[arg(long)]
    from: PathBuf,

    /// Scenario TOML the bridge ends at (the pathway under study).
    #[arg(long)]
    to: PathBuf,

    /// Label for the starting anchor. Defaults to the scenario's name.
    #[arg(long)]
    from_label: Option<String>,

    /// Label for the ending anchor. Defaults to the scenario's name.
    #[arg(long)]
    to_label: Option<String>,

    /// Fold every change smaller than this into a single "other" step,
    /// in GW. Keeps a figure legible when a fleet carries a long tail
    /// of small technologies. 0 (the default) folds nothing.
    #[arg(long, default_value_t = 0.0)]
    fold_below_gw: f64,
}

#[derive(Args)]
struct DescribeArgs {
    /// Scenario TOML file to summarise.
    #[arg(long)]
    scenario: PathBuf,
}

#[derive(Args)]
struct ValidateArgs {
    /// Scenario TOML file to check.
    #[arg(long)]
    scenario: PathBuf,

    /// Print the scenario summary and trace statistics (Stage 0 demo
    /// artefact). Scenario-referenced trace paths are resolved against
    /// the working directory; placeholders that do not exist are noted,
    /// not fatal.
    #[arg(long)]
    summary: bool,

    /// Demand trace column to summarise (the data-pack demand Parquet is
    /// multi-column; docs/03 D3 convention).
    #[arg(long, default_value = "underlying_demand")]
    demand_column: String,

    /// Extra trace to summarise as a dimensionless series, as
    /// PATH:COLUMN (repeatable). Example:
    /// data/packs/2024/processed/wind_cf_2024.parquet:wind_cf
    #[arg(long, value_name = "PATH:COLUMN")]
    trace: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    provenance::allow_unpinned_inputs(cli.allow_unpinned_inputs);
    provenance::warn_if_engine_unidentified();
    // `solve` and `fetch-data` distinguish failed-model/failed-pack
    // outcomes (exit 1, docs/06) from usage/scenario errors (exit 2);
    // everything else exits 0 or 2.
    if let CliCommand::Solve(args) = &cli.command {
        return exit_with(solve::execute(args));
    }
    if let CliCommand::FetchData(args) = &cli.command {
        return exit_with(fetchdata::execute(args));
    }
    let result = match cli.command {
        CliCommand::Run(args) => run::execute(&args),
        CliCommand::Sweep(args) => sweep::execute(&args),
        CliCommand::Solve(_) | CliCommand::FetchData(_) => unreachable!("handled above"),
        CliCommand::Stability(args) => stability::execute(&args),
        CliCommand::Plot(args) => plot::execute(&args),
        CliCommand::Validate(args) => validate(&args),
        CliCommand::Describe(args) => describe(&args),
        CliCommand::Export(args) => export::execute(&args),
        CliCommand::Bridge(args) => bridge(&args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

/// Exit-code mapping for subcommands using the `Failure` shape (solve,
/// fetch-data).
fn exit_with(result: Result<(), solve::Failure>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("error: {}", failure.message);
            ExitCode::from(failure.exit_code)
        }
    }
}

fn describe(args: &DescribeArgs) -> Result<(), String> {
    let scenario = Scenario::load(&args.scenario).map_err(|e| e.to_string())?;
    // The same check `run` makes: a summary of a file `run` refuses
    // would describe a grid that cannot be run.
    scenario.validate().map_err(|e| e.to_string())?;
    print!("{}", scenario.describe());
    Ok(())
}

/// Emit the capacity bridge as tidy CSV on stdout.
///
/// One row per step, anchors included, in the order a waterfall should
/// draw them. `change_gw` on an anchor row is that fleet's TOTAL, not a
/// change — the `kind` column says which a row is, so a consumer never
/// has to infer it from position.
fn bridge(args: &BridgeArgs) -> Result<(), String> {
    let from = Scenario::load(&args.from).map_err(|e| e.to_string())?;
    let to = Scenario::load(&args.to).map_err(|e| e.to_string())?;
    let bridge = grid_core::analysis::capacity_bridge(&from, &to);

    if args.fold_below_gw < 0.0 || !args.fold_below_gw.is_finite() {
        return Err("--fold-below-gw must be a finite, non-negative number".to_owned());
    }

    let from_label = args.from_label.clone().unwrap_or_else(|| from.name.clone());
    let to_label = args.to_label.clone().unwrap_or_else(|| to.name.clone());

    // Folding is applied per SIGN, so a small addition and a small
    // retirement never cancel into a misleading near-zero "other".
    let (kept, folded): (Vec<_>, Vec<_>) = bridge
        .steps
        .iter()
        .partition(|s| s.change_gw.as_gigawatts().abs() >= args.fold_below_gw);
    let fold_sum = |kind| -> f64 {
        folded
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| s.change_gw.as_gigawatts())
            .sum()
    };

    println!("step,label,change_gw,kind");
    let mut step = 0;
    println!(
        "{step},{from_label},{:.4},anchor",
        bridge.from_total.as_gigawatts()
    );

    // Each folded "other" closes its OWN group, so the CSV still reads
    // adds-then-retires and a waterfall drawn from it never doubles
    // back on itself.
    for (kind, label) in [
        (grid_core::analysis::BridgeKind::Add, "other (built)"),
        (grid_core::analysis::BridgeKind::Retire, "other (retired)"),
    ] {
        for entry in kept.iter().filter(|s| s.kind == kind) {
            step += 1;
            println!(
                "{step},{},{:.4},{}",
                entry.technology.as_str(),
                entry.change_gw.as_gigawatts(),
                entry.kind.as_str()
            );
        }
        let total = fold_sum(kind);
        if total.abs() > 1e-12 {
            step += 1;
            println!("{step},{label},{total:.4},{}", kind.as_str());
        }
    }

    step += 1;
    println!(
        "{step},{to_label},{:.4},anchor",
        bridge.to_total.as_gigawatts()
    );

    eprintln!(
        "bridge: {:.1} GW -> {:.1} GW ({:.1} GW built, {:.1} GW retired, {} steps)",
        bridge.from_total.as_gigawatts(),
        bridge.to_total.as_gigawatts(),
        bridge.built().as_gigawatts(),
        bridge.retired().as_gigawatts(),
        bridge.steps.len()
    );
    Ok(())
}

fn validate(args: &ValidateArgs) -> Result<(), String> {
    let scenario = Scenario::load(&args.scenario).map_err(|e| e.to_string())?;
    // Semantic checks beyond strict parsing (duplicate dispatch_order,
    // out-of-range storage parameters, …).
    scenario.validate().map_err(|e| e.to_string())?;
    println!(
        "scenario OK: {} (schema_version {})",
        scenario.name, scenario.schema_version
    );

    if !args.summary {
        return Ok(());
    }
    print_summary(&scenario)?;
    print_trace_statistics(&scenario, &args.demand_column, &args.trace)
}

fn print_summary(scenario: &Scenario) -> Result<(), String> {
    if let Some(description) = &scenario.description {
        println!("  {description}");
    }
    let periods = scenario.horizon.period_count().map_err(|e| e.to_string())?;
    println!();
    println!(
        "Horizon: {} .. {} ({periods} half-hourly periods, weather years {:?})",
        scenario.horizon.start, scenario.horizon.end, scenario.horizon.weather_years
    );

    for zone in &scenario.zones {
        println!("Zone {}:", zone.id);
        println!(
            "  demand: {} x {} (heating overlay: {})",
            zone.demand.base_profile,
            zone.demand.annual_scale,
            match &zone.demand.heating {
                Some(h) => format!(
                    "{} TWh x {} electrified, {} entries",
                    h.delivered_heat_twh.as_gigawatt_hours() / 1000.0,
                    h.electrified_share.value(),
                    h.entries.len()
                ),
                None => "absent".to_owned(),
            }
        );
        let total: f64 = zone
            .fleet
            .iter()
            .map(|t| t.capacity_gw.as_gigawatts())
            .sum();
        println!(
            "  fleet ({} technologies, {total:.1} GW):",
            zone.fleet.len()
        );
        for tech in &zone.fleet {
            println!(
                "    {:<15} {:>6.1} GW{}",
                tech.technology,
                tech.capacity_gw.as_gigawatts(),
                match &tech.capacity_factor_trace {
                    Some(trace) => format!("  cf trace: {trace}"),
                    None => String::new(),
                }
            );
        }
        println!("  storage ({} stores):", zone.storage.len());
        for store in &zone.storage {
            println!(
                "    {:<15} {:>6.1} GW  {:>8.1} GWh  rte {:.2}  order {}",
                store.kind,
                store.power_gw.as_gigawatts(),
                store.energy_gwh.as_gigawatt_hours(),
                store.round_trip_efficiency.value(),
                store.dispatch_order
            );
        }
    }

    println!("Links ({}):", scenario.links.len());
    for link in &scenario.links {
        println!(
            "  {} -> {:<4} {:>5.1} GW  availability {:.2}",
            link.from,
            link.to,
            link.capacity_gw.as_gigawatts(),
            link.availability.value()
        );
    }
    println!("Dispatch policy: {}", scenario.dispatch.policy);
    Ok(())
}

fn print_trace_statistics(
    scenario: &Scenario,
    demand_column: &str,
    extra: &[String],
) -> Result<(), String> {
    let periods = scenario.horizon.period_count().map_err(|e| e.to_string())?;
    println!();
    println!("Trace statistics ({periods} periods expected from horizon):");

    for zone in &scenario.zones {
        let paths: Vec<PathBuf> = zone
            .demand
            .base_profile
            .paths()
            .iter()
            .map(PathBuf::from)
            .collect();
        match load_power_trace_mw_concat(&paths, demand_column, periods) {
            Ok(trace) => println!(
                "  {}[{demand_column}]: {} periods from {}, mean {:.2} GW, min {:.2} GW, max {:.2} GW",
                zone.demand.base_profile,
                trace.len(),
                trace.start(),
                trace.mean().map_or(f64::NAN, |v| v.as_gigawatts()),
                trace.min().map_or(f64::NAN, |v| v.as_gigawatts()),
                trace.max().map_or(f64::NAN, |v| v.as_gigawatts()),
            ),
            Err(GridError::TraceFileMissing { .. }) => println!(
                "  {}: not found (placeholder path? data packs are fetched, not committed)",
                zone.demand.base_profile
            ),
            Err(other) => return Err(other.to_string()),
        }

        for tech in &zone.fleet {
            let Some(cf_trace) = &tech.capacity_factor_trace else {
                continue;
            };
            if cf_trace.paths().iter().any(|p| !PathBuf::from(p).exists()) {
                println!(
                    "  {cf_trace}: not found (placeholder path? data packs are fetched, not committed)"
                );
                continue;
            }
            // CF traces use the pinned `cf` column (Stage 1 convention);
            // the summary reports presence without loading them.
            println!("  {cf_trace}: present (column convention `cf`, pinned in Stage 1)");
        }
    }

    for spec in extra {
        let Some((path, column)) = spec.rsplit_once(':') else {
            return Err(format!("--trace {spec}: expected PATH:COLUMN"));
        };
        let trace =
            load_per_unit_trace(path.as_ref(), column, periods).map_err(|e| e.to_string())?;
        println!(
            "  {path}[{column}]: {} periods from {}, mean {:.3}, min {:.3}, max {:.3}",
            trace.len(),
            trace.start(),
            trace.mean().map_or(f64::NAN, |v| v.value()),
            trace.min().map_or(f64::NAN, |v| v.value()),
            trace.max().map_or(f64::NAN, |v| v.value()),
        );
    }
    Ok(())
}
