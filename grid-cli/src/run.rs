//! `grid-cli run` — chronological dispatch (docs/04 Stages 1 and 3)
//! plus the Stage 2 pricing layer.
//!
//! Runs a single-zone scenario (schema v2: fully self-contained — the
//! Stage 1 `--inputs` companion file no longer exists) and writes, per
//! docs/06:
//!
//! - `dispatch.csv` and `dispatch.parquet` — per-period dispatch, GW,
//!   including per-store charge/discharge (GW) and end-of-period SoC
//!   (GWh) columns (CSV for humans, Parquet for analysis — both,
//!   always);
//! - `monthly_mix.csv` — per-calendar-month energy per power series,
//!   GWh (the demo-artefact table and `plot monthly-mix` input; SoC is
//!   a state, not a flow, and is not aggregated here);
//! - `summary.toml` — run aggregates (including per-store totals and
//!   min/max SoC) plus the deterministic result digest (SHA-256 over
//!   the CSV data section);
//! - when the scenario declares a `[pricing]` block (Stage 2):
//!   `prices.csv` and `prices.parquet` — per-period system marginal
//!   price, price-setting technology, and per-technology SRMC — plus a
//!   `[results.pricing]` summary block (SMP aggregates, both gas-
//!   marginal framings, per-technology revenue/capture, emissions in
//!   both labelled bases, the reported realism statistics, and a
//!   separate prices digest). Pricing runs *after* dispatch and reads
//!   its output only: the dispatch digest is untouched by pricing.
//!
//! Every file carries the docs/06 metadata block: engine git hash,
//! scenario hash, per-data-file SHA-256 (the data-pack checksum,
//! computed over the files actually read), schema version, and a
//! timestamp — the one permitted wall-clock read, at this CLI layer
//! only (ADR-5).
//!
//! Exit codes (docs/06): 0 on a completed run, 2 on usage/scenario
//! errors. A completed run with unserved energy still exits 0: unserved
//! energy is a *result* of a `run` (reported in the summary); exit 1 is
//! reserved for infeasibility in `solve`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::builder::{Float64Builder, StringBuilder, TimestampMicrosecondBuilder};
use arrow_array::{ArrayRef, RecordBatch};
use arrow_schema::{DataType, Field, Schema, TimeUnit};
use clap::Args;
use grid_adequacy::{
    MultiZoneRunResult, PricingInputs, PricingResult, RunResult, load_multi_zone_inputs,
    load_pricing_inputs, load_run_inputs, offer_prices, price_run, run_multi, unpriced_plant,
};
use grid_core::GridError;
use grid_core::pricing::{capture_price, capture_ratio, price_setting_share};
use grid_core::scenario::{DailyHeatProfile, SCHEMA_VERSION, Scenario};
use grid_core::time::UtcInstant;
use grid_core::units::{Energy, Power};
use sha2::{Digest, Sha256};

/// Arguments to `grid-cli run`.
#[derive(Args)]
pub struct RunArgs {
    /// Scenario TOML file (schema v2: self-contained).
    #[arg(long)]
    scenario: PathBuf,

    /// Output directory (created if absent).
    #[arg(long)]
    out: PathBuf,

    /// Base directory against which relative trace paths in the scenario
    /// are resolved.
    #[arg(long, default_value = ".")]
    base_dir: PathBuf,

    /// Leave out the table that shows the three store rules side by side.
    /// The table is on unless asked to be off: for a run that is not the
    /// recorded year it costs three more runs of the engine, so a test or
    /// a tool that does not need it can turn it off.
    #[arg(long)]
    no_store_rule_table: bool,
}

/// The docs/06 output-metadata block.
pub(crate) struct Metadata {
    pub(crate) engine_git_hash: &'static str,
    pub(crate) schema_version: u32,
    pub(crate) scenario_path: String,
    pub(crate) scenario_sha256: String,
    pub(crate) created_utc: String,
    /// SHA-256 of every data file the run read (path → hash, sorted).
    pub(crate) data_files: BTreeMap<String, String>,
    /// The committed manifest each data file was verified against and
    /// that manifest's own digest (data-pack-integrity: the
    /// reproducibility identity is machine-checked, not asserted).
    /// Files no manifest governs — the git-committed reference TOMLs —
    /// carry no entry.
    pub(crate) input_manifests: BTreeMap<String, ManifestAttribution>,
}

/// One input's verification record: the manifest that pins it, and the
/// digest of that manifest file.
pub(crate) struct ManifestAttribution {
    pub(crate) manifest: String,
    pub(crate) sha256: String,
}

/// Attribute every data file to the committed manifest that pins it
/// (the loaders have already verified the hashes — refusing the run
/// otherwise — so this is reporting, never a second gate).
pub(crate) fn input_manifests(
    data_files: &BTreeMap<String, String>,
    base_dir: &Path,
) -> Result<BTreeMap<String, ManifestAttribution>, String> {
    let mut out = BTreeMap::new();
    for rel in data_files.keys() {
        if let grid_core::integrity::PackStatus::Listed { manifest, .. } =
            grid_core::integrity::pack_status(&base_dir.join(rel)).map_err(|e| e.to_string())?
        {
            let sha256 = sha256_file(&manifest)?;
            let manifest = manifest
                .strip_prefix(base_dir)
                .unwrap_or(&manifest)
                .display()
                .to_string();
            out.insert(rel.clone(), ManifestAttribution { manifest, sha256 });
        }
    }
    Ok(out)
}

impl Metadata {
    /// Extra `[metadata]` keys for a build that cannot name its version.
    pub(crate) fn identity_keys_toml(&self) -> String {
        match crate::engine_version::unknown_version_notice(self.engine_git_hash) {
            Some(notice) => format!(
                "engine_version_citable = false\nengine_version_note = {}\n",
                toml_quote(notice)
            ),
            None => String::new(),
        }
    }

    /// Print the unknown-version notice on the console, if one applies.
    pub(crate) fn announce_unknown_version(&self) {
        if let Some(notice) = crate::engine_version::unknown_version_notice(self.engine_git_hash) {
            eprintln!("warning: {notice}");
        }
    }

    /// The `[metadata.reference_files]` table (empty text if none).
    pub(crate) fn reference_files_toml(&self) -> String {
        let mut text = String::new();
        for (path, hash) in &self.data_files {
            if path.starts_with("data/reference/") {
                text.push_str(&format!("{} = {}\n", toml_quote(path), toml_quote(hash)));
            }
        }
        if text.is_empty() {
            return text;
        }
        format!("\n[metadata.reference_files]\n{text}")
    }

    /// Key/value pairs in stable output order (data files separate).
    pub(crate) fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("engine_git_hash", self.engine_git_hash.to_owned()),
            ("schema_version", self.schema_version.to_string()),
            ("scenario_path", self.scenario_path.clone()),
            ("scenario_sha256", self.scenario_sha256.clone()),
            ("created_utc", self.created_utc.clone()),
        ]
    }
}

pub(crate) fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot hash {}: {e}", path.display()))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

/// SHA-256 of every data file a scenario references (relative to
/// `base_dir`): demand (base + extra profiles), CF traces, exogenous
/// supply, energy-budget traces, pricing inputs — across every zone.
pub(crate) fn scenario_data_files(
    scenario: &Scenario,
    base_dir: &Path,
) -> Result<BTreeMap<String, String>, String> {
    let mut data_files = BTreeMap::new();
    for rel in scenario_input_paths(scenario) {
        let path = base_dir.join(&rel);
        let mut hash = sha256_file(&path)?;
        if crate::provenance::is_unpinned(&path)? {
            hash.push_str(" UNPINNED");
        }
        data_files.insert(rel, hash);
    }
    Ok(data_files)
}

/// Every data file a scenario references, as written in it (relative to
/// the base directory), sorted and without repeats.
pub(crate) fn scenario_input_paths(scenario: &Scenario) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let mut add = |rel: &str| {
        paths.insert(rel.to_owned());
    };
    for zone in &scenario.zones {
        for path in zone.demand.base_profile.paths() {
            add(path);
        }
        for extra in &zone.demand.extra_profiles {
            add(&extra.path);
        }
        if let Some(heating) = &zone.demand.heating {
            // The pinned temperature trace and the drift-guarded COP
            // reference file are run inputs like any other (ADR-5).
            add(&heating.temperature_trace.path);
            add(grid_core::heating::HEATING_COP_REFERENCE_PATH);
            if heating.daily_profile == DailyHeatProfile::Measured {
                add(grid_core::heat_profile::HEAT_PROFILE_REFERENCE_PATH);
            }
        }
        if let Some(ev) = &zone.demand.ev {
            add(&ev.temperature_trace.path);
            add(grid_core::ev::EV_FLEET_REFERENCE_PATH);
            if ev.uses_published_profile() {
                add(grid_core::ev::EV_CHARGING_REFERENCE_PATH);
            }
        }
        for entry in &zone.fleet {
            if let Some(trace) = &entry.capacity_factor_trace {
                for path in trace.paths() {
                    add(path);
                }
            }
            if let Some(budget) = &entry.energy_budget {
                for path in budget.trace.paths() {
                    add(path);
                }
            }
        }
        for supply in &zone.exogenous_supply {
            for path in supply.path.paths() {
                add(path);
            }
        }
        // Schema v7 (D11): per-zone pricing inputs are read by
        // `load_multi_zone_inputs` whenever declared, so they are run
        // inputs like any other (ADR-5).
        if let Some(pricing) = &zone.pricing {
            add(&pricing.reference);
            for trace_ref in pricing.fuel_price.values() {
                add(&trace_ref.path);
            }
        }
    }
    // Schema v6: per-link observed capability traces (the B4/B6 DA
    // series) are read by `load_multi_zone_inputs` — run inputs too.
    for link in &scenario.links {
        if let Some(trace) = &link.capability_trace {
            for path in trace.path.paths() {
                add(path);
            }
        }
    }
    if let Some(pricing) = &scenario.pricing {
        add(&pricing.reference);
        for trace_ref in pricing.fuel_price.values() {
            add(&trace_ref.path);
        }
        if let Some(observed) = &pricing.observed_price {
            add(&observed.path);
        }
    }
    paths
}

/// The one permitted wall-clock read (ADR-5): output timestamps at the
/// CLI layer.
pub(crate) fn now_utc() -> String {
    let micros = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros() as i64)
        .unwrap_or(0);
    // Truncate to whole seconds for the strict RFC 3339 form.
    UtcInstant::from_unix_micros(micros - micros.rem_euclid(1_000_000)).to_string()
}

/// One named per-period output column, GW.
struct Column<'a> {
    label: String,
    power: &'a [Power],
}

/// All power output columns in stable order: demand, renewables
/// (scenario order), exogenous (scenario order), thermal (merit order),
/// per-store charge and discharge (dispatch order), curtailment,
/// unserved. Store SoC (GWh, a state not a flow) is carried separately
/// ([`soc_columns`]).
fn columns(result: &RunResult) -> Vec<Column<'_>> {
    let mut cols = vec![Column {
        label: "demand".to_owned(),
        power: &result.demand,
    }];
    for series in &result.renewables {
        cols.push(Column {
            label: series.tech.as_str().to_owned(),
            power: &series.power,
        });
    }
    for series in &result.exogenous {
        cols.push(Column {
            label: series.label.clone(),
            power: &series.power,
        });
    }
    for series in &result.thermal {
        cols.push(Column {
            label: series.tech.as_str().to_owned(),
            power: &series.power,
        });
    }
    for store in &result.stores {
        cols.push(Column {
            label: format!("{}_charge", store.label),
            power: &store.charge,
        });
        cols.push(Column {
            label: format!("{}_discharge", store.label),
            power: &store.discharge,
        });
    }
    cols.push(Column {
        label: "curtailment".to_owned(),
        power: &result.curtailment,
    });
    cols.push(Column {
        label: "unserved".to_owned(),
        power: &result.unserved,
    });
    cols
}

/// One named per-period state-of-charge column, GWh (appended after the
/// power columns in dispatch.csv/parquet).
struct SocColumn<'a> {
    label: String,
    soc: &'a [Energy],
}

fn soc_columns(result: &RunResult) -> Vec<SocColumn<'_>> {
    result
        .stores
        .iter()
        .map(|store| SocColumn {
            label: format!("{}_soc", store.label),
            soc: &store.soc,
        })
        .collect()
}

