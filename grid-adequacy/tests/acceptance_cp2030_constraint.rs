//! CP2030 constraint study — the 40-year × 3-wire MEASURED series (task
//! 8). These are the ONLY numbers the site will ever quote from this
//! study; the two `expected/*.csv` files under
//! `investigations/cp2030-constraint-40y/` are the publication pins and
//! are committed alongside these tests.
//!
//! Work order: docs/notes/cp2030-constraint-40y-work-order.md; data
//! provenance docs/notes/cp2030-data-report.md. Three wire variants,
//! all on the CP2030 endpoint fleet and the full 1985–2024 weather
//! record:
//!
//! - `2024wire` (scenarios/cp2030-3zone-2024wire.toml): the constrained
//!   comparator, today's committed B4/B6.
//! - `plannedwire` (scenarios/cp2030-3zone-plannedwire.toml): the Plan's
//!   post-reinforcement ETYS-2030 wire.
//! - `copperplate` (scenarios/cp2030-gb-copperplate.toml): single GB
//!   zone, no boundaries — "the wire money can't buy".
//!
//! # Conventions that bind these outputs (carried from the work order)
//!
//! - PER-YEAR RUNS ARE INDEPENDENT (the committed Q4 convention):
//!   `scenario_for_year` clamps the horizon to one calendar year and
//!   selects that year's trace files; storage state-of-charge resets at
//!   every year boundary (the fleet's stores are hours-scale, so a
//!   whole-record chronological run and 40 independent yearly runs give
//!   materially the same curtailment — the reset is stated, not hidden).
//! - CONSTRAINED ENERGY = pooled renewable curtailment
//!   (`RunResult::total_curtailment`), summed across the three GB zones
//!   for the wire variants, or the single GB zone for copperplate.
//!   Volumes in TWh only (convention 9; no constraint-£ anywhere).
//! - BINDING HOURS (study convention 9, the gate-(iii) rule). For
//!   `2024wire` (capability trace present): a period is binding when the
//!   forward capability is OBSERVED at that period AND the forward
//!   (southward) sent flow reaches 99 % of the applied forward
//!   capability — the exact predicate grid-cli's `forward_binding`
//!   implements (grid-cli/src/run.rs). Masked (unobserved) periods never
//!   count: missing stays missing. For `plannedwire` (a flat ceiling, NO
//!   trace): a period is binding when the forward flow reaches 99 % of
//!   the flat forward capability (`capacity_gw × availability`), over ALL
//!   periods of the year. Copperplate has no boundaries, so no binding
//!   row.
//! - Row order in both CSVs: year ascending, then variant in the fixed
//!   order `2024wire`, `plannedwire`, `copperplate`. Full precision
//!   (Rust shortest round-trip `{}` on f64 — the continuum.csv
//!   precedent); copperplate leaves the zone cells EMPTY.
//!
//! The pinned-series tests recompute all 120 cells and compare
//! cell-by-cell against the committed CSVs (constrained energy at 1e-9
//! TWh; binding-period counts exact). Runs are deterministic (ADR-5);
//! the determinism test proves a single cell is bit-identical on a
//! rerun. Requires the fetched CP2030 packs; FAILS LOUDLY if absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::path::PathBuf;
use std::sync::OnceLock;

use rayon::prelude::*;

use grid_adequacy::{
    MultiZoneRunResult, curtailment_by_import_rule_multi, load_multi_zone_inputs, run_multi,
    scenario_for_year,
};
use grid_core::scenario::{DispatchPolicyKind, Scenario};
use grid_core::units::Energy;

const FIRST_YEAR: i32 = 1985;
const LAST_YEAR: i32 = 2024;

const CONSTRAINED_CSV: &str =
    "investigations/cp2030-constraint-40y/expected/annual_constrained_energy.csv";
const BINDING_CSV: &str = "investigations/cp2030-constraint-40y/expected/annual_binding_hours.csv";

