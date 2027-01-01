//! Check 3 of the publication gate (`docs/notes/publication-gate.md`):
//! how far each assumption moves the headline numbers, one at a time.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example gate_sensitivity
//! ```
//!
//! Ranges marked "ours" are our own choices, not published ones.

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};

use grid_adequacy::{
    RunInputs, SolveOptions, load_multi_zone_inputs, load_run_inputs,
    min_storage_for_zero_unserved, run, run_multi,
};
use grid_core::scenario::{AvailabilitySpec, Scenario};
use grid_core::units::{Energy, PerUnit, Power};
use rayon::prelude::*;

const BACKUP: &str = "low_carbon_dispatchable";

type Edit = Box<dyn Fn(&mut Scenario) + Send + Sync>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn load(name: &str) -> Scenario {
    Scenario::load(&root().join(format!("scenarios/{name}.toml"))).unwrap()
}

fn is_weather(tech: &str) -> bool {
    matches!(tech, "offshore_wind" | "onshore_wind" | "solar")
}

/// Multiply the weather-driven output (through the trace multiplier).
fn output(techs: &'static [&'static str], factor: f64) -> Edit {
    Box::new(move |s| {
        for entry in s.zones.iter_mut().flat_map(|z| &mut z.fleet) {
            if techs.contains(&entry.technology.as_str()) {
                entry.capacity_factor_scale =
                    Some(entry.capacity_factor_scale.unwrap_or(1.0) * factor);
            }
        }
    })
}

fn demand(factor: f64) -> Edit {
    Box::new(move |s| {
        for zone in &mut s.zones {
            zone.demand.annual_scale *= factor;
            zone.demand.extra_demand_gw = zone.demand.extra_demand_gw * factor;
            if let Some(h) = &mut zone.demand.heating {
                h.delivered_heat_twh = h.delivered_heat_twh * factor;
            }
            if let Some(ev) = &mut zone.demand.ev {
                ev.annual_energy_twh = ev.annual_energy_twh * factor;
            }
        }
    })
}

/// Scale the availability of every plant that is not weather-driven.
fn plant_availability(factor: f64) -> Edit {
    Box::new(move |s| {
        for entry in s.zones.iter_mut().flat_map(|z| &mut z.fleet) {
            if is_weather(entry.technology.as_str()) {
                continue;
            }
            let scaled = |v: PerUnit| PerUnit::new((v.value() * factor).min(1.0));
            entry.availability = Some(match &entry.availability {
                None => AvailabilitySpec::Flat {
                    flat: scaled(PerUnit::new(1.0)),
                },
                Some(AvailabilitySpec::Flat { flat }) => AvailabilitySpec::Flat {
                    flat: scaled(*flat),
                },
                Some(AvailabilitySpec::Monthly { monthly }) => AvailabilitySpec::Monthly {
                    monthly: monthly.iter().map(|v| scaled(*v)).collect(),
                },
            });
        }
    })
}

fn store_energy(factor: f64) -> Edit {
    Box::new(move |s| {
        for store in s.zones.iter_mut().flat_map(|z| &mut z.storage) {
            store.energy_gwh = store.energy_gwh * factor;
        }
    })
}

fn store_efficiency(value: f64) -> Edit {
    Box::new(move |s| {
        for store in s.zones.iter_mut().flat_map(|z| &mut z.storage) {
            store.round_trip_efficiency = PerUnit::new(value);
        }
    })
}

fn heat(factor: f64) -> Edit {
    Box::new(move |s| {
        if let Some(h) = &mut s.zones[0].demand.heating {
            h.delivered_heat_twh = h.delivered_heat_twh * factor;
        }
    })
}

fn wires(factor: f64) -> Edit {
    Box::new(move |s| {
        for link in &mut s.links {
            link.availability = PerUnit::new(link.availability.value() * factor);
        }
    })
}

fn without_trade() -> Edit {
    Box::new(|s| {
        for zone in &mut s.zones {
            zone.exogenous_supply.retain(|e| e.label != "net_imports");
        }
    })
}