fn metadata_comment_block(meta: &Metadata) -> String {
    let mut block = String::from("# grid-sim output (docs/06 metadata header)\n");
    for (key, value) in meta.pairs() {
        block.push_str(&format!("# {key} = {value}\n"));
    }
    for (path, hash) in &meta.data_files {
        block.push_str(&format!("# data_file {path} sha256={hash}\n"));
    }
    for (path, attribution) in &meta.input_manifests {
        block.push_str(&format!(
            "# input_manifest {path} verified_against={} manifest_sha256={}\n",
            attribution.manifest, attribution.sha256
        ));
    }
    block
}

/// The CSV data section (header + rows, no metadata comments) — also the
/// input to the deterministic result digest.
fn csv_data_section(result: &RunResult) -> String {
    let cols = columns(result);
    let socs = soc_columns(result);
    let reliability = ReliabilityColumns::of(result);
    let mut text = String::from("utc_start");
    for col in &cols {
        text.push_str(&format!(",{}_gw", col.label));
    }
    for soc in &socs {
        text.push_str(&format!(",{}_gwh", soc.label));
    }
    text.push_str(",firm_supply_gw,variable_supply_gw,storage_discharge_gw,firm_share");
    text.push('\n');
    for t in 0..result.periods() {
        text.push_str(&result.timestamp_at(t).to_string());
        for col in &cols {
            text.push_str(&format!(",{}", col.power[t].as_gigawatts()));
        }
        for soc in &socs {
            text.push_str(&format!(",{}", soc.soc[t].as_gigawatt_hours()));
        }
        text.push_str(&format!(
            ",{},{},{},{}",
            reliability.firm[t].as_gigawatts(),
            reliability.variable[t].as_gigawatts(),
            reliability.storage_discharge[t].as_gigawatts(),
            reliability.firm_share[t],
        ));
        text.push('\n');
    }
    text
}

/// The derived reliability-accounting columns (gb-grid-margin
/// methodology; `grid_adequacy::result`): firm and variable supply,
/// total storage discharge (the fourth category, never folded into
/// firm), and the unclamped firm share of demand.
struct ReliabilityColumns {
    firm: Vec<Power>,
    variable: Vec<Power>,
    storage_discharge: Vec<Power>,
    firm_share: Vec<f64>,
}

impl ReliabilityColumns {
    fn of(result: &RunResult) -> Self {
        Self {
            firm: result.firm_supply(),
            variable: result.variable_supply(),
            storage_discharge: result.storage_discharge(),
            firm_share: result.firm_share(),
        }
    }
}

fn write_dispatch_parquet(path: &Path, result: &RunResult, meta: &Metadata) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());
    let cols = columns(result);
    let socs = soc_columns(result);

    let ts_type = DataType::Timestamp(TimeUnit::Microsecond, Some(Arc::from("UTC")));
    let mut fields = vec![Field::new("utc_start", ts_type, false)];
    for col in &cols {
        fields.push(Field::new(
            format!("{}_gw", col.label),
            DataType::Float64,
            false,
        ));
    }
    for soc in &socs {
        fields.push(Field::new(
            format!("{}_gwh", soc.label),
            DataType::Float64,
            false,
        ));
    }
    for name in [
        "firm_supply_gw",
        "variable_supply_gw",
        "storage_discharge_gw",
        "firm_share",
    ] {
        fields.push(Field::new(name, DataType::Float64, false));
    }
    let schema = Arc::new(Schema::new(fields));

    let mut stamps = TimestampMicrosecondBuilder::new();
    for t in 0..result.periods() {
        stamps.append_value(result.timestamp_at(t).unix_micros());
    }
    let mut arrays: Vec<ArrayRef> = vec![Arc::new(stamps.finish().with_timezone("UTC"))];
    for col in &cols {
        let mut builder = Float64Builder::new();
        for &p in col.power {
            builder.append_value(p.as_gigawatts());
        }
        arrays.push(Arc::new(builder.finish()));
    }
    for soc in &socs {
        let mut builder = Float64Builder::new();
        for &e in soc.soc {
            builder.append_value(e.as_gigawatt_hours());
        }
        arrays.push(Arc::new(builder.finish()));
    }
    let reliability = ReliabilityColumns::of(result);
    for values in [
        &reliability.firm,
        &reliability.variable,
        &reliability.storage_discharge,
    ] {
        let mut builder = Float64Builder::new();
        for &p in values {
            builder.append_value(p.as_gigawatts());
        }
        arrays.push(Arc::new(builder.finish()));
    }
    {
        let mut builder = Float64Builder::new();
        for &share in &reliability.firm_share {
            builder.append_value(share);
        }
        arrays.push(Arc::new(builder.finish()));
    }
    let batch = RecordBatch::try_new(schema.clone(), arrays).map_err(|e| err(&e))?;

    // The docs/06 metadata block goes into the Parquet footer key-value
    // metadata.
    let mut kv = Vec::new();
    for (key, value) in meta.pairs() {
        kv.push(parquet::file::metadata::KeyValue::new(
            key.to_owned(),
            value,
        ));
    }
    for (data_path, hash) in &meta.data_files {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("data_file_sha256:{data_path}"),
            hash.clone(),
        ));
    }
    for (data_path, attribution) in &meta.input_manifests {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("input_manifest:{data_path}"),
            format!("{} sha256={}", attribution.manifest, attribution.sha256),
        ));
    }
    let props = parquet::file::properties::WriterProperties::builder()
        .set_key_value_metadata(Some(kv))
        .build();

    let file = std::fs::File::create(path).map_err(|e| err(&e))?;
    let mut writer =
        parquet::arrow::ArrowWriter::try_new(file, schema, Some(props)).map_err(|e| err(&e))?;
    writer.write(&batch).map_err(|e| err(&e))?;
    writer.close().map_err(|e| err(&e))?;
    Ok(())
}

fn monthly_mix_csv(result: &RunResult, meta: &Metadata) -> String {
    let cols = columns(result);
    let mut text = metadata_comment_block(meta);
    text.push_str("# per-calendar-month energy, GWh\nmonth");
    for col in &cols {
        text.push_str(&format!(",{}_gwh", col.label));
    }
    text.push('\n');
    let keys: Vec<(i64, u8)> = result
        .monthly_energy(&result.demand)
        .keys()
        .copied()
        .collect();
    let monthly: Vec<BTreeMap<(i64, u8), Energy>> = cols
        .iter()
        .map(|col| result.monthly_energy(col.power))
        .collect();
    for key in keys {
        text.push_str(&format!("{:04}-{:02}", key.0, key.1));
        for series in &monthly {
            text.push_str(&format!(",{}", series[&key].as_gigawatt_hours()));
        }
        text.push('\n');
    }
    text
}

// ---------------------------------------------------------------------
// Q5 heating-overlay outputs (D9 rule 6b: per-period heating electrical
// demand, total and per-entry; per-period delivered heat; the pinned
// constants and any per-entry overrides echoed). Written ONLY when the
// scenario declares a heating block — scenarios without one produce
// byte-identical outputs to pre-v5 (the dispatch digest never moves).
// Residual-load/decomposition machinery sees heating inside demand — no
// special-casing anywhere downstream.
// ---------------------------------------------------------------------

/// The heating CSV data section (header + rows, no metadata comments) —
/// also the input to the heating digest. Columns: `utc_start`,
/// delivered heat (thermal GW), total electrical demand, then one
/// electrical column per portfolio entry (scenario order).
fn heating_csv_data_section(overlay: &grid_core::heating::HeatingOverlay) -> String {
    let mut text = String::from("utc_start,delivered_heat_gw,heating_electrical_total_gw");
    for entry in &overlay.entries {
        text.push_str(&format!(",heating_{}_gw", entry.kind));
    }
    text.push('\n');
    for t in 0..overlay.electrical_total.len() {
        text.push_str(&overlay.start.plus_periods(t as i64).to_string());
        text.push_str(&format!(
            ",{},{}",
            overlay.delivered_heat[t].as_gigawatts(),
            overlay.electrical_total[t].as_gigawatts()
        ));
        for entry in &overlay.entries {
            text.push_str(&format!(",{}", entry.electrical[t].as_gigawatts()));
        }
        text.push('\n');
    }
    text
}

fn write_heating_parquet(
    path: &Path,
    overlay: &grid_core::heating::HeatingOverlay,
    meta: &Metadata,
) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());
    let ts_type = DataType::Timestamp(TimeUnit::Microsecond, Some(Arc::from("UTC")));
    let mut fields = vec![
        Field::new("utc_start", ts_type, false),
        Field::new("delivered_heat_gw", DataType::Float64, false),
        Field::new("heating_electrical_total_gw", DataType::Float64, false),
    ];
    for entry in &overlay.entries {
        fields.push(Field::new(
            format!("heating_{}_gw", entry.kind),
            DataType::Float64,
            false,
        ));
    }
    let schema = Arc::new(Schema::new(fields));

    let periods = overlay.electrical_total.len();
    let mut stamps = TimestampMicrosecondBuilder::new();
    for t in 0..periods {
        stamps.append_value(overlay.start.plus_periods(t as i64).unix_micros());
    }
    let mut arrays: Vec<ArrayRef> = vec![Arc::new(stamps.finish().with_timezone("UTC"))];
    for series in std::iter::once(&overlay.delivered_heat)
        .chain(std::iter::once(&overlay.electrical_total))
        .chain(overlay.entries.iter().map(|e| &e.electrical))
    {
        let mut builder = Float64Builder::new();
        for &p in series {
            builder.append_value(p.as_gigawatts());
        }
        arrays.push(Arc::new(builder.finish()));
    }
    let batch = RecordBatch::try_new(schema.clone(), arrays).map_err(|e| err(&e))?;

    let mut kv = Vec::new();
    for (key, value) in meta.pairs() {
        kv.push(parquet::file::metadata::KeyValue::new(
            key.to_owned(),
            value,
        ));
    }
    for (data_path, hash) in &meta.data_files {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("data_file_sha256:{data_path}"),
            hash.clone(),
        ));
    }
    for (data_path, attribution) in &meta.input_manifests {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("input_manifest:{data_path}"),
            format!("{} sha256={}", attribution.manifest, attribution.sha256),
        ));
    }
    let props = parquet::file::properties::WriterProperties::builder()
        .set_key_value_metadata(Some(kv))
        .build();
    let file = std::fs::File::create(path).map_err(|e| err(&e))?;
    let mut writer =
        parquet::arrow::ArrowWriter::try_new(file, schema, Some(props)).map_err(|e| err(&e))?;
    writer.write(&batch).map_err(|e| err(&e))?;
    writer.close().map_err(|e| err(&e))?;
    Ok(())
}

