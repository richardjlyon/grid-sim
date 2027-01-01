//! `grid-cli export pypsa` — deterministic scenario-input export in
//! PyPSA's documented CSV folder layout (openspec `pypsa-benchmark`
//! group 2; spec `pypsa-cross-validation`, design D1).
//!
//! Emits a scenario's complete dispatch inputs so an independent
//! optimiser can be built from the export alone:
//!
//! - `snapshots.csv` — every half-hourly period, ISO-8601 UTC, with the
//!   0.5 h snapshot weightings (PyPSA weightings are hours);
//! - `buses.csv` — one bus per declared zone, plus every foreign link
//!   endpoint so the links import cleanly (foreign buses carry no load
//!   or generation, so no flow can materialise over them unless the
//!   consuming network adds some — faithful to the single-zone
//!   convention where links are inert and imports are exogenous);
//! - `carriers.csv` — every generator/store carrier name;
//! - `loads.csv` + `loads-p_set.csv` — the engine's **adjusted** demand
//!   (base × annual_scale + extra_demand + heating/EV overlays): the
//!   series dispatch actually sees;
//! - `generators.csv` + `generators-p_max_pu.csv` — one generator per
//!   fleet entry (`p_nom` = declared capacity, GW) with its
//!   capacity-factor trace or availability model as a per-period
//!   `p_max_pu` series; plus one **fixed** generator per exogenous
//!   must-take trace (`p_nom` = 1 GW, `p_min_pu` = `p_max_pu` = the
//!   trace in GW — `generators-p_min_pu.csv` pins it, sign included);
//!   a fleet entry with a `minimum_output` gets a `p_min_pu` series
//!   too, that share of its `p_max_pu`;
//! - `generators-marginal_cost.csv` — the per-period SRMC series of
//!   every priced technology (fuel price / η + carbon × EF, the
//!   scenario's `[pricing]` recipe): fuel and carbon prices in the
//!   dispatch-relevant form PyPSA consumes;
//! - `storage_units.csv` — power, duration (`max_hours`), the engine's
//!   symmetric √η efficiency split (D4/ADR-8), initial SoC, and
//!   `cyclic_state_of_charge = True` (the `solver-parity` whole-horizon
//!   convention, which is also PyPSA's like-for-like);
//! - `links.csv` — nameplate GW with the availability derate as
//!   `p_max_pu`/`p_min_pu` (asymmetric where `reverse_capacity_gw` is
//!   declared) and `efficiency = 1 − loss`;
//! - `export-meta.toml` — the reproducibility identity: engine git
//!   hash, scenario SHA-256, per-data-file SHA-256 with the committed
//!   manifest digests that pin them, and the export's own digest
//!   (SHA-256 over every CSV, sorted by name).
//!
//! DETERMINISM (spec: byte-identical for the same scenario + pack):
//! iteration orders are the scenario's own declaration orders and
//! sorted maps; there is **no timestamp** in this output — the one
//! deliberate deviation from the docs/06 metadata block, because a
//! wall-clock read would break the byte-identity requirement.
//!
//! FLOAT PRECISION (spec: no quantisation gap): every `f64` is written
//! with Rust's `Display`, which emits the shortest decimal that parses
//! back to the identical bits, and values are engine-native pass-through
//! wherever one exists (CF traces, availability factors, trace GW,
//! prices). UNITS are engine-native — GW, GWh, £/MWh — not PyPSA's
//! nominal MW: a ×1000 rescale would re-round every value, and the LP
//! is unit-agnostic under a consistent scaling. Recorded in the meta
//! file. Derived fields (`max_hours`, `√η`, asymmetric `p_min_pu`) are
//! single deterministic IEEE-754 operations on declared inputs.
//!
//! REFUSED (loudly, not approximated): link `capability_trace` and
//! fleet `energy_budget` — each would need a lossy per-period rescale
//! or a windowed constraint PyPSA's CSV layout cannot carry; exporting
//! them wrongly would forge the export's bit-level claim. Neither
//! appears in the cross-validation tier scenarios.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use grid_adequacy::{MultiZoneInputs, load_multi_zone_inputs, load_pricing_inputs};
use grid_core::scenario::Scenario;
use sha2::{Digest, Sha256};