const CONSTRAINED_HEADER: &str = "year,variant,constrained_twh,nsco_twh,ssco_twh,rgb_twh";
const BINDING_HEADER: &str = "year,variant,b4_binding_periods,b6_binding_periods";

/// Cell-by-cell pin tolerance on constrained energy, TWh (work order).
const TWH_TOL: f64 = 1e-9;

// ---------------------------------------------------------------------
// The three wire variants, in the fixed CSV row order.
// ---------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Wire2024,
    Planned,
    Copperplate,
}

impl Variant {
    const ALL: [Variant; 3] = [Variant::Wire2024, Variant::Planned, Variant::Copperplate];

    fn path(self) -> &'static str {
        match self {
            Variant::Wire2024 => "scenarios/cp2030-3zone-2024wire.toml",
            Variant::Planned => "scenarios/cp2030-3zone-plannedwire.toml",
            Variant::Copperplate => "scenarios/cp2030-gb-copperplate.toml",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Variant::Wire2024 => "2024wire",
            Variant::Planned => "plannedwire",
            Variant::Copperplate => "copperplate",
        }
    }

    /// Row order index (year-then-variant sort key).
    fn order(self) -> usize {
        match self {
            Variant::Wire2024 => 0,
            Variant::Planned => 1,
            Variant::Copperplate => 2,
        }
    }

    fn is_three_zone(self) -> bool {
        !matches!(self, Variant::Copperplate)
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn twh(e: Energy) -> f64 {
    e.as_gigawatt_hours() / 1000.0
}

// ---------------------------------------------------------------------
// One (variant, year) cell.
// ---------------------------------------------------------------------

struct CellResult {
    /// Pooled renewable curtailment for the whole system, TWh (the sum
    /// of the three GB zones for the wire variants; the single GB zone
    /// for copperplate).
    constrained_twh: f64,
    /// Per-zone (NSCO, SSCO, RGB) curtailment TWh — `None` for the
    /// single-zone copperplate variant (its CSV zone cells stay empty).
    zones_twh: Option<[f64; 3]>,
    /// (B4, B6) binding-period counts — `None` for copperplate.
    binding: Option<(usize, usize)>,
    /// Per-zone raw curtailment power series (GW), for the ADR-5
    /// bit-identity determinism check.
    curtailment_gw: Vec<Vec<f64>>,
}

/// Run one (variant, year) cell: restrict the scenario to the single
/// weather year (`scenario_for_year`, the committed Q4 convention),
/// load its inputs, and dispatch it once with `run_multi` (which serves
/// the single-zone copperplate scenario as well as the 3-zone wires).
fn run_cell(variant: Variant, year: i32) -> CellResult {
    let root = repo_root();
    let mut base = Scenario::load(&root.join(variant.path())).unwrap();
    // The files name `cycling` (R3-C2). The expected series and the pins
    // here are the idle-store figures, so this test names that rule.
    base.dispatch.policy = DispatchPolicyKind::RuleBased;
    let scenario = scenario_for_year(&base, year).unwrap();
    let inputs = load_multi_zone_inputs(&scenario, &root).unwrap();
    let result = run_multi(&scenario, &inputs).unwrap();

    let curt_twh = |id: &str| twh(result.zone(id).unwrap().total_curtailment());
    let curtailment_gw: Vec<Vec<f64>> = result
        .zones
        .iter()
        .map(|z| {
            z.result
                .curtailment
                .iter()
                .map(|p| p.as_gigawatts())
                .collect()
        })
        .collect();

    if variant.is_three_zone() {
        let zones = [curt_twh("NSCO"), curt_twh("SSCO"), curt_twh("RGB")];
        let constrained_twh = zones[0] + zones[1] + zones[2];
        let binding = Some((
            binding_count(variant, &scenario, &result, "B4"),
            binding_count(variant, &scenario, &result, "B6"),
        ));
        CellResult {
            constrained_twh,
            zones_twh: Some(zones),
            binding,
            curtailment_gw,
        }
    } else {
        CellResult {
            constrained_twh: curt_twh("GB"),
            zones_twh: None,
            binding: None,
            curtailment_gw,
        }
    }
}

/// Forward-direction binding-period count for boundary `name` under the
/// gate-(iii) convention (module banner). Reimplemented test-side (the
/// acceptance_d13_60gw.rs `rule_based_binding` idiom) — grid-cli is not
/// refactored.
fn binding_count(
    variant: Variant,
    scenario: &Scenario,
    result: &MultiZoneRunResult,
    name: &str,
) -> usize {
    let link = result.links.iter().find(|l| l.name == name).unwrap();
    let periods = link.home_end.len();
    // Forward (from → to) sent flow at t: southward, i.e. −home_end
    // clamped at zero (0 when the link imports into the `from` zone).
    let forward_sent_gw = |t: usize| (-link.home_end[t].as_gigawatts()).max(0.0);

    match variant {
        Variant::Wire2024 => {
            // Capability trace present: binding = observed AND flow ≥
            // 99 % of the applied forward capability at t.
            let cap = link.capability.as_ref().unwrap();
            (0..periods)
                .filter(|&t| {
                    cap.forward_observed[t]
                        && forward_sent_gw(t) >= 0.99 * cap.forward[t].as_gigawatts()
                })
                .count()
        }
        Variant::Planned => {
            // Flat ceiling (no trace): binding = flow ≥ 99 % of
            // capacity_gw × availability, over ALL periods.
            let spec = scenario
                .links
                .iter()
                .find(|l| l.name.as_deref() == Some(name))
                .unwrap();
            let flat = spec.capacity_gw.as_gigawatts() * spec.availability.value();
            (0..periods)
                .filter(|&t| forward_sent_gw(t) >= 0.99 * flat)
                .count()
        }
        Variant::Copperplate => unreachable!("copperplate has no boundaries"),
    }
}

// ---------------------------------------------------------------------
// The 120 cells, computed once (rayon across cells), sorted into the
// fixed CSV row order.
// ---------------------------------------------------------------------

struct Row {
    year: i32,
    variant: Variant,
    cell: CellResult,
}

fn all_cells() -> &'static Vec<Row> {
    static CELLS: OnceLock<Vec<Row>> = OnceLock::new();
    CELLS.get_or_init(|| {
        let jobs: Vec<(i32, Variant)> = (FIRST_YEAR..=LAST_YEAR)
            .flat_map(|year| Variant::ALL.map(move |variant| (year, variant)))
            .collect();
        let mut rows: Vec<Row> = jobs
            .par_iter()
            .map(|&(year, variant)| Row {
                year,
                variant,
                cell: run_cell(variant, year),
            })
            .collect();
        rows.sort_by(|a, b| {
            a.year
                .cmp(&b.year)
                .then(a.variant.order().cmp(&b.variant.order()))
        });
        rows
    })
}