/// The `[results.heating]` summary section: the pinned constants
/// (k, DHW rate, damping, lag, deratings, cop_const), per-year
/// delivered-heat totals (the inter-annual spread is a FINDING, never
/// normalised away — D9 rule 3), and per-entry effective parameters
/// with overrides flagged.
fn heating_summary_section(
    overlay: &grid_core::heating::HeatingOverlay,
    heating_digest: &str,
) -> String {
    let dt_h = 0.5;
    let c = &overlay.constants;
    let mut text = String::from("\n[results.heating]\n");
    text.push_str(&format!(
        "heating_digest_sha256 = {}\n",
        toml_quote(heating_digest)
    ));
    text.push_str(&format!(
        "k_gw_per_kelvin = {}\n",
        c.k.as_gigawatts_per_kelvin()
    ));
    text.push_str(&format!("dhw_rate_gw = {}\n", c.dhw_rate.as_gigawatts()));
    text.push_str(&format!(
        "mean_annual_degree_hours_c_h = {}\n",
        c.mean_annual_degree_hours.as_celsius_hours()
    ));
    text.push_str(&format!(
        "record_start = {}\n",
        toml_quote(&c.record_start.to_string())
    ));
    text.push_str(&format!("record_years = {}\n", c.record_years));
    text.push_str(&format!(
        "electrified_quantum_twh = {}\n",
        c.electrified_quantum.as_gigawatt_hours() / 1000.0
    ));
    text.push_str(&format!("t_base_c = {}\n", c.t_base.as_celsius()));
    text.push_str(&format!(
        "ground_surface_mean_c = {}\n",
        c.ground.surface_mean.as_celsius()
    ));
    text.push_str(&format!(
        "ground_surface_amplitude_c = {}\n",
        c.ground.surface_amplitude.as_celsius()
    ));
    text.push_str(&format!("ground_damping = {}\n", c.ground.damping.value()));
    text.push_str(&format!(
        "ground_lag_days = {}\n",
        c.ground.lag.as_hours() / 24.0
    ));
    let horizon_delivered: f64 = overlay
        .delivered_heat
        .iter()
        .map(|p| p.as_gigawatts() * dt_h)
        .sum();
    let horizon_electrical: f64 = overlay
        .electrical_total
        .iter()
        .map(|p| p.as_gigawatts() * dt_h)
        .sum();
    text.push_str(&format!(
        "delivered_heat_twh = {}\n",
        horizon_delivered / 1000.0
    ));
    text.push_str(&format!(
        "electrical_twh = {}\n",
        horizon_electrical / 1000.0
    ));

    // Per-calendar-year delivered heat over the horizon (rule 3: a
    // reported output whose spread is a finding).
    text.push_str("\n[results.heating.delivered_heat_per_year_twh]\n");
    let mut current: Option<(i64, f64)> = None;
    let mut per_year: Vec<(i64, f64)> = Vec::new();
    for (t, p) in overlay.delivered_heat.iter().enumerate() {
        let (year, _, _) = overlay.start.plus_periods(t as i64).civil_date();
        match &mut current {
            Some((y, acc)) if *y == year => *acc += p.as_gigawatts() * dt_h,
            _ => {
                if let Some(done) = current.take() {
                    per_year.push(done);
                }
                current = Some((year, p.as_gigawatts() * dt_h));
            }
        }
    }
    if let Some(done) = current {
        per_year.push(done);
    }
    for (year, gwh) in per_year {
        text.push_str(&format!("\"{year}\" = {}\n", gwh / 1000.0));
    }

    // Per-entry effective parameters and series totals; overrides can
    // never hide (the reliability/inertia precedent).
    for entry in &overlay.entries {
        text.push_str(&format!("\n[results.heating.entries.{}]\n", entry.kind));
        text.push_str(&format!("share = {}\n", entry.share.value()));
        let electrical: f64 = entry
            .electrical
            .iter()
            .map(|p| p.as_gigawatts() * dt_h)
            .sum();
        text.push_str(&format!("electrical_twh = {}\n", electrical / 1000.0));
        if let Some(curve) = entry.params.cop_curve {
            text.push_str(&format!(
                "cop_curve = [{}, {}, {}]\n",
                curve[0], curve[1], curve[2]
            ));
        }
        if let Some(factor) = entry.params.correction_factor {
            text.push_str(&format!("correction_factor = {}\n", factor.value()));
        }
        if let Some(factor) = entry.params.rhpp_derating {
            text.push_str(&format!("rhpp_derating = {}\n", factor.value()));
        }
        if let Some(offset) = entry.params.source_offset {
            text.push_str(&format!("source_offset_k = {}\n", offset.as_celsius()));
        }
        if let Some(cop) = entry.params.cop_const {
            text.push_str(&format!("cop_const = {cop}\n"));
        }
        // The D16 geothermal resource depth (schema v8): a scenario
        // field, not a reference override — echoed on its own line.
        if let Some(depth) = entry.params.resource_depth {
            text.push_str(&format!("resource_depth_m = {}\n", depth.as_metres()));
        }
        text.push_str(&format!(
            "overridden = [{}]\n",
            entry
                .params
                .overridden
                .iter()
                .map(|f| toml_quote(f))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    text
}

/// Write the heating output pair (`heating<suffix>.{csv,parquet}`) and
/// return the summary section. `suffix` is empty on the single-zone
/// path and `_<zone>` per zone on the multi-zone path.
fn write_heating_outputs(
    out_dir: &Path,
    suffix: &str,
    overlay: &grid_core::heating::HeatingOverlay,
    meta: &Metadata,
) -> Result<(String, String), String> {
    let data_section = heating_csv_data_section(overlay);
    let digest = format!("{:x}", Sha256::digest(data_section.as_bytes()));
    let csv_path = out_dir.join(format!("heating{suffix}.csv"));
    std::fs::write(
        &csv_path,
        format!("{}{data_section}", metadata_comment_block(meta)),
    )
    .map_err(|e| format!("cannot write {}: {e}", csv_path.display()))?;
    write_heating_parquet(
        &out_dir.join(format!("heating{suffix}.parquet")),
        overlay,
        meta,
    )?;
    Ok((heating_summary_section(overlay, &digest), digest))
}

/// The `[results.vehicle_charging]` summary section
/// (`vehicle-charging-sweep`): what the run assumed about when vehicles
/// charge. Each segment's share is of ALL vehicle energy, with its
/// pattern and source, or the mark of a test shape; a managed share is
/// stated as the limit case it is.
fn vehicle_charging_section(overlay: &grid_core::ev::EvOverlay) -> String {
    let managed = overlay.managed.as_ref().map_or(0.0, |m| m.share);
    let mut text = format!("\n[results.vehicle_charging]\nmanaged_share = {managed:?}\n");
    if managed > 0.0 {
        text.push_str(&format!(
            "managed_share_note = {}\n",
            toml_quote(
                "A limit case, not a forecast: this share of each day's vehicle energy is \
                 placed in the day's hours of lowest demand net of wind and sun. No plug-in \
                 times, charger ratings or forecast errors are respected."
            )
        ));
    }
    for segment in &overlay.segments {
        text.push_str(&format!(
            "\n[[results.vehicle_charging.segments]]\nshare = {:?}\nprofile = {}\n\
             test_shape = {}\n",
            segment.share,
            toml_quote(segment.profile.as_str()),
            segment.profile.is_test_shape()
        ));
        if let Some(pattern) = &segment.pattern {
            text.push_str(&format!("pattern = {}\n", toml_quote(pattern)));
        }
        if let Some(source) = &segment.source {
            text.push_str(&format!("source = {}\n", toml_quote(source)));
        }
    }
    text
}

// ---------------------------------------------------------------------
// Stage 2 pricing outputs.
// ---------------------------------------------------------------------

/// The prices CSV data section (header + rows, no metadata comments) —
/// also the input to the prices digest. Columns: `utc_start`, the SMP,
/// the price-setting technology (empty in must-take-only periods), then
/// one SRMC column per priced technology (alphabetical).
fn prices_csv_data_section(
    result: &RunResult,
    pricing_inputs: &PricingInputs,
    priced: &PricingResult,
) -> String {
    let mut text = String::from("utc_start,smp_gbp_per_mwh,price_setter");
    for tech in pricing_inputs.srmc.keys() {
        text.push_str(&format!(",srmc_{tech}_gbp_per_mwh"));
    }
    text.push('\n');
    for t in 0..result.periods() {
        text.push_str(&result.timestamp_at(t).to_string());
        text.push_str(&format!(",{}", priced.smp[t].as_pounds_per_megawatt_hour()));
        text.push(',');
        if let Some(tech) = &priced.setter[t] {
            text.push_str(tech.as_str());
        }
        for srmc in pricing_inputs.srmc.values() {
            text.push_str(&format!(
                ",{}",
                srmc.values()[t].as_pounds_per_megawatt_hour()
            ));
        }
        text.push('\n');
    }
    text
}

fn write_prices_parquet(
    path: &Path,
    result: &RunResult,
    pricing_inputs: &PricingInputs,
    priced: &PricingResult,
    meta: &Metadata,
) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());

    let ts_type = DataType::Timestamp(TimeUnit::Microsecond, Some(Arc::from("UTC")));
    let mut fields = vec![
        Field::new("utc_start", ts_type, false),
        Field::new("smp_gbp_per_mwh", DataType::Float64, false),
        Field::new("price_setter", DataType::Utf8, false),
    ];
    for tech in pricing_inputs.srmc.keys() {
        fields.push(Field::new(
            format!("srmc_{tech}_gbp_per_mwh"),
            DataType::Float64,
            false,
        ));
    }
    let schema = Arc::new(Schema::new(fields));

    let mut stamps = TimestampMicrosecondBuilder::new();
    let mut smp = Float64Builder::new();
    let mut setter = StringBuilder::new();
    for t in 0..result.periods() {
        stamps.append_value(result.timestamp_at(t).unix_micros());
        smp.append_value(priced.smp[t].as_pounds_per_megawatt_hour());
        setter.append_value(priced.setter[t].as_ref().map_or("", |tech| tech.as_str()));
    }
    let mut arrays: Vec<ArrayRef> = vec![
        Arc::new(stamps.finish().with_timezone("UTC")),
        Arc::new(smp.finish()),
        Arc::new(setter.finish()),
    ];
    for srmc in pricing_inputs.srmc.values() {
        let mut builder = Float64Builder::new();
        for price in srmc.values() {
            builder.append_value(price.as_pounds_per_megawatt_hour());
        }
        arrays.push(Arc::new(builder.finish()));
    }
    let batch = RecordBatch::try_new(schema.clone(), arrays).map_err(|e| err(&e))?;

    let mut kv = Vec::new();
    for (key, value) in meta.pairs() {
        kv.push(parquet::file::metadata::KeyValue::new(
            key.to_owned(),
            value,
        ));
    }
    for (data_path, hash) in &meta.data_files {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("data_file_sha256:{data_path}"),
            hash.clone(),
        ));
    }
    for (data_path, attribution) in &meta.input_manifests {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("input_manifest:{data_path}"),
            format!("{} sha256={}", attribution.manifest, attribution.sha256),
        ));
    }
    let props = parquet::file::properties::WriterProperties::builder()
        .set_key_value_metadata(Some(kv))
        .build();

    let file = std::fs::File::create(path).map_err(|e| err(&e))?;
    let mut writer =
        parquet::arrow::ArrowWriter::try_new(file, schema, Some(props)).map_err(|e| err(&e))?;
    writer.write(&batch).map_err(|e| err(&e))?;
    writer.close().map_err(|e| err(&e))?;
    Ok(())
}

/// Combined (offshore + onshore) DELIVERED wind output: the D3
/// total-wind convention on the delivered basis (pro-rata share of the
/// pooled curtailment — `grid_adequacy::pricing`); `None` if the fleet
/// has no wind.
fn total_wind_delivered(result: &RunResult) -> Result<Option<Vec<Power>>, String> {
    let delivered = grid_adequacy::delivered_renewable_power(result).map_err(|e| e.to_string())?;
    let mut total = vec![Power::gigawatts(0.0); result.periods()];
    let mut any = false;
    for (series, delivered_power) in result.renewables.iter().zip(&delivered) {
        if !matches!(series.tech.as_str(), "offshore_wind" | "onshore_wind") {
            continue;
        }
        any = true;
        for (acc, &p) in total.iter_mut().zip(delivered_power) {
            *acc = *acc + p;
        }
    }
    Ok(any.then_some(total))
}

/// Combined (offshore + onshore) model wind output — the D3 total-wind
/// convention on the model side; `None` if the fleet has no wind.
fn total_wind(result: &RunResult) -> Option<Vec<Power>> {
    let wind: Vec<&[Power]> = result
        .renewables
        .iter()
        .filter(|s| matches!(s.tech.as_str(), "offshore_wind" | "onshore_wind"))
        .map(|s| s.power.as_slice())
        .collect();
    if wind.is_empty() {
        return None;
    }
    let mut total = vec![Power::gigawatts(0.0); result.periods()];
    for series in wind {
        for (acc, &p) in total.iter_mut().zip(series) {
            *acc = *acc + p;
        }
    }
    Some(total)
}

/// The share (%) of periods where the observed price sits within ±20 %
/// of the CCGT SRMC — the *price-consistency* framing of the gas-
/// marginal statistic (definition A of the price-pack report §4;
/// observed 2024 value ≈ 64 %). docs/04 requires both framings reported;
/// the behavioural framing is the model's price-setter flag.
fn observed_within_20pct_of_ccgt_srmc(pricing_inputs: &PricingInputs) -> Option<f64> {
    let observed = pricing_inputs.observed_price.as_ref()?;
    let srmc = pricing_inputs
        .srmc
        .get(&grid_core::scenario::TechId::new("ccgt"))?;
    let within = observed
        .values()
        .iter()
        .zip(srmc.values())
        .filter(|(p, s)| {
            (p.as_pounds_per_megawatt_hour() - s.as_pounds_per_megawatt_hour()).abs()
                <= 0.2 * s.as_pounds_per_megawatt_hour()
        })
        .count();
    Some(100.0 * within as f64 / observed.len() as f64)
}