use crate::run::{input_manifests, scenario_data_files, sha256_file};

/// Arguments to `grid-cli export`.
#[derive(Args)]
pub struct ExportArgs {
    #[command(subcommand)]
    target: ExportTarget,
}

#[derive(Subcommand)]
enum ExportTarget {
    /// Export a scenario's complete inputs in PyPSA's CSV folder layout
    /// (byte-reproducible, round-trip-exact floats, engine-native GW/
    /// GWh/£-per-MWh units; metadata in export-meta.toml).
    Pypsa(PypsaArgs),
}

#[derive(Args)]
struct PypsaArgs {
    /// Scenario TOML file (schema v2+: self-contained).
    #[arg(long)]
    scenario: PathBuf,

    /// Output directory (created if absent).
    #[arg(long)]
    out: PathBuf,

    /// Base directory against which relative trace paths in the
    /// scenario are resolved.
    #[arg(long, default_value = ".")]
    base_dir: PathBuf,
}

/// Entry point for `grid-cli export`.
pub fn execute(args: &ExportArgs) -> Result<(), String> {
    match &args.target {
        ExportTarget::Pypsa(args) => export_pypsa(args),
    }
}

/// A component name headed for a CSV cell: refuse anything that would
/// need quoting, so the writer can stay quote-free and byte-stable.
fn csv_safe(context: &str, name: &str) -> Result<(), String> {
    if name.contains([',', '"', '\n', '\r']) {
        return Err(format!(
            "{context} {name:?} contains a comma, quote or newline — not exportable to CSV"
        ));
    }
    Ok(())
}

fn export_pypsa(args: &PypsaArgs) -> Result<(), String> {
    let scenario = crate::provenance::load_scenario(&args.scenario, &args.base_dir)?;

    // Refusals (module docs): inputs the CSV layout cannot carry
    // without a lossy transform.
    for link in &scenario.links {
        if link.capability_trace.is_some() {
            return Err(
                "a link declares a capability_trace — the PyPSA export does not carry \
                 per-period link capabilities yet (a p_max_pu rescale would re-round the \
                 observed limits and forge the bit-level claim); use a scenario without one"
                    .to_owned(),
            );
        }
    }
    for zone in &scenario.zones {
        for entry in &zone.fleet {
            if entry.energy_budget.is_some() {
                return Err(format!(
                    "fleet entry {} declares an energy_budget — PyPSA's CSV layout has no \
                     windowed energy constraint; use a scenario without one",
                    entry.technology
                ));
            }
        }
    }

    let inputs = load_multi_zone_inputs(&scenario, &args.base_dir).map_err(|e| e.to_string())?;
    let pricing = match &scenario.pricing {
        Some(spec) => {
            Some(load_pricing_inputs(&scenario, spec, &args.base_dir).map_err(|e| e.to_string())?)
        }
        None => None,
    };

    // Timestamps of every period, from the first zone's demand trace
    // (validated to start at the horizon start and run its length).
    let first = inputs
        .zones
        .first()
        .ok_or_else(|| "scenario declares no zones".to_owned())?;
    let periods = first.inputs.demand.len();
    let timestamps: Vec<String> = (0..periods)
        .map(|i| {
            first
                .inputs
                .demand
                .timestamp_at(i)
                .map(|t| t.to_string())
                .ok_or_else(|| format!("no timestamp for period {i}"))
        })
        .collect::<Result<_, _>>()?;

    let files = build_csv_files(&scenario, &inputs, pricing.as_ref(), &timestamps)?;

    // The export digest: SHA-256 over every CSV, sorted by file name
    // (BTreeMap order), name and content both hashed so a rename cannot
    // slip past the pin.
    let mut hasher = Sha256::new();
    for (name, content) in &files {
        hasher.update(name.as_bytes());
        hasher.update([0u8]);
        hasher.update(content.as_bytes());
    }
    let export_digest = format!("{:x}", hasher.finalize());

    let meta = metadata_toml(&scenario, args, &export_digest)?;

    std::fs::create_dir_all(&args.out).map_err(|e| e.to_string())?;
    for (name, content) in &files {
        std::fs::write(args.out.join(name), content).map_err(|e| e.to_string())?;
    }
    std::fs::write(args.out.join("export-meta.toml"), meta).map_err(|e| e.to_string())?;

    println!(
        "exported {} periods to {} ({} CSV files; export digest {export_digest})",
        periods,
        args.out.display(),
        files.len()
    );
    Ok(())
}