// ---------------------------------------------------------------------
// CSV serialisation (full precision; also the generator's writer).
// ---------------------------------------------------------------------

fn constrained_csv(rows: &[Row]) -> String {
    let mut text = String::from(CONSTRAINED_HEADER);
    text.push('\n');
    for row in rows {
        match row.cell.zones_twh {
            Some([n, s, r]) => text.push_str(&format!(
                "{},{},{},{},{},{}\n",
                row.year,
                row.variant.name(),
                row.cell.constrained_twh,
                n,
                s,
                r
            )),
            None => text.push_str(&format!(
                "{},{},{},,,\n",
                row.year,
                row.variant.name(),
                row.cell.constrained_twh
            )),
        }
    }
    text
}

fn binding_csv(rows: &[Row]) -> String {
    let mut text = String::from(BINDING_HEADER);
    text.push('\n');
    for row in rows {
        if let Some((b4, b6)) = row.cell.binding {
            text.push_str(&format!(
                "{},{},{},{}\n",
                row.year,
                row.variant.name(),
                b4,
                b6
            ));
        }
    }
    text
}

// ---------------------------------------------------------------------
// Expected-CSV parsing for the pin tests.
// ---------------------------------------------------------------------

struct ConstrainedRecord {
    year: i32,
    variant: String,
    constrained: f64,
    zones: Option<(f64, f64, f64)>,
}