/// What the emissions total covers (m-12, F-35 mark 2). Only plant with a
/// sourced factor for electricity is counted, so the total is never the
/// power system's. It says what is in it, and what is not: imports; biomass
/// (its biogenic CO2 is left out by convention, as the UK ETS does); the
/// "other" category (mixed biomass, waste, miscellaneous); and any other
/// plant with no factor.
fn emissions_scope(result: &RunResult, priced: &PricingResult) -> String {
    let counted: Vec<&str> = priced.emissions.iter().map(|e| e.tech.as_str()).collect();
    let uncounted: Vec<&str> = result
        .thermal
        .iter()
        .map(|series| series.tech.as_str())
        .filter(|tech| !counted.contains(tech))
        .collect();
    let left_out = "imports are not counted; biomass's biogenic CO2 is left out by convention; \
                    the 'other' category (mixed biomass, waste) is not counted";
    if uncounted.is_empty() {
        return format!("{} only; {left_out}", counted.join("+"));
    }
    format!(
        "{} only; no factor for electricity held for {}; {left_out}",
        counted.join("+"),
        uncounted.join(", ")
    )
}

/// The `[results.pricing]` summary block.
fn pricing_summary_section(
    result: &RunResult,
    pricing_inputs: &PricingInputs,
    priced: &PricingResult,
    prices_digest: &str,
) -> Result<String, String> {
    let priced_techs: Vec<&str> = pricing_inputs.srmc.keys().map(|t| t.as_str()).collect();
    let gas_share = 100.0 * price_setting_share(&priced.setter, &priced_techs);
    let must_take_only = 100.0 * priced.setter.iter().filter(|s| s.is_none()).count() as f64
        / result.periods() as f64;

    let mut text = String::from("\n[results.pricing]\n");
    text.push_str(&format!(
        "prices_digest_sha256 = {}\n",
        toml_quote(prices_digest)
    ));
    text.push_str(&format!(
        "smp_time_weighted_mean_gbp_per_mwh = {}\n",
        priced.smp_time_weighted_mean.as_pounds_per_megawatt_hour()
    ));
    // Both gas-marginal framings (docs/04 Stage 2): the model's
    // behavioural price-setter flag, and the observed-price consistency
    // with the CCGT SRMC.
    text.push_str(&format!("pct_periods_gas_price_setting = {gas_share}\n"));
    text.push_str(&format!("pct_periods_must_take_only = {must_take_only}\n"));
    if let Some(pct) = observed_within_20pct_of_ccgt_srmc(pricing_inputs) {
        text.push_str(&format!(
            "pct_observed_price_within_20pct_of_ccgt_srmc = {pct}\n"
        ));
    }
    text.push_str(&format!("unserved_periods = {}\n", priced.unserved_periods));

    if let Some(wind) = total_wind(result) {
        let capture = capture_price(&wind, &priced.smp).map_err(|e| e.to_string())?;
        let ratio = capture_ratio(&wind, &priced.smp).map_err(|e| e.to_string())?;
        if let (Some(capture), Some(ratio)) = (capture, ratio) {
            text.push_str(&format!(
                "wind_capture_price_gbp_per_mwh = {}\n",
                capture.as_pounds_per_megawatt_hour()
            ));
            text.push_str(&format!("wind_capture_ratio = {ratio}\n"));
        }
    }
    // Delivered-basis wind capture, ADDED alongside the potential-basis
    // keys above (Package A; both conventions in prose at
    // `grid_adequacy::pricing`).
    if let Some(wind) = total_wind_delivered(result)? {
        let capture = capture_price(&wind, &priced.smp).map_err(|e| e.to_string())?;
        let ratio = capture_ratio(&wind, &priced.smp).map_err(|e| e.to_string())?;
        if let (Some(capture), Some(ratio)) = (capture, ratio) {
            text.push_str(&format!(
                "wind_capture_price_delivered_gbp_per_mwh = {}\n",
                capture.as_pounds_per_megawatt_hour()
            ));
            text.push_str(&format!("wind_capture_ratio_delivered = {ratio}\n"));
        }
    }

    text.push_str(&format!(
        "emissions_scope = {}\n",
        toml_quote(&emissions_scope(result, priced))
    ));
    text.push_str(&format!(
        "total_co2_mt = {}\n",
        priced.total_co2.as_tonnes_co2() / 1e6
    ));
    text.push_str(&format!(
        "total_co2e_mt = {}\n",
        priced.total_co2e.as_tonnes_co2() / 1e6
    ));

    if let Some(realism) = &priced.realism {
        // Reported, not gated (docs/04 Stage 2): observed benchmarks are
        // median P/SRMC 0.955 (note the reciprocal direction) and
        // monthly corr 0.85.
        text.push_str(&format!(
            "median_model_smp_over_observed_mid = {}\n",
            realism.median_model_over_observed
        ));
        text.push_str(&format!(
            "monthly_corr_model_smp_vs_observed_mid = {}\n",
            realism.monthly_correlation
        ));
    }

    for tech in &priced.technologies {
        text.push_str(&format!("\n[results.pricing.technologies.{}]\n", tech.tech));
        text.push_str(&format!(
            "energy_twh = {}\n",
            tech.energy.as_gigawatt_hours() / 1000.0
        ));
        text.push_str(&format!(
            "revenue_m_gbp = {}\n",
            tech.revenue.as_pounds() / 1e6
        ));
        if let Some(capture) = tech.capture_price {
            text.push_str(&format!(
                "capture_price_gbp_per_mwh = {}\n",
                capture.as_pounds_per_megawatt_hour()
            ));
        }
        if let Some(ratio) = tech.capture_ratio {
            text.push_str(&format!("capture_ratio = {ratio}\n"));
        }
        // Delivered basis, added alongside (Package A) — coincides with
        // the potential basis for thermal and at zero curtailment.
        text.push_str(&format!(
            "energy_delivered_twh = {}\n",
            tech.energy_delivered.as_gigawatt_hours() / 1000.0
        ));
        text.push_str(&format!(
            "revenue_delivered_m_gbp = {}\n",
            tech.revenue_delivered.as_pounds() / 1e6
        ));
        if let Some(capture) = tech.capture_price_delivered {
            text.push_str(&format!(
                "capture_price_delivered_gbp_per_mwh = {}\n",
                capture.as_pounds_per_megawatt_hour()
            ));
        }
        if let Some(ratio) = tech.capture_ratio_delivered {
            text.push_str(&format!("capture_ratio_delivered = {ratio}\n"));
        }
    }

    for emissions in &priced.emissions {
        text.push_str(&format!(
            "\n[results.pricing.emissions.{}]\n",
            emissions.tech
        ));
        text.push_str(&format!(
            "co2_kt = {}\n",
            emissions.co2.as_tonnes_co2() / 1e3
        ));
        text.push_str(&format!(
            "co2e_kt = {}\n",
            emissions.co2e.as_tonnes_co2() / 1e3
        ));
    }
    Ok(text)
}