/// Build every CSV of the export, in memory, keyed by file name.
fn build_csv_files(
    scenario: &Scenario,
    inputs: &MultiZoneInputs,
    pricing: Option<&grid_adequacy::PricingInputs>,
    timestamps: &[String],
) -> Result<BTreeMap<String, String>, String> {
    let mut files = BTreeMap::new();

    // snapshots.csv — the 0.5 h weightings are an input: PyPSA
    // integrates power over weighting hours, and our periods are
    // half-hours.
    let mut snapshots = String::from("snapshot,objective,generators,stores\n");
    for t in timestamps {
        let _ = writeln!(snapshots, "{t},0.5,0.5,0.5");
    }
    files.insert("snapshots.csv".to_owned(), snapshots);

    // buses.csv — declared zones in scenario order, then foreign link
    // endpoints in first-appearance order.
    let mut buses: Vec<&str> = scenario.zones.iter().map(|z| z.id.as_str()).collect();
    for link in &scenario.links {
        for endpoint in [link.from.as_str(), link.to.as_str()] {
            if !buses.contains(&endpoint) {
                buses.push(endpoint);
            }
        }
    }
    let mut out = String::from("name\n");
    for bus in &buses {
        csv_safe("zone id", bus)?;
        let _ = writeln!(out, "{bus}");
    }
    files.insert("buses.csv".to_owned(), out);

    // loads.csv + loads-p_set.csv — the adjusted demand the engine
    // dispatches against, per zone.
    let mut loads = String::from("name,bus\n");
    let mut p_set: Vec<(String, Vec<f64>)> = Vec::new();
    for zone in &inputs.zones {
        csv_safe("zone id", zone.id.as_str())?;
        let name = format!("{}-load", zone.id);
        let _ = writeln!(loads, "{name},{}", zone.id);
        let values = zone
            .inputs
            .demand
            .values()
            .iter()
            .map(|p| p.as_gigawatts())
            .collect();
        p_set.push((name, values));
    }
    files.insert("loads.csv".to_owned(), loads);
    files.insert(
        "loads-p_set.csv".to_owned(),
        time_series_csv(timestamps, &p_set),
    );

    // generators.csv + per-period series. Row order: zones in scenario
    // order; within a zone, fleet entries then exogenous traces, each
    // in declaration order.
    let mut generators = String::from("name,bus,carrier,p_nom\n");
    let mut p_max_pu: Vec<(String, Vec<f64>)> = Vec::new();
    let mut p_min_pu: Vec<(String, Vec<f64>)> = Vec::new();
    let mut marginal_cost: Vec<(String, Vec<f64>)> = Vec::new();
    let mut carriers: Vec<String> = Vec::new();
    let mut carrier = |name: &str| {
        if !carriers.iter().any(|c| c == name) {
            carriers.push(name.to_owned());
        }
    };

    for (zone_spec, zone) in scenario.zones.iter().zip(&inputs.zones) {
        for entry in &zone_spec.fleet {
            let tech = entry.technology.as_str();
            csv_safe("technology id", tech)?;
            let name = format!("{}-{tech}", zone.id);
            carrier(tech);
            let _ = writeln!(
                generators,
                "{name},{},{tech},{}",
                zone.id,
                fmt(entry.capacity_gw.as_gigawatts())
            );

            // The per-period ceiling factor: CF trace for weather-driven
            // plant, availability model for dispatchable plant (the
            // engine's own dichotomy — dispatch.rs). Flat availability
            // is written per period too: one code path, values
            // bit-identical pass-throughs of the declared factor.
            if let Some(cf) = zone.inputs.capacity_factors.get(&entry.technology) {
                p_max_pu.push((name, cf.values().iter().map(|f| f.value()).collect()));
            } else if let Some(model) = zone.inputs.availability.get(&entry.technology) {
                let values = (0..timestamps.len())
                    .map(|i| {
                        zone.inputs
                            .demand
                            .timestamp_at(i)
                            .map(|t| model.factor_at(t).value())
                            .ok_or_else(|| format!("no timestamp for period {i}"))
                    })
                    .collect::<Result<Vec<f64>, String>>()?;
                // Plant that never runs below a share of what is
                // available (`minimum_output`, schema v10): the same
                // floor the engine and its LP apply, ceiling x share.
                if let Some(minimum) = entry.minimum_output {
                    let floor = values.iter().map(|v| minimum.value() * v).collect();
                    p_min_pu.push((name.clone(), floor));
                }
                p_max_pu.push((name.clone(), values));
            } else if let Some(minimum) = entry.minimum_output {
                // No availability model: the ceiling is nameplate.
                p_min_pu.push((name.clone(), vec![minimum.value(); timestamps.len()]));
            }

            // Fuel and carbon prices, in the form PyPSA consumes: the
            // priced technology's SRMC series (single-zone [pricing]
            // recipe; £/MWh).
            if let Some(pricing) = pricing
                && let Some(srmc) = pricing.srmc.get(&entry.technology)
            {
                marginal_cost.push((
                    format!("{}-{tech}", zone.id),
                    srmc.values()
                        .iter()
                        .map(|p| p.as_pounds_per_megawatt_hour())
                        .collect(),
                ));
            }
        }

        // Exogenous must-take traces: fixed generators, p_nom = 1 GW,
        // p_min_pu = p_max_pu = the trace in GW (sign included — net
        // exports and pumping are negative injections).
        for exo in &zone.inputs.exogenous {
            csv_safe("exogenous label", &exo.label)?;
            let name = format!("{}-exo-{}", zone.id, exo.label);
            carrier(&exo.label);
            let _ = writeln!(generators, "{name},{},{},1", zone.id, exo.label);
            let values: Vec<f64> = exo
                .trace
                .values()
                .iter()
                .map(|p| p.as_gigawatts())
                .collect();
            p_max_pu.push((name.clone(), values.clone()));
            p_min_pu.push((name, values));
        }
    }
    files.insert("generators.csv".to_owned(), generators);
    files.insert(
        "generators-p_max_pu.csv".to_owned(),
        time_series_csv(timestamps, &p_max_pu),
    );
    files.insert(
        "generators-p_min_pu.csv".to_owned(),
        time_series_csv(timestamps, &p_min_pu),
    );
    if !marginal_cost.is_empty() {
        files.insert(
            "generators-marginal_cost.csv".to_owned(),
            time_series_csv(timestamps, &marginal_cost),
        );
    }

    // storage_units.csv — the engine's storage conventions, stated:
    // symmetric √η split (D4/ADR-8), initial SoC (D4 default full),
    // cyclic whole-horizon boundary (solver-parity D1 = PyPSA
    // like-for-like).
    let mut storage = String::from(
        "name,bus,carrier,p_nom,max_hours,efficiency_store,efficiency_dispatch,\
         state_of_charge_initial,cyclic_state_of_charge\n",
    );
    for (zone_spec, zone) in scenario.zones.iter().zip(&inputs.zones) {
        for store in &zone_spec.storage {
            let kind = store.kind.as_str();
            // Two stores of one kind need distinct names (m-11): PyPSA
            // merges rows that share one. Same rule as the engine's labels.
            let repeated = zone_spec
                .storage
                .iter()
                .filter(|s| s.kind == store.kind)
                .count()
                > 1;
            let name = if repeated {
                format!("{}-{kind}_{}", zone.id, store.dispatch_order)
            } else {
                format!("{}-{kind}", zone.id)
            };
            carrier(kind);
            let power = store.power_gw.as_gigawatts();
            let energy = store.energy_gwh.as_gigawatt_hours();
            let sqrt_eta = store.round_trip_efficiency.value().sqrt();
            let initial = store.initial_soc.map_or(1.0, |f| f.value()) * energy;
            let _ = writeln!(
                storage,
                "{name},{},{kind},{},{},{},{},{},True",
                zone.id,
                fmt(power),
                // A store of zero power has no hours to speak of, not `inf`.
                fmt(if power > 0.0 { energy / power } else { 0.0 }),
                fmt(sqrt_eta),
                fmt(sqrt_eta),
                fmt(initial)
            );
        }
    }
    files.insert("storage_units.csv".to_owned(), storage);

    // links.csv — two antiparallel one-way links per scenario link, so the
    // loss applies in BOTH directions, as the engine does (lp.rs charges
    // loss on every border crossing). A single bidirectional PyPSA link
    // applies `efficiency` only to the p0→p1 direction: reverse flow
    // through it injects x at bus0 while withdrawing efficiency·x at
    // bus1 — net free energy. Found by adversarial review 2026-08-04,
    // before any multizone comparison ran; the two-link form is PyPSA's
    // own documented pattern for lossy bidirectional links.
    let mut links = String::from("name,bus0,bus1,p_nom,p_max_pu,p_min_pu,efficiency\n");
    for (index, link) in scenario.links.iter().enumerate() {
        let name = link
            .name
            .clone()
            .unwrap_or_else(|| format!("{}-{}-{index}", link.from, link.to));
        csv_safe("link name", &name)?;
        let capacity = link.capacity_gw.as_gigawatts();
        let availability = link.availability.value();
        let efficiency = fmt(1.0 - link.loss.value());
        let _ = writeln!(
            links,
            "{name}-fwd,{},{},{},{},0,{efficiency}",
            link.from,
            link.to,
            fmt(capacity),
            fmt(availability),
        );
        let reverse_capacity = link
            .reverse_capacity_gw
            .map_or(capacity, |r| r.as_gigawatts());
        let _ = writeln!(
            links,
            "{name}-rev,{},{},{},{},0,{efficiency}",
            link.to,
            link.from,
            fmt(reverse_capacity),
            fmt(availability),
        );
    }
    files.insert("links.csv".to_owned(), links);

    let mut out = String::from("name\n");
    for c in &carriers {
        let _ = writeln!(out, "{c}");
    }
    files.insert("carriers.csv".to_owned(), out);

    Ok(files)
}