fn parse_constrained(text: &str) -> Vec<ConstrainedRecord> {
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some(CONSTRAINED_HEADER),
        "constrained CSV header"
    );
    lines
        .filter(|l| !l.is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            assert_eq!(f.len(), 6, "constrained row has 6 fields: {line}");
            let zones = if f[3].is_empty() {
                assert!(
                    f[4].is_empty() && f[5].is_empty(),
                    "copperplate zone cells empty"
                );
                None
            } else {
                Some((
                    f[3].parse().unwrap(),
                    f[4].parse().unwrap(),
                    f[5].parse().unwrap(),
                ))
            };
            ConstrainedRecord {
                year: f[0].parse().unwrap(),
                variant: f[1].to_owned(),
                constrained: f[2].parse().unwrap(),
                zones,
            }
        })
        .collect()
}

struct BindingRecord {
    year: i32,
    variant: String,
    b4: usize,
    b6: usize,
}

fn parse_binding(text: &str) -> Vec<BindingRecord> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(BINDING_HEADER), "binding CSV header");
    lines
        .filter(|l| !l.is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            assert_eq!(f.len(), 4, "binding row has 4 fields: {line}");
            BindingRecord {
                year: f[0].parse().unwrap(),
                variant: f[1].to_owned(),
                b4: f[2].parse().unwrap(),
                b6: f[3].parse().unwrap(),
            }
        })
        .collect()
}

fn read(rel: &str) -> String {
    let path = repo_root().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "the pinned series {} is missing ({e}) — regenerate it with the \
             ignored `regenerate_expected_series` test",
            path.display()
        )
    })
}

// =====================================================================
// The four acceptance tests.
// =====================================================================

/// Curtailment is quoted with what trade could make of it
/// (`import-convention-disclosure`): the forty-year mean under all three
/// import rules, for each wire.
#[test]
fn curtailment_is_pinned_under_all_three_import_rules() {
    let root = repo_root();
    for variant in Variant::ALL {
        let mut base = Scenario::load(&root.join(variant.path())).unwrap();
        // The idle-store figures: the files name `cycling` (R3-C2), which
        // the next test pins under its own name.
        base.dispatch.policy = DispatchPolicyKind::RuleBased;
        let years: Vec<_> = (FIRST_YEAR..=LAST_YEAR).collect();
        let by_year: Vec<[f64; 3]> = years
            .par_iter()
            .map(|&year| {
                let scenario = scenario_for_year(&base, year).unwrap();
                let inputs = load_multi_zone_inputs(&scenario, &root).unwrap();
                let range = curtailment_by_import_rule_multi(&scenario, &inputs)
                    .unwrap()
                    .expect("the scenario trades");
                [range.frozen, range.stop_in_surplus, range.export_in_surplus].map(twh)
            })
            .collect();
        let mean = |i: usize| by_year.iter().map(|y| y[i]).sum::<f64>() / by_year.len() as f64;
        for (i, rule) in ["frozen", "stop_in_surplus", "export_in_surplus"]
            .iter()
            .enumerate()
        {
            let key = format!("cp2030.{}.curtailment_twh.{rule}", variant.name());
            pins::num(&key, mean(i), TWH_TOL);
        }
        assert!(
            mean(1) > mean(2),
            "exporting a surplus cannot add to curtailment"
        );
    }
}