fn toml_quote(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// Rust prints a NaN as `NaN`; TOML spells it `nan`.
fn toml_numbers(summary: &str) -> String {
    summary.replace(" = NaN\n", " = nan\n")
}

/// The storage plausibility block (`storage-diagnostics` change):
/// per-store realised utilisation, the untested-store signal, and the
/// three assumption flags — pure accounting over the completed run
/// ([`grid_adequacy::diagnostics`]), so nothing here can move a result.
///
/// Emitted as its OWN table rather than folded into
/// `[results.storage.<label>]` so every pre-existing key stays where it
/// was, byte for byte.
///
/// `prefix` is the parent table path (`results` single-zone,
/// `results.zones."<id>"` per zone in a multi-zone run).
fn storage_diagnostics_section(
    prefix: &str,
    zone: &grid_core::scenario::ZoneSpec,
    result: &RunResult,
) -> Result<String, String> {
    let diagnostics = grid_adequacy::diagnose_storage(zone, result).map_err(|e| e.to_string())?;
    if diagnostics.stores.is_empty() {
        return Ok(String::new());
    }
    let mut text = format!("\n[{prefix}.storage_diagnostics]\n");
    text.push_str(&format!("horizon_years = {}\n", diagnostics.horizon_years));
    text.push_str(&format!(
        "cycle_definition = {}\n",
        toml_quote(grid_adequacy::CYCLE_DEFINITION)
    ));
    text.push_str(&format!(
        "binding_basis = {}\n",
        toml_quote(grid_adequacy::BINDING_BASIS)
    ));
    text.push_str(&format!(
        "storage_state_carries_across_years = {}\n",
        !diagnostics.per_year_batch
    ));
    let periods = result.periods();
    for store in &diagnostics.stores {
        text.push_str(&format!(
            "\n[{prefix}.storage_diagnostics.{}]\n",
            store.label
        ));
        text.push_str(&format!(
            "energy_capacity_gwh = {}\n",
            store.energy_capacity.as_gigawatt_hours()
        ));
        text.push_str(&format!(
            "power_rating_gw = {}\n",
            store.power_rating.as_gigawatts()
        ));
        text.push_str(&format!(
            "full_equivalent_cycles = {}\n",
            store.full_equivalent_cycles
        ));
        text.push_str(&format!(
            "full_equivalent_cycles_per_year = {}\n",
            store.full_equivalent_cycles_per_year
        ));
        text.push_str(&format!(
            "periods_soc_limited_discharge = {}\n",
            store.periods_soc_limited_discharge
        ));
        // D2: an untested store SAYS SO. A zero count is ambiguous
        // between "never constrained" and "not measured", and removing
        // that ambiguity is the whole point of the change. The verdict
        // draws the three-way distinction — inert, ample-but-untested,
        // binding — because "never binding" alone conflates the first
        // two, and they are very different claims.
        text.push_str(&format!(
            "verdict = {}\n",
            toml_quote(store.verdict().as_sentence())
        ));
        text.push_str(&format!(
            "binding = {}\n",
            toml_quote(&if store.never_binding {
                format!(
                    "never binding over {periods} periods — this run does not establish where \
                     this store's limit is, whatever its unserved energy says"
                )
            } else {
                format!(
                    "state of charge limited discharge in {} of {periods} periods",
                    store.periods_soc_limited_discharge
                )
            })
        ));
        text.push_str(&format!(
            "periods_full_during_curtailment = {}\n",
            store.periods_full_during_curtailment
        ));
        text.push_str(&format!(
            "initial_soc_gwh = {}\n",
            store.initial_soc.as_gigawatt_hours()
        ));
        text.push_str(&format!(
            "initial_soc_source = {}\n",
            toml_quote(if store.initial_soc_declared {
                "declared in the scenario"
            } else {
                "defaulted to a full store (D4) — an adequacy-favourable default, not a choice"
            })
        ));
        text.push_str(&format!(
            "initial_state_dominates = {}\n",
            store.initial_state_dominates
        ));
        if store.initial_state_dominates {
            text.push_str(&format!(
                "initial_state_note = {}\n",
                toml_quote(
                    "energy capacity exceeds what this horizon could accumulate at the store's \
                     power rating: the initial state of charge, not the weather, determines the \
                     result"
                )
            ));
        }
        text.push_str(&format!("horizon_bounded = {}\n", store.horizon_bounded));
        if store.horizon_bounded {
            text.push_str(&format!(
                "horizon_bounded_note = {}\n",
                toml_quote(
                    "minimum state of charge falls in the final period: the store may have \
                     continued falling had the horizon continued — the run ended, the store \
                     did not necessarily cope"
                )
            ));
        }
        text.push_str(&format!(
            "max_soc_at = {}\n",
            toml_quote(&result.timestamp_at(store.max_soc_period).to_string())
        ));
        // Realised work by timescale band — the same four bands the
        // engine uses to describe storage REQUIREMENT, so the two sit on
        // one axis. Depths are not shares of a whole (see
        // grid_adequacy::diagnostics::RealisedBand): they can sum to
        // more than the realised depth, and one band can exceed it.
        if let Some(work) = &store.realised_work {
            text.push_str(&format!(
                "realised_depth_gwh = {}\n",
                work.depth.as_gigawatt_hours()
            ));
            text.push_str(&format!(
                "realised_depth_share_of_capacity = {}\n",
                if store.energy_capacity.as_gigawatt_hours() > 0.0 {
                    work.depth.as_gigawatt_hours() / store.energy_capacity.as_gigawatt_hours()
                } else {
                    0.0
                }
            ));
            text.push_str(&format!(
                "\n[{prefix}.storage_diagnostics.{}.realised_work_by_band_gwh]\n",
                store.label
            ));
            text.push_str(&format!(
                "basis = {}\n",
                toml_quote(
                    "store depth each timescale's cycling alone consumed, on the same axis as \
                     the storage requirement; NOT shares of a total — ranges are subadditive, \
                     so the four can sum to more than the realised depth"
                )
            ));
            for band in &work.bands {
                text.push_str(&format!(
                    "{} = {}\n",
                    band.band.as_str(),
                    band.depth.as_gigawatt_hours()
                ));
            }
        }
    }
    text.push_str(&storage_benchmark_block(prefix, result)?);
    Ok(text)
}

/// The published storage benchmark beside our own measurement, binned
/// the source's way (residual-demand events up to a day, up to a week,
/// longer). The basis travels with every number: a benchmark quoted
/// without it reads as a target, and this one is not one.
fn storage_benchmark_block(prefix: &str, result: &RunResult) -> Result<String, String> {
    let measured = grid_adequacy::residual_demand_bins(result).map_err(|e| e.to_string())?;
    let published = grid_adequacy::CCC_CB7_RESIDUAL_DEMAND_2040;
    let mut text = format!("\n[{prefix}.storage_benchmark]\n");
    text.push_str(&format!("source = {}\n", toml_quote(published.source)));
    text.push_str(&format!("published_year = {}\n", published.year));
    text.push_str(&format!(
        "published_weather_basis = {}\n",
        toml_quote(published.weather_basis)
    ));
    text.push_str(&format!(
        "basis_caveat = {}\n",
        toml_quote(published.basis_caveat)
    ));
    text.push_str(&format!(
        "measured_basis = {}\n",
        toml_quote(
            "residual demand = max(0, demand − must-take supply) per period; an event is a \
             maximal run of consecutive periods with residual demand, binned by its length; \
             storage share = storage discharge / residual demand within those events"
        )
    ));
    for (bin, benchmark) in measured.bins.iter().zip(&published.bins) {
        text.push_str(&format!("\n[{prefix}.storage_benchmark.{}]\n", bin.label));
        text.push_str(&format!("events = {}\n", bin.events));
        text.push_str(&format!(
            "residual_demand_twh = {}\n",
            bin.residual_demand.as_gigawatt_hours() / 1000.0
        ));
        text.push_str(&format!(
            "storage_discharge_twh = {}\n",
            bin.storage_discharge.as_gigawatt_hours() / 1000.0
        ));
        text.push_str(&format!("measured_storage_share = {}\n", bin.storage_share));
        text.push_str(&format!(
            "published_flexibility_share = {}\n",
            benchmark.flexibility_share
        ));
        text.push_str(&format!(
            "published_flexibility_includes = {}\n",
            toml_quote("grid storage AND smart demand flexibility, which our scenarios exclude")
        ));
    }
    Ok(text)
}

fn summary_toml(result: &RunResult, meta: &Metadata, digest: &str) -> String {
    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    let mut text = String::from("# grid-cli run summary (docs/06)\n[metadata]\n");
    for (key, value) in meta.pairs() {
        let value = if key == "schema_version" {
            value
        } else {
            toml_quote(&value)
        };
        text.push_str(&format!("{key} = {value}\n"));
    }
    text.push_str(&meta.identity_keys_toml());
    text.push_str("\n[metadata.data_files]\n");
    for (path, hash) in &meta.data_files {
        text.push_str(&format!("{} = {}\n", toml_quote(path), toml_quote(hash)));
    }
    text.push_str(&meta.reference_files_toml());
    if !meta.input_manifests.is_empty() {
        text.push_str("\n[metadata.input_manifests]\n");
        for (path, attribution) in &meta.input_manifests {
            text.push_str(&format!(
                "{} = {{ manifest = {}, sha256 = {} }}\n",
                toml_quote(path),
                toml_quote(&attribution.manifest),
                toml_quote(&attribution.sha256)
            ));
        }
    }
    text.push_str(&format!(
        "\n[results]\nperiods = {}\nresult_digest_sha256 = {}\n",
        result.periods(),
        toml_quote(digest)
    ));
    text.push_str(&format!(
        "demand_twh = {}\n",
        twh(result.total_demand_energy())
    ));
    text.push_str(&format!(
        "net_imports_twh = {}\n",
        twh(result.net_imports_energy())
    ));
    text.push_str(&format!(
        "curtailment_twh = {}\n",
        twh(result.total_curtailment())
    ));
    text.push_str(&format!(
        "unserved_twh = {}\n",
        twh(result.total_unserved())
    ));
    text.push_str("\n[results.energy_twh]\n");
    for col in columns(result) {
        if col.label == "demand" || col.label == "curtailment" || col.label == "unserved" {
            continue;
        }
        text.push_str(&format!(
            "{} = {}\n",
            col.label,
            twh(RunResult::total_energy(col.power))
        ));
    }
    // Per-store aggregates (docs/03 outputs: storage min/max SoC).
    for store in &result.stores {
        text.push_str(&format!("\n[results.storage.{}]\n", store.label));
        text.push_str(&format!(
            "charge_twh = {}\n",
            twh(RunResult::total_energy(&store.charge))
        ));
        text.push_str(&format!(
            "discharge_twh = {}\n",
            twh(RunResult::total_energy(&store.discharge))
        ));
        if let (Some((min_index, min_soc)), Some(max_soc)) = (store.min_soc(), store.max_soc()) {
            text.push_str(&format!("min_soc_gwh = {}\n", min_soc.as_gigawatt_hours()));
            text.push_str(&format!(
                "min_soc_at = {}\n",
                toml_quote(&result.timestamp_at(min_index).to_string())
            ));
            text.push_str(&format!("max_soc_gwh = {}\n", max_soc.as_gigawatt_hours()));
        }
    }
    // Reliability accounting (gb-grid-margin methodology; see
    // grid_adequacy::result). The full classification is emitted so
    // overrides cannot hide.
    if let Some(stats) = result.firm_share_stats() {
        text.push_str("\n[results.reliability]\n");
        text.push_str(&format!("firm_share_mean = {}\n", stats.mean));
        text.push_str(&format!("firm_share_min = {}\n", stats.min));
        text.push_str(&format!("firm_share_p25 = {}\n", stats.p25));
        text.push_str(&format!(
            "periods_firm_share_below_0_5 = {}\n",
            stats.below_threshold
        ));
        text.push_str(&format!(
            "threshold = {}\n",
            grid_adequacy::FIRM_SHARE_ALARM_THRESHOLD
        ));
        text.push_str("\n[results.reliability.classification]\n");
        for series in result.renewables.iter().chain(&result.thermal) {
            text.push_str(&format!(
                "{} = {}\n",
                series.tech,
                toml_quote(series.reliability.as_str())
            ));
        }
        for series in &result.exogenous {
            text.push_str(&format!(
                "{} = {}\n",
                series.label,
                toml_quote(series.reliability.as_str())
            ));
        }
        for store in &result.stores {
            // The fourth category: storage is never folded into firm.
            text.push_str(&format!("{} = {}\n", store.label, toml_quote("storage")));
        }
        let overrides: Vec<_> = result
            .renewables
            .iter()
            .chain(&result.thermal)
            .filter(|s| s.reliability_overridden)
            .collect();
        if !overrides.is_empty() {
            text.push_str("\n[results.reliability.overrides]\n");
            for series in overrides {
                text.push_str(&format!(
                    "{} = {}\n",
                    series.tech,
                    toml_quote(series.reliability.as_str())
                ));
            }
        }
    }
    text
}

/// The `[results.shortfall]` section: unserved energy under both storage
/// rules, so that neither can be quoted as "the" figure
/// (`storage-and-must-run-dispatch`).
fn shortfall_section(
    both: &grid_adequacy::ShortfallUnderBothRules,
    run_policy: grid_core::scenario::DispatchPolicyKind,
) -> String {
    let mut text = format!(
        "\n[results.shortfall]\nreliability_standard_hours_per_year = {}\n",
        grid_adequacy::GB_RELIABILITY_STANDARD.as_hours()
    );
    // `storage-cycling`: the run's own unserved total is not an adequacy
    // figure under `cycling`; the two tables below are.
    if run_policy == grid_core::scenario::DispatchPolicyKind::Cycling {
        text.push_str(&format!(
            "run_policy = {}\nrun_policy_note = {}\n",
            toml_quote(run_policy.as_str()),
            toml_quote(
                "stores discharge ahead of the stack in this run: its unserved energy is \
                 not an adequacy figure; the shortfall under the two adequacy rules is below"
            )
        ));
    }
    for (rule, shortfall) in [("surplus_only", both.surplus_only), ("top_up", both.top_up)] {
        text.push_str(&format!(
            "\n[results.shortfall.{rule}]\nunserved_twh = {}\n\
             unserved_twh_per_year = {}\n\
             hours_short_per_year_plant_at_average_availability = {}\n\
             largest_gw = {}\n\
             within_three_hours_at_average_availability = {}\n",
            shortfall.unserved.as_gigawatt_hours() / 1000.0,
            shortfall.unserved_per_year.as_gigawatt_hours() / 1000.0,
            shortfall.time_short_per_year.as_hours(),
            shortfall.largest.as_gigawatts(),
            shortfall.within_three_hours_at_average_availability()
        ));
    }
    text
}

/// The `[results.curtailment_twh_by_import_rule]` section: curtailment is
/// quoted with the range that trade could make of it
/// (`import-convention-disclosure`).
fn import_range_section(range: &grid_adequacy::CurtailmentByImportRule) -> String {
    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    format!(
        "\n[results.curtailment_twh_by_import_rule]\n\
         # quote all three together, never one alone; frozen is the trade the\n\
         # scenario gives\n\
         frozen = {}\nstop_in_surplus = {}\nexport_in_surplus = {}\n\
         export_capacity_gw = {}\n",
        twh(range.frozen),
        twh(range.stop_in_surplus),
        twh(range.export_in_surplus),
        range.export_capacity.as_gigawatts()
    )
}

/// Why a run on a looped network, settled border by border, offers no flow
/// (R3-C3, `docs/10-limits.md`).
const FLOWS_NOT_OFFERED: &str = "flows, imports and constrained wind are not offered for this \
    network: it has a loop of links, and the rule that settles one border at a time gives \
    flows that change with the order the zones are listed in. Only the rule that settles \
    every border at once is free of that, and it needs a network without a loop. The flow \
    solve for looped networks is built after the release. See docs/10-limits.md";

/// Whether a multi-zone run's flows are refused: the network has a loop and
/// the rule is one that goes border by border. (The rule that settles every
/// border at once refuses a loop itself, before any run.)
fn flows_are_refused(scenario: &Scenario) -> bool {
    scenario.dispatch.flow_signal != grid_core::scenario::FlowSignal::Joint
        && grid_adequacy::links_form_a_loop(scenario)
}

/// Whether a scenario is the recorded year. It is told the same way the
/// price guard tells it: by the digest of its content, against the list of
/// files whose prices were checked against outturn (`offer_prices`).
fn is_the_recorded_year(scenario: &Scenario) -> bool {
    offer_prices(scenario).is_ok()
}

/// The `[results.store_rules]` section: energy not served, curtailment and
/// store output under each of the three store rules, the scenario's own
/// rule marked (R3-C2).
fn store_rules_section(table: &grid_adequacy::StoreRulesSideBySide) -> String {
    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    let mut text = format!(
        "\n[results.store_rules]\n\
         # No store rule the engine has both cycles daily and holds energy back for a\n\
         # shortage. Quote nothing under one rule alone. See docs/10-limits.md.\n\
         own_rule = {}\n",
        toml_quote(table.own_rule.as_str())
    );
    for row in &table.rows {
        text.push_str(&format!(
            "\n[results.store_rules.{}]\nis_own_rule = {}\nunserved_twh = {:?}\n\
             curtailment_twh = {:?}\nstore_output_twh = {:?}\n",
            row.rule.as_str(),
            row.rule == table.own_rule,
            twh(row.unserved),
            twh(row.curtailment),
            twh(row.store_output),
        ));
    }
    text
}

/// The same table, for the screen.
fn print_store_rules(table: &grid_adequacy::StoreRulesSideBySide) {
    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    println!(
        "  store rules side by side (no rule both cycles daily and holds energy back for a \
         shortage; quote nothing under one rule alone):"
    );
    println!(
        "    {:<36} {:>12} {:>14} {:>14}",
        "", "unserved TWh", "curtailed TWh", "store out TWh"
    );
    for row in &table.rows {
        let label = if row.rule == table.own_rule {
            format!("{} (this scenario's rule)", row.rule.as_str())
        } else {
            row.rule.as_str().to_owned()
        };
        println!(
            "    {:<36} {:>12.3} {:>14.3} {:>14.3}",
            label,
            twh(row.unserved),
            twh(row.curtailment),
            twh(row.store_output),
        );
    }
}

/// Execute `grid-cli run`.
pub fn execute(args: &RunArgs) -> Result<(), String> {
    let scenario = crate::provenance::load_scenario(&args.scenario, &args.base_dir)?;
    if scenario.zones.len() > 1 {
        // Stage 5: the multi-zone engine path (per-zone outputs +
        // links.csv). The single-zone path below is byte-untouched.
        return execute_multi(args, &scenario);
    }
    let inputs = load_run_inputs(&scenario, &args.base_dir).map_err(|e| e.to_string())?;
    let result = grid_adequacy::run(&scenario, &inputs).map_err(|e| e.to_string())?;

    // Stage 2: price the completed run when a [pricing] block is
    // declared (pricing reads the dispatch output only — the dispatch
    // digest cannot move).
    let mut pricing_skipped = None;
    let pricing = match &scenario.pricing {
        Some(pricing_spec) => match offer_prices(&scenario) {
            // F-07/F-08/F-09/F-26: no check against outturn exists for this
            // file, so no price, capture price or emission total is offered.
            Err(refusal @ GridError::PriceNotOffered { .. }) => {
                pricing_skipped = Some(format!(
                    "{refusal}; no prices, captures or emissions were computed"
                ));
                None
            }
            Err(other) => return Err(other.to_string()),
            Ok(offered) => {
                let pricing_inputs = load_pricing_inputs(&scenario, pricing_spec, &args.base_dir)
                    .map_err(|e| e.to_string())?;
                // Plant with no cost recipe would otherwise be priced at £0, and a
                // fleet with no fuel-priced plant has no price to give in an
                // unserved half-hour (M-14). The dispatch stands on its own, so
                // it is written and the gap is stated.
                let unpriced = unpriced_plant(&result, &pricing_inputs);
                if !unpriced.is_empty() {
                    let names: Vec<&str> = unpriced.iter().map(|t| t.as_str()).collect();
                    pricing_skipped = Some(format!(
                        "{} generated but has no cost recipe, so the run has no system price; no \
                     prices, captures or emissions were computed",
                        names.join(", ")
                    ));
                    None
                } else if pricing_inputs.srmc.is_empty()
                    && result.total_unserved() > Energy::gigawatt_hours(0.0)
                {
                    pricing_skipped = Some(
                        "the run has unserved energy and the fleet has no fuel-priced technology \
                     to bound the price in those half-hours; no prices, captures or emissions \
                     were computed"
                            .to_owned(),
                    );
                    None
                } else {
                    let priced =
                        price_run(&result, &pricing_inputs, &offered).map_err(|e| e.to_string())?;
                    Some((pricing_inputs, priced))
                }
            }
        },
        None => None,
    };

    // Remaining non-goals, stated out loud rather than silently skipped.
    if !scenario.links.is_empty() {
        println!(
            "note: {} scenario links are ignored (imports are an exogenous trace until Stage 5)",
            scenario.links.len()
        );
    }

    // Metadata: hashes of everything the run depended on.
    let data_files = scenario_data_files(&scenario, &args.base_dir)?;
    let meta = Metadata {
        engine_git_hash: env!("GRID_ENGINE_GIT_HASH"),
        schema_version: SCHEMA_VERSION,
        scenario_path: args.scenario.display().to_string(),
        scenario_sha256: sha256_file(&args.scenario)?,
        created_utc: now_utc(),
        data_files: data_files.clone(),
        input_manifests: input_manifests(&data_files, &args.base_dir)?,
    };
    meta.announce_unknown_version();

    // Outputs: CSV + Parquet, both, always (docs/06).
    std::fs::create_dir_all(&args.out)
        .map_err(|e| format!("cannot create {}: {e}", args.out.display()))?;
    let write = |name: &str, contents: &str| -> Result<(), String> {
        let path = args.out.join(name);
        std::fs::write(&path, contents).map_err(|e| format!("cannot write {}: {e}", path.display()))
    };

    let data_section = csv_data_section(&result);
    let digest = format!("{:x}", Sha256::digest(data_section.as_bytes()));
    write(
        "dispatch.csv",
        &format!("{}{data_section}", metadata_comment_block(&meta)),
    )?;
    write_dispatch_parquet(&args.out.join("dispatch.parquet"), &result, &meta)?;
    write("monthly_mix.csv", &monthly_mix_csv(&result, &meta))?;

    let mut summary = summary_toml(&result, &meta, &digest);
    summary.push_str(&storage_diagnostics_section(
        "results",
        &scenario.zones[0],
        &result,
    )?);

    let both =
        grid_adequacy::shortfall_under_both_rules(&scenario, &inputs).map_err(|e| e.to_string())?;
    summary.push_str(&shortfall_section(&both, scenario.dispatch.policy));
    let store_rules = if args.no_store_rule_table || is_the_recorded_year(&scenario) {
        None
    } else {
        Some(
            grid_adequacy::store_rules_side_by_side(&scenario, &inputs)
                .map_err(|e| e.to_string())?,
        )
    };
    if let Some(table) = &store_rules {
        summary.push_str(&store_rules_section(table));
    }
    if let Some(by_rule) =
        grid_adequacy::curtailment_by_import_rule(&scenario, &inputs).map_err(|e| e.to_string())?
    {
        summary.push_str(&import_range_section(&by_rule));
    }

    // Q5 heating overlay (D9 rule 6b): outputs written ONLY when the
    // scenario declares a heating block.
    let mut heating_digest = None;
    if let Some(overlay) = &inputs.heating {
        let (section, h_digest) = write_heating_outputs(&args.out, "", overlay, &meta)?;
        summary.push_str(&section);
        heating_digest = Some(h_digest);
    }
    if let Some(overlay) = &inputs.ev {
        summary.push_str(&vehicle_charging_section(overlay));
    }

    if let Some(reason) = pricing_skipped {
        println!("note: pricing skipped: {reason}");
        summary.push_str(&format!(
            "\n[results.pricing]\nskipped = {}\n",
            toml_quote(&reason)
        ));
    }
    let mut prices_digest = None;
    if let Some((pricing_inputs, priced)) = &pricing {
        let prices_section = prices_csv_data_section(&result, pricing_inputs, priced);
        let p_digest = format!("{:x}", Sha256::digest(prices_section.as_bytes()));
        write(
            "prices.csv",
            &format!("{}{prices_section}", metadata_comment_block(&meta)),
        )?;
        write_prices_parquet(
            &args.out.join("prices.parquet"),
            &result,
            pricing_inputs,
            priced,
            &meta,
        )?;
        summary.push_str(&pricing_summary_section(
            &result,
            pricing_inputs,
            priced,
            &p_digest,
        )?);
        prices_digest = Some(p_digest);
    }
    write("summary.toml", &toml_numbers(&summary))?;

    // Headline aggregates.
    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    println!(
        "run complete: {} periods from {}",
        result.periods(),
        result.start
    );
    println!(
        "  demand      {:8.2} TWh",
        twh(result.total_demand_energy())
    );
    for col in columns(&result) {
        if col.label == "demand" {
            continue;
        }
        println!(
            "  {:<20} {:8.3} TWh",
            col.label,
            twh(RunResult::total_energy(col.power))
        );
    }
    println!("  result digest sha256 = {digest}");
    if let Some(table) = &store_rules {
        print_store_rules(table);
    }
    if let Some(stats) = result.firm_share_stats() {
        println!(
            "  reliability: firm share of demand mean {:.4}, min {:.4}, P25 {:.4}; {} periods \
             below {} (unclamped; gb-grid-margin methodology)",
            stats.mean,
            stats.min,
            stats.p25,
            stats.below_threshold,
            grid_adequacy::FIRM_SHARE_ALARM_THRESHOLD,
        );
    }
    // Storage plausibility, one line per store: the small set that
    // distinguishes inert from ample from bounded. The full detail is in
    // summary.toml.
    if let Ok(diagnostics) = grid_adequacy::diagnose_storage(&scenario.zones[0], &result) {
        for store in &diagnostics.stores {
            println!(
                "  storage {:<14} {:6.1} full-equivalent cycles/yr; {}{}{}",
                store.label,
                store.full_equivalent_cycles_per_year,
                if store.never_binding {
                    store.verdict().as_sentence().to_owned()
                } else {
                    format!(
                        "state of charge limited discharge in {} periods",
                        store.periods_soc_limited_discharge
                    )
                },
                if store.initial_state_dominates {
                    "; initial state of charge dominates (horizon too short to fill it)"
                } else {
                    ""
                },
                if store.horizon_bounded {
                    "; minimum at the horizon end — bounded by the run, not the physics"
                } else {
                    ""
                },
            );
        }
    }
    if let Some((pricing_inputs, priced)) = &pricing {
        let priced_techs: Vec<&str> = pricing_inputs.srmc.keys().map(|t| t.as_str()).collect();
        println!(
            "  pricing: mean SMP {:.2} GBP/MWh, priced techs ({}) set the price in {:.2} % \
             of periods, must-take-only {:.2} %",
            priced.smp_time_weighted_mean.as_pounds_per_megawatt_hour(),
            priced_techs.join("+"),
            100.0 * price_setting_share(&priced.setter, &priced_techs),
            100.0 * priced.setter.iter().filter(|s| s.is_none()).count() as f64
                / result.periods() as f64,
        );
        if let Some(wind) = total_wind(&result)
            && let Some(ratio) = capture_ratio(&wind, &priced.smp).map_err(|e| e.to_string())?
        {
            println!("  wind capture ratio = {ratio:.4}");
        }
        if let Some(wind) = total_wind_delivered(&result)?
            && let Some(ratio) = capture_ratio(&wind, &priced.smp).map_err(|e| e.to_string())?
        {
            println!("  wind capture ratio (delivered basis) = {ratio:.4}");
        }
        println!(
            "  emissions: {:.2} MtCO2 (pricing basis) / {:.2} MtCO2e (accounting basis); {}",
            priced.total_co2.as_tonnes_co2() / 1e6,
            priced.total_co2e.as_tonnes_co2() / 1e6,
            emissions_scope(&result, priced),
        );
        if let Some(p_digest) = &prices_digest {
            println!("  prices digest sha256 = {p_digest}");
        }
    }
    if let (Some(h_digest), Some(overlay)) = (&heating_digest, &inputs.heating) {
        let twh_of = |series: &[grid_core::units::Power]| -> f64 {
            series.iter().map(|p| p.as_gigawatts() * 0.5).sum::<f64>() / 1000.0
        };
        println!(
            "  heating: {:.2} TWh delivered heat, {:.2} TWh electrical \
             (k = {:.4} GW/K, DHW {:.3} GW); digest sha256 = {h_digest}",
            twh_of(&overlay.delivered_heat),
            twh_of(&overlay.electrical_total),
            overlay.constants.k.as_gigawatts_per_kelvin(),
            overlay.constants.dhw_rate.as_gigawatts(),
        );
    }
    println!("  outputs in {}", args.out.display());
    Ok(())
}

// ---------------------------------------------------------------------
// Stage 5: the multi-zone run path.
// ---------------------------------------------------------------------

/// Sending-end power in a link's FORWARD (`from → to`) direction at
/// period `t` (0 when the link imports into `from`): the quantity the
/// schema-v6 capability/binding columns are measured against.
fn forward_sent_gw(link: &grid_adequacy::LinkFlowSeries, t: usize) -> f64 {
    (-link.home_end[t].as_gigawatts()).max(0.0)
}

/// Whether a capability-detailed link is BINDING in its forward
/// direction at `t`: the sending-end flow reaches 99 % of the applied
/// capability (the B6 gate-(iii) convention) on an OBSERVED-capability
/// period (masked periods never count — the ruling: missing stays
/// missing).
fn forward_binding(
    capability: &grid_adequacy::LinkCapabilitySeries,
    link: &grid_adequacy::LinkFlowSeries,
    t: usize,
) -> bool {
    capability.forward_observed[t]
        && forward_sent_gw(link, t) >= 0.99 * capability.forward[t].as_gigawatts()
}

/// The links CSV data section: one row per period, signed GW at each
/// end of every link (`<name>_home_gw` = into the `from` zone — the
/// NESO convention for GB-home links; `<name>_away_gw` = into the `to`
/// zone). Links with schema-v6 capability detail additionally carry
/// `<name>_fwd_cap_gw` (the applied forward capability) and
/// `<name>_binding` (1 when the forward flow reaches 99 % of it on an
/// observed period — the B6 gate-(iii) convention); pre-v6 links keep
/// their exact column set, so pinned digests never move. Also the
/// input to the links digest.
fn links_csv_data_section(result: &MultiZoneRunResult, start: UtcInstant) -> String {
    let mut text = String::from("utc_start");
    for link in &result.links {
        text.push_str(&format!(",{}_home_gw,{}_away_gw", link.name, link.name));
        if link.capability.is_some() {
            text.push_str(&format!(",{}_fwd_cap_gw,{}_binding", link.name, link.name));
        }
    }
    text.push('\n');
    let periods = result.links.first().map_or(0, |l| l.home_end.len());
    for t in 0..periods {
        text.push_str(&start.plus_periods(t as i64).to_string());
        for link in &result.links {
            text.push_str(&format!(
                ",{},{}",
                link.home_end[t].as_gigawatts(),
                link.away_end[t].as_gigawatts()
            ));
            if let Some(capability) = &link.capability {
                text.push_str(&format!(
                    ",{},{}",
                    capability.forward[t].as_gigawatts(),
                    u8::from(forward_binding(capability, link, t))
                ));
            }
        }
        text.push('\n');
    }
    text
}

/// Assumption comment lines for links carrying schema-v6 capability
/// detail — the B6 ruling's conventions travel on the artefact itself
/// (docs/notes/b6-two-zone-data-review.md §6). Empty for scenarios
/// without such links (pre-v6 artefacts byte-identical).
fn links_assumption_lines(scenario: &Scenario) -> String {
    let mut text = String::new();
    for link in &scenario.links {
        let Some(name) = link
            .name
            .as_deref()
            .filter(|_| link.reverse_capacity_gw.is_some() || link.capability_trace.is_some())
        else {
            continue;
        };
        text.push_str(&format!(
            "# link {name} capability conventions (schema v6; the b6-two-zone-data-review \
             §6 ruling):\n"
        ));
        match &link.capability_trace {
            Some(trace) => text.push_str(&format!(
                "#   forward ({} -> {}) capability = observed trace {} [{}], MW; values >= \
                 {} MW are no-constraint sentinels replaced by the pinned upper bound \
                 {} GW; zero/NaN/missing rows are MASKED out of validation-gate arithmetic \
                 and dispatch against the pinned central fill {} GW; availability {} \
                 multiplies\n",
                link.from,
                link.to,
                trace.path,
                trace.column,
                trace.sentinel_high_mw.as_gigawatts() * 1000.0,
                trace.upper_bound_gw.as_gigawatts(),
                trace.masked_fill_gw.as_gigawatts(),
                link.availability.value(),
            )),
            None => text.push_str(&format!(
                "#   forward ({} -> {}) capability = {} GW flat x availability {}\n",
                link.from,
                link.to,
                link.capacity_gw.as_gigawatts(),
                link.availability.value(),
            )),
        }
        if let Some(reverse) = link.reverse_capacity_gw {
            text.push_str(&format!(
                "#   reverse ({} -> {}) capability = {} GW flat x availability {}\n",
                link.to,
                link.from,
                reverse.as_gigawatts(),
                link.availability.value(),
            ));
        }
        if name == "B6" {
            // The ruling's quote duty travels verbatim on every B6
            // artefact (ruling (c)), plus the engine-review conditions.
            text.push_str(
                "#   B6 QUOTE DUTY: model constraint/curtailment outputs are a LOWER BOUND \
                 on the Scottish constraint phenomenon (B6-only slice; the intra-Scottish \
                 B4/B5 boundaries are structurally invisible to a two-zone model). \
                 Like-for-like cost anchor: B6/SCOTEX GBP 90.5m calendar 2024; the Scottish \
                 boundary group (GBP 525.8m) is CONTEXT ONLY, never a tuning target — the \
                 link capability must never be tuned to reproduce it.\n",
            );
            text.push_str(
                "#   B6-ATTRIBUTABLE SUBTRACTION RULE (engine review condition 7): a \
                 constrained-minus-copper Scottish curtailment delta is NEVER quoted alone \
                 — blocking Scottish surplus at B6 shuffles curtailment between zones, so \
                 the rest-of-GB zone moves the OPPOSITE way in the same comparison; carry \
                 both legs or quote the system net.\n",
            );
            text.push_str(
                "#   ROBUSTNESS/ADEQUACY QUOTE DUTY (engine review §1d): storage-requirement \
                 sensitivities from this geometry carry 'rule-based dispatch, upper-bias' \
                 (flows clear before storage, blind to store headroom; LP/Stage-7 is the \
                 named resolver) alongside the stress convention (2024 boundary capability) \
                 and the store-placement conditioning.\n",
            );
        }
    }
    text
}

fn write_links_parquet(
    path: &Path,
    result: &MultiZoneRunResult,
    start: UtcInstant,
    meta: &Metadata,
) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());
    let ts_type = DataType::Timestamp(TimeUnit::Microsecond, Some(Arc::from("UTC")));
    let mut fields = vec![Field::new("utc_start", ts_type, false)];
    for link in &result.links {
        fields.push(Field::new(
            format!("{}_home_gw", link.name),
            DataType::Float64,
            false,
        ));
        fields.push(Field::new(
            format!("{}_away_gw", link.name),
            DataType::Float64,
            false,
        ));
        if link.capability.is_some() {
            // Schema-v6 capability detail (matches the CSV columns).
            fields.push(Field::new(
                format!("{}_fwd_cap_gw", link.name),
                DataType::Float64,
                false,
            ));
            fields.push(Field::new(
                format!("{}_binding", link.name),
                DataType::Float64,
                false,
            ));
        }
    }
    let schema = Arc::new(Schema::new(fields));
    let periods = result.links.first().map_or(0, |l| l.home_end.len());
    let mut stamps = TimestampMicrosecondBuilder::new();
    for t in 0..periods {
        stamps.append_value(start.plus_periods(t as i64).unix_micros());
    }
    let mut arrays: Vec<ArrayRef> = vec![Arc::new(stamps.finish().with_timezone("UTC"))];
    for link in &result.links {
        for series in [&link.home_end, &link.away_end] {
            let mut builder = Float64Builder::new();
            for &p in series {
                builder.append_value(p.as_gigawatts());
            }
            arrays.push(Arc::new(builder.finish()));
        }
        if let Some(capability) = &link.capability {
            let mut cap = Float64Builder::new();
            let mut binding = Float64Builder::new();
            for t in 0..periods {
                cap.append_value(capability.forward[t].as_gigawatts());
                binding.append_value(f64::from(u8::from(forward_binding(capability, link, t))));
            }
            arrays.push(Arc::new(cap.finish()));
            arrays.push(Arc::new(binding.finish()));
        }
    }
    let batch = RecordBatch::try_new(schema.clone(), arrays).map_err(|e| err(&e))?;
    let mut kv = Vec::new();
    for (key, value) in meta.pairs() {
        kv.push(parquet::file::metadata::KeyValue::new(
            key.to_owned(),
            value,
        ));
    }
    for (data_path, hash) in &meta.data_files {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("data_file_sha256:{data_path}"),
            hash.clone(),
        ));
    }
    for (data_path, attribution) in &meta.input_manifests {
        kv.push(parquet::file::metadata::KeyValue::new(
            format!("input_manifest:{data_path}"),
            format!("{} sha256={}", attribution.manifest, attribution.sha256),
        ));
    }
    let props = parquet::file::properties::WriterProperties::builder()
        .set_key_value_metadata(Some(kv))
        .build();
    let file = std::fs::File::create(path).map_err(|e| err(&e))?;
    let mut writer =
        parquet::arrow::ArrowWriter::try_new(file, schema, Some(props)).map_err(|e| err(&e))?;
    writer.write(&batch).map_err(|e| err(&e))?;
    writer.close().map_err(|e| err(&e))?;
    Ok(())
}