fn unchanged() -> Edit {
    Box::new(|_| {})
}

const WIND: &[&str] = &["offshore_wind", "onshore_wind"];
const SOLAR: &[&str] = &["solar"];

/// Deep backup that serves every half-hour, GW, by bisection to 0.1 GW.
fn backup_requirement(base: &Scenario, inputs: &RunInputs) -> f64 {
    let sheds = |gw: f64| {
        let mut s = base.clone();
        for entry in &mut s.zones[0].fleet {
            if entry.technology.as_str() == BACKUP {
                entry.capacity_gw = Power::gigawatts(gw);
            }
        }
        run(&s, inputs)
            .unwrap()
            .total_unserved()
            .as_gigawatt_hours()
            > 0.5
    };
    let (mut lo, mut hi) = (20.0, 400.0);
    while hi - lo > 0.1 {
        let mid = 0.5 * (lo + hi);
        if sheds(mid) { lo = mid } else { hi = mid }
    }
    hi
}

fn table(title: &str, columns: &[&str], rows: &[(String, Vec<f64>)]) {
    println!("\n### {title}\n\n| Change | {} |", columns.join(" | "));
    println!("|---|{}", "---|".repeat(columns.len()));
    let base = &rows[0].1;
    for (name, values) in rows {
        let cells: Vec<String> = values
            .iter()
            .zip(base)
            .map(|(v, b)| {
                let digits = if v.abs() >= 100.0 { 0 } else { 1 };
                if std::ptr::eq(values, base) || b.abs() < 1e-9 {
                    format!("{v:.digits$}")
                } else {
                    format!("{v:.digits$} ({:+.0}%)", 100.0 * (v / b - 1.0))
                }
            })
            .collect();
        println!("| {name} | {} |", cells.join(" | "));
    }
}

fn measure(
    edits: Vec<(&str, Edit)>,
    base: &Scenario,
    f: impl Fn(&Scenario) -> Vec<f64> + Sync,
) -> Vec<(String, Vec<f64>)> {
    edits
        .into_par_iter()
        .map(|(name, edit)| {
            let mut s = base.clone();
            edit(&mut s);
            (name.to_owned(), f(&s))
        })
        .collect()
}

fn ccc_backup() {
    let edits = vec![
        ("As committed", unchanged()),
        ("Wind output −10% (ours)", output(WIND, 0.9)),
        ("Wind output +10% (ours)", output(WIND, 1.1)),
        ("All demand −5% (ours)", demand(0.95)),
        ("All demand +5% (ours)", demand(1.05)),
        ("Delivered heat +10% (ours)", heat(1.1)),
        ("Plant availability ×0.9 (ours)", plant_availability(0.9)),
        ("Store energy ×0.5 (ours)", store_energy(0.5)),
        ("Store energy ×2 (ours)", store_energy(2.0)),
    ];
    let rows = measure(edits, &load("ccc-cb7-bp-2050-40y-heated"), |s| {
        let inputs = load_run_inputs(s, &root()).unwrap();
        let result = run(s, &inputs).unwrap();
        let peak = |range: std::ops::Range<usize>| {
            inputs.demand.values()[range]
                .iter()
                .map(|p| p.as_gigawatts())
                .fold(0.0, f64::max)
        };
        // 2010 starts 25 years and 6 leap days into the record.
        let start = (25 * 365 + 6) * 48;
        vec![
            backup_requirement(s, &inputs),
            result.total_unserved().as_gigawatt_hours() / 1000.0,
            peak(start..start + 17_520),
            peak(0..inputs.demand.values().len()),
        ]
    });
    table(
        "CCC 2050, forty years, with heat and vehicles",
        &[
            "Backup needed, GW",
            "Unserved over 40 years, TWh",
            "2010 peak, GW",
            "Record peak, GW",
        ],
        &rows,
    );
}