/// `storage-cycling`, task 3.1: the same forty-year means with the stores
/// run under `cycling` (discharge ahead of the stack), and beside them
/// what the stores deliver and the gas burnt under each store rule. The
/// figures above, under the present rule, are the upper end for
/// curtailment: there the batteries never move.
#[test]
fn curtailment_gas_and_store_output_under_cycling_are_pinned() {
    let root = repo_root();
    let years: Vec<_> = (FIRST_YEAR..=LAST_YEAR).collect();
    for variant in Variant::ALL {
        let base = Scenario::load(&root.join(variant.path())).unwrap();
        for policy in [DispatchPolicyKind::RuleBased, DispatchPolicyKind::Cycling] {
            // [curtailment under the three import rules, gas, store output], TWh.
            let by_year: Vec<[f64; 5]> = years
                .par_iter()
                .map(|&year| {
                    let mut scenario = scenario_for_year(&base, year).unwrap();
                    scenario.dispatch.policy = policy;
                    let inputs = load_multi_zone_inputs(&scenario, &root).unwrap();
                    let range = curtailment_by_import_rule_multi(&scenario, &inputs)
                        .unwrap()
                        .expect("the scenario trades");
                    let result = run_multi(&scenario, &inputs).unwrap();
                    let half_hours_to_twh = 0.5 / 1000.0;
                    let gas: f64 = result
                        .zones
                        .iter()
                        .flat_map(|z| &z.result.thermal)
                        .filter(|unit| unit.tech.as_str() == "ccgt")
                        .flat_map(|unit| &unit.power)
                        .map(|p| p.as_gigawatts())
                        .sum::<f64>()
                        * half_hours_to_twh;
                    let stores: f64 = result
                        .zones
                        .iter()
                        .flat_map(|z| &z.result.stores)
                        .flat_map(|store| &store.discharge)
                        .map(|p| p.as_gigawatts())
                        .sum::<f64>()
                        * half_hours_to_twh;
                    [
                        twh(range.frozen),
                        twh(range.stop_in_surplus),
                        twh(range.export_in_surplus),
                        gas,
                        stores,
                    ]
                })
                .collect();
            let mean = |i: usize| by_year.iter().map(|y| y[i]).sum::<f64>() / by_year.len() as f64;
            let names = [
                "curtailment_twh.frozen",
                "curtailment_twh.stop_in_surplus",
                "curtailment_twh.export_in_surplus",
                "gas_twh",
                "store_output_twh",
            ];
            for (i, name) in names.iter().enumerate() {
                // The present rule's curtailment is pinned by the test above.
                if policy == DispatchPolicyKind::RuleBased && i < 3 {
                    continue;
                }
                let key = format!("cp2030.{}.{policy}.{name}", variant.name());
                eprintln!("{key} = {}", mean(i));
                pins::num(&key, mean(i), 1e-6);
            }
        }
    }
}

/// TEST 1 (ADR-5): one cell, run twice, is bit-identical — the study's
/// determinism guarantee, and the independent cross-check that the
/// 2024wire/2024 cell reproduces exactly.
#[test]
fn determinism_2024wire_2024_is_bit_identical() {
    let a = run_cell(Variant::Wire2024, 2024);
    let b = run_cell(Variant::Wire2024, 2024);
    assert_eq!(
        a.curtailment_gw, b.curtailment_gw,
        "per-zone curtailment series not bit-identical on rerun"
    );
    assert_eq!(
        a.constrained_twh.to_bits(),
        b.constrained_twh.to_bits(),
        "constrained TWh not bit-identical on rerun"
    );
    assert_eq!(
        a.zones_twh.map(|z| z.map(f64::to_bits)),
        b.zones_twh.map(|z| z.map(f64::to_bits)),
        "zonal TWh not bit-identical on rerun"
    );
    assert_eq!(
        a.binding, b.binding,
        "binding counts not identical on rerun"
    );
}