/// `grid-cli run` on a multi-zone scenario (Stage 5): per-zone
/// `dispatch_<zone>.{csv,parquet}` (the single-zone column set per
/// zone, link net positions among the exogenous columns), the link
/// flow series (`links.{csv,parquet}`), and one `summary.toml` with
/// per-zone digests and per-link annual energies.
fn execute_multi(args: &RunArgs, scenario: &Scenario) -> Result<(), String> {
    let inputs = load_multi_zone_inputs(scenario, &args.base_dir).map_err(|e| e.to_string())?;
    let result = run_multi(scenario, &inputs).map_err(|e| e.to_string())?;
    let start = result.zones[0].result.start;
    let refused = flows_are_refused(scenario);

    if scenario.pricing.is_some() {
        println!(
            "note: the [pricing] block is ignored on multi-zone runs (GB-zone price \
             formation is Stage 2 machinery, single-zone only — docs/04 Stage 5 non-goals)"
        );
    }

    let data_files = scenario_data_files(scenario, &args.base_dir)?;
    let meta = Metadata {
        engine_git_hash: env!("GRID_ENGINE_GIT_HASH"),
        schema_version: SCHEMA_VERSION,
        scenario_path: args.scenario.display().to_string(),
        scenario_sha256: sha256_file(&args.scenario)?,
        created_utc: now_utc(),
        data_files: data_files.clone(),
        input_manifests: input_manifests(&data_files, &args.base_dir)?,
    };
    meta.announce_unknown_version();
    std::fs::create_dir_all(&args.out)
        .map_err(|e| format!("cannot create {}: {e}", args.out.display()))?;
    let write = |name: &str, contents: &str| -> Result<(), String> {
        let path = args.out.join(name);
        std::fs::write(&path, contents).map_err(|e| format!("cannot write {}: {e}", path.display()))
    };

    let twh = |e: Energy| e.as_gigawatt_hours() / 1000.0;
    let mut summary = String::from("# grid-cli run summary (multi-zone; docs/06)\n[metadata]\n");
    for (key, value) in meta.pairs() {
        let value = if key == "schema_version" {
            value
        } else {
            toml_quote(&value)
        };
        summary.push_str(&format!("{key} = {value}\n"));
    }
    summary.push_str(&meta.identity_keys_toml());
    summary.push_str("\n[metadata.data_files]\n");
    for (path, hash) in &meta.data_files {
        summary.push_str(&format!("{} = {}\n", toml_quote(path), toml_quote(hash)));
    }
    summary.push_str(&meta.reference_files_toml());
    if !meta.input_manifests.is_empty() {
        summary.push_str("\n[metadata.input_manifests]\n");
        for (path, attribution) in &meta.input_manifests {
            summary.push_str(&format!(
                "{} = {{ manifest = {}, sha256 = {} }}\n",
                toml_quote(path),
                toml_quote(&attribution.manifest),
                toml_quote(&attribution.sha256)
            ));
        }
    }
    summary.push_str(&format!(
        "\n[results]\nperiods = {}\nzone_count = {}\nlink_count = {}\n",
        result.zones[0].result.periods(),
        result.zones.len(),
        result.links.len()
    ));

    println!(
        "multi-zone run complete: {} zones, {} links, {} periods from {start}",
        result.zones.len(),
        result.links.len(),
        result.zones[0].result.periods(),
    );
    if refused {
        println!("  note: {FLOWS_NOT_OFFERED}");
    }

    for zone in &result.zones {
        let data_section = csv_data_section(&zone.result);
        let digest = format!("{:x}", Sha256::digest(data_section.as_bytes()));
        let refusal_note = if refused {
            format!("# NOTE: {FLOWS_NOT_OFFERED}\n")
        } else {
            String::new()
        };
        write(
            &format!("dispatch_{}.csv", zone.id),
            &format!(
                "{}{refusal_note}{data_section}",
                metadata_comment_block(&meta)
            ),
        )?;
        write_dispatch_parquet(
            &args.out.join(format!("dispatch_{}.parquet", zone.id)),
            &zone.result,
            &meta,
        )?;
        // Q5 heating overlay, per zone (only zones declaring a block).
        if let Some(zone_inputs) = inputs.zones.iter().find(|z| z.id == zone.id)
            && let Some(overlay) = &zone_inputs.inputs.heating
        {
            let (section, _) =
                write_heating_outputs(&args.out, &format!("_{}", zone.id), overlay, &meta)?;
            // The section header is [results.heating…]; scope it per
            // zone by rewriting the table names.
            summary.push_str(
                &section.replace("[results.heating", &format!("[results.heating_{}", zone.id)),
            );
        }
        if let Some(zone_inputs) = inputs.zones.iter().find(|z| z.id == zone.id)
            && let Some(overlay) = &zone_inputs.inputs.ev
        {
            summary.push_str(&vehicle_charging_section(overlay).replace(
                "results.vehicle_charging",
                &format!("results.vehicle_charging_{}", zone.id),
            ));
        }
        summary.push_str(&format!(
            "\n[results.zones.{}]\n",
            toml_quote(zone.id.as_str())
        ));
        summary.push_str(&format!("result_digest_sha256 = {}\n", toml_quote(&digest)));
        summary.push_str(&format!(
            "demand_twh = {}\n",
            twh(zone.result.total_demand_energy())
        ));
        if !refused {
            summary.push_str(&format!(
                "net_imports_twh = {}\n",
                twh(zone.result.net_imports_energy())
            ));
            summary.push_str(&format!(
                "curtailment_twh = {}\n",
                twh(zone.result.total_curtailment())
            ));
            summary.push_str(&format!(
                "unserved_twh = {}\n",
                twh(zone.result.total_unserved())
            ));
        }
        if let Some(zone_spec) = scenario.zones.iter().find(|z| z.id == zone.id) {
            summary.push_str(&storage_diagnostics_section(
                &format!("results.zones.{}", toml_quote(zone.id.as_str())),
                zone_spec,
                &zone.result,
            )?);
        }
        if refused {
            println!(
                "  zone {:<8} demand {:8.2} TWh, digest {}",
                zone.id,
                twh(zone.result.total_demand_energy()),
                short(&digest),
            );
        } else {
            println!(
                "  zone {:<8} demand {:8.2} TWh, net imports {:+7.2} TWh, unserved {:.3} TWh, \
                 digest {}",
                zone.id,
                twh(zone.result.total_demand_energy()),
                twh(zone.result.net_imports_energy()),
                twh(zone.result.total_unserved()),
                short(&digest),
            );
        }
    }

    if !refused
        && let Some(by_rule) = grid_adequacy::curtailment_by_import_rule_multi(scenario, &inputs)
            .map_err(|e| e.to_string())?
    {
        summary.push_str(&import_range_section(&by_rule));
    }
    // R3-C2: every zone of the scenario added together. Not on a network whose
    // flows are refused: its curtailment column would be a constrained-wind
    // figure.
    let store_rules = if refused || args.no_store_rule_table || is_the_recorded_year(scenario) {
        None
    } else {
        Some(
            grid_adequacy::store_rules_side_by_side_multi(scenario, &inputs)
                .map_err(|e| e.to_string())?,
        )
    };
    if let Some(table) = &store_rules {
        summary.push_str(&store_rules_section(table));
        print_store_rules(table);
    }

    let links_section = links_csv_data_section(&result, start);
    let links_digest = format!("{:x}", Sha256::digest(links_section.as_bytes()));
    // Capability-convention assumption lines (schema v6) ride between
    // the metadata block and the digested data section, so pre-v6
    // pinned links digests never move.
    if !refused {
        write(
            "links.csv",
            &format!(
                "{}{}{links_section}",
                metadata_comment_block(&meta),
                links_assumption_lines(scenario)
            ),
        )?;
        write_links_parquet(&args.out.join("links.parquet"), &result, start, &meta)?;
        summary.push_str(&format!(
            "\n[results.link_flows]\nlinks_digest_sha256 = {}\n",
            toml_quote(&links_digest)
        ));
    } else {
        // R3-C3: the figures are not offered. The two digests stay, as
        // fingerprints a test can compare: they are not figures, and no
        // file of flows is written.
        summary.push_str(&format!(
            "\n[results.flows]\noffered = false\nreason = {}\n\
             # fingerprint of the flows this run worked out, which are not offered\n\
             links_digest_sha256 = {}\n",
            toml_quote(FLOWS_NOT_OFFERED),
            toml_quote(&links_digest)
        ));
    }
    // `border-optimiser`: only `joint` settles every border at once.
    let flow_rule = scenario.dispatch.flow_signal;
    summary.push_str(&format!("flow_rule = {}\n", toml_quote(flow_rule.as_str())));
    if flow_rule != grid_core::scenario::FlowSignal::Joint {
        summary.push_str(&format!(
            "flow_rule_note = {}\n",
            toml_quote(
                "This rule settles one border at a time, so the flows of this run depend \
                 on the order in which the zones are declared or on their names. \
                 flow_signal = \"joint\" settles every border at once."
            )
        ));
    }
    for link in result.links.iter().filter(|_| !refused) {
        summary.push_str(&format!(
            "\n[results.link_flows.{}]\n",
            toml_quote(&link.name)
        ));
        summary.push_str(&format!("from = {}\n", toml_quote(link.from.as_str())));
        summary.push_str(&format!("to = {}\n", toml_quote(link.to.as_str())));
        summary.push_str(&format!("net_home_twh = {}\n", twh(link.net_home_energy())));
        // Schema-v6 capability detail: forward binding statistics.
        // Binding is counted on CAPABILITY-OBSERVED periods only (masked
        // periods never count). LABELLING WARNING (engine-review
        // condition 5): the share below has denominator = the
        // capability's own observed-period count
        // (`forward_capability_observed_periods`, e.g. 17,158 for the
        // B6 2024 run: 17,568 − 53 zero − 354 missing − 3 NaN). It is
        // NOT the gate-(iii) validation statistic, whose denominator is
        // the DA FLOW MASK (rows with both flow and limit observed, e.g.
        // 17,211 for B6 2024 — the zero-limit rows stay in that
        // denominator). The two shares (~0.23301 here vs ~0.23229 at
        // gate iii) are close but MUST NOT be quoted interchangeably;
        // the gate statistic lives only in acceptance_b6_2zone.rs
        // against the observed DA series, never in this artefact.
        if let Some(capability) = &link.capability {
            let periods = link.home_end.len();
            let observed = capability.forward_observed.iter().filter(|&&o| o).count();
            let binding = (0..periods)
                .filter(|&t| forward_binding(capability, link, t))
                .count();
            summary.push_str(&format!(
                "forward_capability_observed_periods = {observed}\n"
            ));
            summary.push_str(&format!("forward_binding_periods = {binding}\n"));
            if observed > 0 {
                summary.push_str(&format!(
                    "forward_binding_share_of_capability_observed = {}  # denominator = \
                     forward_capability_observed_periods; NOT the gate-(iii) DA-flow-mask \
                     statistic (see acceptance_b6_2zone.rs)\n",
                    binding as f64 / observed as f64
                ));
            }
        }
        println!(
            "  link {:<10} {} <-> {:<8} net into {}: {:+7.3} TWh",
            link.name,
            link.from,
            link.to,
            link.from,
            twh(link.net_home_energy()),
        );
    }
    write("summary.toml", &toml_numbers(&summary))?;
    if !refused {
        println!("  links digest sha256 = {links_digest}");
    }
    println!("  outputs in {}", args.out.display());
    Ok(())
}