/// A PyPSA time-series CSV: `snapshot` index column, one column per
/// component, in the caller's (declaration) order.
fn time_series_csv(timestamps: &[String], columns: &[(String, Vec<f64>)]) -> String {
    let mut out = String::from("snapshot");
    for (name, _) in columns {
        out.push(',');
        out.push_str(name);
    }
    out.push('\n');
    for (i, t) in timestamps.iter().enumerate() {
        out.push_str(t);
        for (_, values) in columns {
            out.push(',');
            let _ = write!(out, "{}", values[i]);
        }
        out.push('\n');
    }
    out
}

/// Shortest round-trip decimal for an `f64` — Rust's `Display`
/// guarantees the printed string parses back to the identical bits.
fn fmt(value: f64) -> String {
    format!("{value}")
}

/// The export's reproducibility record. Deliberately timestamp-free
/// (module docs): byte-identity outranks the docs/06 `created_utc`
/// convention here.
fn metadata_toml(
    scenario: &Scenario,
    args: &PypsaArgs,
    export_digest: &str,
) -> Result<String, String> {
    let scenario_sha256 = sha256_file(&args.scenario)?;
    let data_files = scenario_data_files(scenario, &args.base_dir)?;
    let manifests = input_manifests(&data_files, &args.base_dir)?;

    let mut out = String::new();
    let _ = writeln!(out, "# grid-cli export pypsa — reproducibility record.");
    let _ = writeln!(
        out,
        "# No timestamp by design: the export is byte-identical for the same"
    );
    let _ = writeln!(out, "# scenario and pack (spec pypsa-cross-validation).");
    let _ = writeln!(
        out,
        "engine_git_hash = \"{}\"",
        env!("GRID_ENGINE_GIT_HASH")
    );
    let _ = writeln!(out, "schema_version = {}", scenario.schema_version);
    let _ = writeln!(out, "scenario_name = \"{}\"", scenario.name);
    let _ = writeln!(out, "scenario_path = \"{}\"", args.scenario.display());
    let _ = writeln!(out, "scenario_sha256 = \"{scenario_sha256}\"");
    let _ = writeln!(
        out,
        "# SHA-256 over every exported CSV, sorted by file name (name, NUL, bytes)."
    );
    let _ = writeln!(out, "export_digest_sha256 = \"{export_digest}\"");
    let _ = writeln!(
        out,
        "units = \"engine-native: power GW, energy GWh, prices GBP/MWh; PyPSA's \
         nominal MW is not applied — a x1000 rescale would re-round every value, \
         and the LP is unit-agnostic under a consistent scaling\""
    );
    let _ = writeln!(
        out,
        "conventions = \"snapshot weightings 0.5 h; exogenous must-take traces are \
         fixed generators (p_nom = 1 GW, p_min_pu = p_max_pu = trace); plant with a \
         minimum_output has p_min_pu = that share of p_max_pu; storage \
         efficiency split sqrt(round-trip) per side (D4/ADR-8); cyclic storage \
         boundary (solver-parity D1); marginal_cost is the priced SRMC series \
         (fuel/efficiency + carbon, prices reference file in [data_files])\""
    );
    let _ = writeln!(out, "\n[data_files]");
    for (path, sha) in &data_files {
        let _ = writeln!(out, "\"{path}\" = \"{sha}\"");
    }
    let _ = writeln!(out, "\n[input_manifests]");
    for (path, attribution) in &manifests {
        let _ = writeln!(
            out,
            "\"{path}\" = {{ manifest = \"{}\", sha256 = \"{}\" }}",
            attribution.manifest, attribution.sha256
        );
    }
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// The awkward over-long literal is the point of the round-trip test:
// its spelling exceeds f64 precision deliberately.
#[allow(clippy::excessive_precision)]
mod tests {
    use super::fmt;

    /// The export's precision claim rests on `Display` for `f64` being
    /// shortest-round-trip: parse(fmt(v)) must reproduce v bit-for-bit,
    /// including awkward decimals, subnormals and signed zero.
    #[test]
    fn fmt_f64_round_trips_bit_identically() {
        let cases = [
            0.0,
            -0.0,
            0.1,
            1.0 / 3.0,
            2.0 / 3.0,
            0.667,
            -0.600611,
            24.0 / 2.8,
            0.76_f64.sqrt(),
            6.6 / 4.7,
            1e-300,
            5e-324, // smallest positive subnormal
            f64::MIN_POSITIVE,
            f64::MAX,
            1e16 + 1.0,
            123456789.123456789,
            0.000_137,
        ];
        for value in cases {
            let text = fmt(value);
            let back: f64 = text.parse().unwrap();
            assert_eq!(
                back.to_bits(),
                value.to_bits(),
                "{value:?} -> {text:?} -> {back:?} is not bit-identical"
            );
        }
    }
}
