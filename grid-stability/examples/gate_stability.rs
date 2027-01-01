//! Checks 2 and 3 of the publication gate (`docs/notes/publication-gate.md`)
//! for inertia and the largest survivable loss.
//!
//! ```sh
//! cargo run --release -p grid-stability --example gate_stability
//! ```
//!
//! Ranges are ours unless a source is named.

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use grid_core::inertia::demand_inertia;
use grid_core::scenario::Scenario;
use grid_core::units::{Damping, Inertia, Rocof};
use grid_stability::{
    EventSpec, InertiaTable, PathwaySpec, PathwayYear, inertia_series, largest_survivable_loss,
    pathway_year_inertia, plant_inertia, simulate,
};

const YEARS: [i32; 3] = [2024, 2035, 2050];
const LOW: &str = "min";

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let scenario = Scenario::load(&root.join("scenarios/gb-2024-reference.toml")).unwrap();
    let inputs = grid_adequacy::load_run_inputs(&scenario, &root).unwrap();
    let result = grid_adequacy::run(&scenario, &inputs).unwrap();
    let table = InertiaTable::from_scenario(&scenario).unwrap();

    let n = result.periods() as f64;
    let gva_s = |i: Inertia| i.as_gigavolt_ampere_seconds();
    let total: Vec<f64> = inertia_series(&result, &table)
        .unwrap()
        .into_iter()
        .map(gva_s)
        .collect();
    let plant: Vec<f64> = (0..result.periods())
        .map(|t| gva_s(plant_inertia(&result, &table, t).unwrap()))
        .collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / n;
    let below = |f: &dyn Fn(usize) -> f64| (0..plant.len()).filter(|&t| f(t) < 120.0).count() / 2;

    println!("### 2024 inertia\n");
    println!("Rough sum: average output over loading, times H over 0.9, plus demand.\n");
    let mut rough = 0.0;
    for series in &result.thermal {
        let Some(units) = grid_core::inertia::running_units(&series.tech) else {
            continue;
        };
        let h = grid_core::inertia::technology_default(&series.tech).h;
        let gw = series.power.iter().map(|p| p.as_gigawatts()).sum::<f64>() / n;
        let part = h.unwrap().as_seconds() * gw / units.loading.value() / 0.9;
        println!(
            "- {}: {gw:.1} GW gives {part:.0} GVA·s",
            series.tech.as_str()
        );
        rough += part;
    }
    let demand = total.iter().zip(&plant).map(|(t, p)| t - p).sum::<f64>() / n;
    println!("- demand: {demand:.0} GVA·s");
    println!(
        "- total {:.0}, against {:.0} in the model\n",
        rough + demand,
        mean(&total)
    );

    println!("| Change | Average, GVA·s | Hours below 120 GVA·s |\n|---|---|---|");
    let row = |name: &str, f: &dyn Fn(usize) -> f64| {
        let average = (0..plant.len()).map(f).sum::<f64>() / n;
        println!(
            "| {name} | {average:.0} ({:+.0}%) | {} |",
            100.0 * (average / mean(&total) - 1.0),
            below(f)
        );
    };
    row("As built", &|t| total[t]);
    row("Units 10% less loaded, so more of them", &|t| {
        total[t] + plant[t] / 9.0
    });
    row("Units 10% more loaded, so fewer", &|t| {
        total[t] - plant[t] / 11.0
    });
    row("Demand's inertia halved", &|t| {
        plant[t] + (total[t] - plant[t]) / 2.0
    });
    row("No inertia from demand", &|t| plant[t]);

    println!("\n### Largest survivable loss, MW, at low inertia\n");
    let load = |file: &str| PathwaySpec::load(&root.join(file)).unwrap();
    let now = load("data/reference/fes-pathway-current-holdings.toml");
    let before = load("data/reference/fes-pathway.toml");

    // Rough sum: with a step loss and proportional response, the fall settles
    // where response and damping meet the loss.
    let a = &now.assumptions;
    let low = a
        .dispatch_conditions
        .iter()
        .find(|c| c.name == LOW)
        .unwrap();
    let depth = a.f0.as_hertz() - a.survival_floor.as_hertz();
    let held: f64 = a
        .responses
        .iter()
        .map(|r| r.power.as_gigawatts() * r.delivery_factor.value())
        .sum();
    let first = now.years[0].demand.unwrap_or(a.demand_fallback) * low.demand_fraction;
    let damping = a.load_damping.as_percent_of_demand_per_hertz() / 100.0;
    let relief = damping * depth * first.as_gigawatts();
    println!(
        "Rough sum for 2024: all response ({:.0} MW) plus the demand that falls away at 48.8 Hz \
         ({:.0} MW) is {:.0} MW, the most any model could hold.\n",
        held * 1e3,
        relief * 1e3,
        (held + relief) * 1e3
    );

    println!("| Change | 2024 | 2035 | 2050 |\n|---|---|---|---|");
    let loss = |name: &str, spec: &PathwaySpec, edit: &dyn Fn(&mut PathwaySpec), inertia: f64| {
        let mut spec = spec.clone();
        edit(&mut spec);
        let a = &spec.assumptions;
        let cell = |year: &PathwayYear| {
            let demand = year.demand.unwrap_or(a.demand_fallback) * low.demand_fraction;
            let plant = pathway_year_inertia(year, low.synchronous_dispatch_fraction);
            let total = gva_s(plant + demand_inertia(demand)) * inertia;
            let total = Inertia::gigavolt_ampere_seconds(total);
            let point = largest_survivable_loss(a, total, demand).unwrap();
            let by = if point.limited_by_rocof {
                " (rate)"
            } else {
                ""
            };
            let mw = point.largest_survivable_loss.as_gigawatts() * 1e3;
            format!("{mw:.0}{by}")
        };
        let years = spec.years.iter().filter(|y| YEARS.contains(&y.year));
        let cells: Vec<String> = years.map(cell).collect();
        println!("| {name} | {} |", cells.join(" | "));
    };
    let same = |_: &mut PathwaySpec| {};
    loss("Today's response, as built", &now, &same, 1.0);
    loss("Inertia −25% (the width of its test)", &now, &same, 0.75);
    loss("Inertia +25%", &now, &same, 1.25);
    loss("Damping 1.0 %/Hz (ours)", &now, &damping_of(1.0), 1.0);
    loss("Damping 2.5 %/Hz (ours)", &now, &damping_of(2.5), 1.0);
    let first_year = |s: &mut PathwaySpec| {
        let demand = s.years[0].demand;
        s.years.iter_mut().for_each(|y| y.demand = demand);
    };
    loss("Demand held at 2024's", &now, &first_year, 1.0);
    let strict = |s: &mut PathwaySpec| {
        s.assumptions.rocof_limit = Rocof::hertz_per_second(0.5);
    };
    loss("Rate of change limited to 0.5 Hz/s", &now, &strict, 1.0);
    loss("2019's response", &before, &same, 1.0);

    println!("\n### The 24 May 2026 trip\n");
    let event = root.join("scenarios/events/gb-2026-05-24.toml");
    let spec = EventSpec::load(&event).unwrap();
    let fall = |spec: &EventSpec| 50.0 - simulate(spec).unwrap().nadir.as_hertz();
    println!("| Change | Fall, Hz (record 0.137) |\n|---|---|");
    println!("| As built | {:.3} |", fall(&spec));
    for (name, product) in [
        ("No dynamic containment", "dynamic_containment_lf"),
        ("No dynamic moderation", "dynamic_moderation_lf"),
    ] {
        let mut without = spec.clone();
        without.responses.retain(|r| r.name != product);
        println!("| {name} | {:.3} |", fall(&without));
    }
}

fn damping_of(percent: f64) -> impl Fn(&mut PathwaySpec) {
    move |s| s.assumptions.load_damping = Damping::percent_of_demand_per_hertz(percent)
}