fn short(hash: &str) -> &str {
    &hash[..hash.len().min(12)]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Task 1.4 (data-pack-integrity): the run output header records
    /// the committed manifest digest each input was verified against.
    #[test]
    fn output_header_records_the_manifest_digest_each_input_was_verified_against() {
        // A throwaway manifested pack tree with one pinned trace file.
        let base = std::env::temp_dir().join("grid-sim-run-manifest-test");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("data/packs/demo")).unwrap();
        std::fs::write(base.join("data/packs/demo/trace.parquet"), b"bytes").unwrap();
        let file_hash =
            grid_core::integrity::sha256_hex(&base.join("data/packs/demo/trace.parquet")).unwrap();
        let manifest_path = base.join("data/packs/demo.sha256");
        std::fs::write(&manifest_path, format!("{file_hash}  demo/trace.parquet\n")).unwrap();
        let manifest_hash = grid_core::integrity::sha256_hex(&manifest_path).unwrap();

        let mut data_files = BTreeMap::new();
        data_files.insert("data/packs/demo/trace.parquet".to_owned(), file_hash);
        let attributions = input_manifests(&data_files, &base).unwrap();
        let attribution = &attributions["data/packs/demo/trace.parquet"];
        assert_eq!(attribution.manifest, "data/packs/demo.sha256");
        assert_eq!(attribution.sha256, manifest_hash);

        // And the header block carries the attribution line.
        let meta = Metadata {
            engine_git_hash: "test",
            schema_version: SCHEMA_VERSION,
            scenario_path: "s.toml".to_owned(),
            scenario_sha256: "0".repeat(64),
            created_utc: "2026-08-03T00:00:00Z".to_owned(),
            data_files,
            input_manifests: attributions,
        };
        let block = metadata_comment_block(&meta);
        let expected = format!(
            "# input_manifest data/packs/demo/trace.parquet \
             verified_against=data/packs/demo.sha256 manifest_sha256={manifest_hash}\n"
        );
        assert!(block.contains(&expected), "header block was:\n{block}");
    }

    fn demo_meta(hash: &'static str) -> Metadata {
        let mut data_files = BTreeMap::new();
        data_files.insert("data/reference/x.toml".to_owned(), "aa".to_owned());
        data_files.insert("data/packs/p.parquet".to_owned(), "bb".to_owned());
        Metadata {
            engine_git_hash: hash,
            schema_version: SCHEMA_VERSION,
            scenario_path: "s.toml".to_owned(),
            scenario_sha256: "0".repeat(64),
            created_utc: "2026-08-03T00:00:00Z".to_owned(),
            data_files,
            input_manifests: BTreeMap::new(),
        }
    }

    /// F-36: a summary from a build that cannot name its version says so.
    #[test]
    fn an_unknown_engine_version_is_stated_in_the_summary_keys() {
        let text = demo_meta("unknown").identity_keys_toml();
        assert!(text.contains("engine_version_citable = false"), "{text}");
        assert!(text.contains("cannot be cited"), "{text}");
        assert_eq!(demo_meta("test").identity_keys_toml(), "");
    }

    /// F-36: the reference-file table holds reference files only.
    #[test]
    fn the_reference_table_holds_reference_files_only() {
        let text = demo_meta("test").reference_files_toml();
        assert!(text.starts_with("\n[metadata.reference_files]\n"), "{text}");
        assert!(
            text.contains("\"data/reference/x.toml\" = \"aa\""),
            "{text}"
        );
        assert!(!text.contains("packs"), "{text}");
    }

    /// A file outside any manifested tree (the git-committed reference
    /// TOMLs) carries no attribution — only pack files are verified.
    #[test]
    fn ungoverned_inputs_carry_no_manifest_attribution() {
        let base = std::env::temp_dir().join("grid-sim-run-manifest-test-ungoverned");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("data/reference")).unwrap();
        std::fs::write(base.join("data/reference/x.toml"), b"a = 1\n").unwrap();
        let mut data_files = BTreeMap::new();
        data_files.insert("data/reference/x.toml".to_owned(), "00".to_owned());
        let attributions = input_manifests(&data_files, &base).unwrap();
        assert!(attributions.is_empty());
    }
}