/// TEST 2 (PRE-REGISTERED): copper ≤ planned ≤ 2024wire total
/// constrained TWh, every year, tolerance 1e-9. If any year reads red
/// after the implementation is verified correct, this is a registered
/// FINDING for adjudication (candidate cause: the copper-plate
/// national-trace basis vs the zonal-trace basis) — do NOT weaken the
/// test; STOP and report the offending years and magnitudes.
#[test]
fn ordering_copper_le_planned_le_2024_every_year() {
    let rows = all_cells();
    let get = |year: i32, v: Variant| {
        rows.iter()
            .find(|r| r.year == year && r.variant == v)
            .unwrap()
            .cell
            .constrained_twh
    };
    for year in FIRST_YEAR..=LAST_YEAR {
        let copper = get(year, Variant::Copperplate);
        let planned = get(year, Variant::Planned);
        let wire = get(year, Variant::Wire2024);
        assert!(
            copper <= planned + TWH_TOL,
            "year {year}: copperplate {copper} > plannedwire {planned} (Δ {})",
            copper - planned
        );
        assert!(
            planned <= wire + TWH_TOL,
            "year {year}: plannedwire {planned} > 2024wire {wire} (Δ {})",
            planned - wire
        );
    }
}

/// TEST 3: recompute all 120 cells and pin them cell-by-cell against
/// the committed `annual_constrained_energy.csv` at 1e-9 TWh — the CSV
/// is the publication pin; the site quotes only these numbers.
#[test]
fn annual_series_pinned() {
    let rows = all_cells();
    let expected = parse_constrained(&read(CONSTRAINED_CSV));
    assert_eq!(expected.len(), rows.len(), "constrained CSV row count");
    assert_eq!(rows.len(), 120, "40 years × 3 variants");

    for row in rows {
        let rec = expected
            .iter()
            .find(|r| r.year == row.year && r.variant == row.variant.name())
            .unwrap_or_else(|| panic!("no pinned row for {} {}", row.year, row.variant.name()));
        assert!(
            (rec.constrained - row.cell.constrained_twh).abs() <= TWH_TOL,
            "{} {}: constrained {} vs pinned {}",
            row.year,
            row.variant.name(),
            row.cell.constrained_twh,
            rec.constrained
        );
        match (row.cell.zones_twh, rec.zones) {
            (Some([n, s, r]), Some((pn, ps, pr))) => {
                assert!((n - pn).abs() <= TWH_TOL, "{} NSCO", row.year);
                assert!((s - ps).abs() <= TWH_TOL, "{} SSCO", row.year);
                assert!((r - pr).abs() <= TWH_TOL, "{} RGB", row.year);
            }
            (None, None) => {}
            _ => panic!(
                "{} {}: zone-cell presence disagrees with the pin",
                row.year,
                row.variant.name()
            ),
        }
    }
}

/// TEST 4: recompute the 80 wire-variant cells and pin the B4/B6
/// binding-period counts (exact integers) against the committed
/// `annual_binding_hours.csv`.
#[test]
fn binding_hours_pinned() {
    let rows = all_cells();
    let expected = parse_binding(&read(BINDING_CSV));
    assert_eq!(expected.len(), 80, "40 years × 2 wire variants");

    let mut checked = 0;
    for row in rows {
        let Some((b4, b6)) = row.cell.binding else {
            continue;
        };
        let rec = expected
            .iter()
            .find(|r| r.year == row.year && r.variant == row.variant.name())
            .unwrap_or_else(|| {
                panic!(
                    "no pinned binding row for {} {}",
                    row.year,
                    row.variant.name()
                )
            });
        assert_eq!(
            (b4, b6),
            (rec.b4, rec.b6),
            "{} {}: binding counts moved",
            row.year,
            row.variant.name()
        );
        checked += 1;
    }
    assert_eq!(checked, 80, "every wire-variant cell pinned");
}

/// Generator (run once with `--ignored` to (re)write the pins):
/// `cargo test -p grid-adequacy --release --test acceptance_cp2030_constraint \
///  regenerate_expected_series -- --ignored`.
#[test]
#[ignore = "writes the committed pins; run explicitly to regenerate"]
fn regenerate_expected_series() {
    let rows = all_cells();
    let dir = repo_root().join("investigations/cp2030-constraint-40y/expected");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("annual_constrained_energy.csv"),
        constrained_csv(rows),
    )
    .unwrap();
    std::fs::write(dir.join("annual_binding_hours.csv"), binding_csv(rows)).unwrap();
}