fn royal_society() {
    for name in ["royal-society-37y-lean", "royal-society-37y"] {
        let edits = vec![
            ("As committed", unchanged()),
            ("Wind output −10% (ours)", output(WIND, 0.9)),
            ("Wind output +10% (ours)", output(WIND, 1.1)),
            ("Solar output −10% (ours)", output(SOLAR, 0.9)),
            ("All demand +5% (ours)", demand(1.05)),
            ("Round-trip efficiency 35% (ours)", store_efficiency(0.35)),
            ("Round-trip efficiency 45% (ours)", store_efficiency(0.45)),
        ];
        let rows = measure(edits, &load(name), |s| {
            let inputs = load_run_inputs(s, &root()).unwrap();
            let solve = min_storage_for_zero_unserved(s, &inputs, 0, &SolveOptions::default());
            vec![solve.map_or(f64::NAN, |r| {
                r.naive.requirement.as_gigawatt_hours() / 1000.0
            })]
        });
        table(name, &["Store needed, TWh"], &rows);
    }
}

fn curtailment_twh(s: &Scenario) -> f64 {
    let inputs = load_multi_zone_inputs(s, &root()).unwrap();
    let total: Energy = run_multi(s, &inputs)
        .unwrap()
        .zones
        .iter()
        .map(|z| z.result.total_curtailment())
        .fold(Energy::gigawatt_hours(0.0), |a, b| a + b);
    total.as_gigawatt_hours() / 1000.0 / 40.0
}

fn clean_power() {
    let edits = || {
        vec![
            ("As committed", unchanged()),
            ("Wires at 80% of rating (ours)", wires(0.8)),
            ("No trade", without_trade()),
            ("Wind output −10% (ours)", output(WIND, 0.9)),
            ("Wind output +10% (ours)", output(WIND, 1.1)),
            ("All demand −5% (ours)", demand(0.95)),
            ("Store energy ×2 (ours)", store_energy(2.0)),
        ]
    };
    let [old, new, copper] = [
        "cp2030-3zone-2024wire",
        "cp2030-3zone-plannedwire",
        "cp2030-gb-copperplate",
    ]
    .map(|name| measure(edits(), &load(name), |s| vec![curtailment_twh(s)]));
    let rows: Vec<(String, Vec<f64>)> = old
        .into_iter()
        .zip(new)
        .zip(copper)
        .map(|(((name, a), (_, b)), (_, c))| {
            let (a, b, c) = (a[0], b[0], c[0]);
            (name, vec![a, b, c, 100.0 * (a - b) / (a - c)])
        })
        .collect();
    table(
        "Clean Power 2030: curtailment, TWh a year",
        &[
            "2024 wire",
            "Planned wire",
            "One zone",
            "Share of wire-caused curtailment recovered, %",
        ],
        &rows,
    );
}

fn pathways() {
    for name in [
        "ccc-cb7-bp-2035",
        "ccc-cb7-bp-2050",
        "fes2025-ee-2035",
        "fes2025-ee-2050",
    ] {
        let edits = vec![
            ("As committed", unchanged()),
            ("Wind output −10% (ours)", output(WIND, 0.9)),
            ("Wind output +10% (ours)", output(WIND, 1.1)),
            ("All demand +5% (ours)", demand(1.05)),
            ("Plant availability ×0.9 (ours)", plant_availability(0.9)),
            ("Store energy ×2 (ours)", store_energy(2.0)),
        ];
        let rows = measure(edits, &load(name), |s| {
            let result = run(s, &load_run_inputs(s, &root()).unwrap()).unwrap();
            vec![
                result.total_unserved().as_gigawatt_hours() / 1000.0,
                result.total_curtailment().as_gigawatt_hours() / 1000.0,
            ]
        });
        table(
            &format!("{name}, weather of 2024"),
            &["Unserved, TWh", "Curtailment, TWh"],
            &rows,
        );
    }
}

fn main() {
    ccc_backup();
    royal_society();
    clean_power();
    pathways();
}
