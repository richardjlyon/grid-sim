//! BOOKEND: grant the CCC its own demand flexibility, then grant it both.
//!
//! The CCC's pathway carries 32.55 GW of "smart demand flexibility" at
//! peak — about a quarter of peak demand — and our scenarios exclude it
//! entirely (`openspec/changes/flexibility-convention/proposal.md`).
//!
//! The exclusion used to be defensible on the grounds that our borrowed
//! 2024 demand shape was ALREADY post-flexibility: its peak-to-average
//! ratio of 1.594 sat within one per cent of NESO's fully reprofiled
//! 2050 shape, so the flattening was arguably already in the data. **That
//! defence has now expired.** The heated scenario replaced the flat tail
//! with a physically driven one and its peak-to-mean is 2.087. The shape
//! is no longer pre-flattened, so the flexibility asset is genuinely
//! absent and must be granted before any conclusion is quoted.
//!
//! HOW IT IS MODELLED. Flexibility here SHIFTS load, it does not shed it.
//! Within each window, demand is levelled towards a water-fill line:
//! energy is removed from the peaks (at most 32.55 GW from any one
//! half-hour) and put back into the troughs of the SAME window, with the
//! line solved so that energy removed equals energy returned exactly.
//! Nothing is forgiven.
//!
//! That distinction is the sharpest thing in the flexibility proposal and
//! it is preserved deliberately: the CCC never publishes a split between
//! demand that is SHIFTED — moved to another hour, and which must
//! therefore reappear in the trough — and demand that is SHED, which
//! never returns and is unserved energy under another name. Modelling it
//! as shed would flatter the pathway by relabelling its failures.
//!
//! THE WINDOW IS THE WHOLE QUESTION. A shortfall lasting longer than the
//! window cannot be shifted out of, because there is no trough inside the
//! window to shift into. The CCC publishes no window, so three are run
//! and the saturation is reported.
//!
//! THE DECISIVE ROW is the last one: both bookends granted at once —
//! 2050 turbine performance in its generous tail-weighted shape AND the
//! full flexibility asset. If every weather year still falls short there,
//! the conclusion is robust and no further correction has to be built.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example bookend_flexibility
//! ```

#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use grid_adequacy::{RunResult, load_run_inputs, run, shift_load};
use grid_core::scenario::{Scenario, TechId};
use grid_core::trace::Trace;
use grid_core::units::{Duration, PerUnit, Power};

/// The CCC's smart demand flexibility at peak, GW.
const FLEX_GW: f64 = 32.55;

/// Capacity factors the CCC's own 2050 output implies.
const CCC_IMPLIED: [(&str, f64); 3] = [
    ("offshore_wind", 0.4651),
    ("onshore_wind", 0.3278),
    ("solar", 0.0993),
];

/// Windows in half-hourly periods: 8 h, 24 h, 48 h.
const WINDOWS: [(usize, &str); 3] = [(16, "8 hours"), (48, "24 hours"), (96, "48 hours")];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let path = root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml");
    let scenario = Scenario::load(&path).expect("scenario loads");
    let base = load_run_inputs(&scenario, &root).expect("inputs load");

    println!("BOOKEND — CCC 2050 fleet granted its own demand flexibility ({FLEX_GW} GW)");
    println!("scenario: {} (heated, losses included)\n", scenario.name);
    println!(
        "  {:<34} {:>13} {:>12} {:>10} {:>8}",
        "case", "record GWh", "2010 GWh", "2010 peak", "years/40"
    );

    let baseline = run(&scenario, &base).expect("run completes");
    report("as committed", &baseline, &base);

    for (window, label) in WINDOWS {
        let mut inputs = base.clone();
        inputs.demand =
            shift_load(&base.demand, window, Power::gigawatts(FLEX_GW)).expect("flexibility shift");
        let result = run(&scenario, &inputs).expect("run completes");
        report(&format!("+ flexibility, {label} window"), &result, &inputs);
    }

    // Both bookends at once — the decisive test.
    let mut both = base.clone();
    for (tech, target) in CCC_IMPLIED {
        let id = TechId::new(tech);
        let Some(trace) = base.capacity_factors.get(&id) else {
            continue;
        };
        let uplifted = if tech == "solar" {
            flat_uplift(trace, target)
        } else {
            tail_uplift(trace, target)
        };
        both.capacity_factors.insert(id, uplifted);
    }
    both.demand =
        shift_load(&base.demand, 48, Power::gigawatts(FLEX_GW)).expect("flexibility shift");
    let result = run(&scenario, &both).expect("run completes");
    report("BOTH: 2050 turbines + flexibility", &result, &both);

    println!(
        "\nFlexibility SHIFTS load within the window and never sheds it: energy removed \
         from the peaks is returned to the troughs of the same window, exactly. The CCC \
         publishes no window and no shift-versus-shed split, so both are declared rather \
         than assumed."
    );
}

fn report(label: &str, result: &RunResult, inputs: &grid_adequacy::RunInputs) {
    let dt = Duration::half_hour();
    let mut y2010 = 0.0_f64;
    let mut peak_2010 = 0.0_f64;
    let mut short: BTreeMap<i64, bool> = BTreeMap::new();
    for (index, &power) in result.unserved.iter().enumerate() {
        let year = result.timestamp_at(index).civil_date().0;
        let entry = short.entry(year).or_insert(false);
        if power.as_gigawatts() > 0.0 {
            *entry = true;
        }
        if year == 2010 {
            y2010 += (power * dt).as_gigawatt_hours();
            peak_2010 = peak_2010.max(inputs.demand.values()[index].as_gigawatts());
        }
    }
    println!(
        "  {label:<34} {:>13.1} {y2010:>12.1} {peak_2010:>10.2} {:>8}",
        result.total_unserved().as_gigawatt_hours(),
        short.values().filter(|v| **v).count()
    );
}

fn mean_cf(trace: &Trace<PerUnit>) -> f64 {
    let values = trace.values();
    values.iter().map(|v| v.value()).sum::<f64>() / values.len() as f64
}

fn flat_uplift(trace: &Trace<PerUnit>, target: f64) -> Trace<PerUnit> {
    let apply = |k: f64| -> f64 {
        trace
            .values()
            .iter()
            .map(|v| (k * v.value()).min(1.0))
            .sum::<f64>()
            / trace.values().len() as f64
    };
    let (mut lo, mut hi) = (1.0_f64, 100.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if apply(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let k = 0.5 * (lo + hi);
    Trace::from_parts(
        trace.start(),
        trace
            .values()
            .iter()
            .map(|v| PerUnit::new((k * v.value()).min(1.0)))
            .collect(),
    )
    .expect("uplifted trace")
}

fn tail_uplift(trace: &Trace<PerUnit>, target: f64) -> Trace<PerUnit> {
    let apply = |a: f64| -> f64 {
        trace
            .values()
            .iter()
            .map(|v| v.value().powf(a))
            .sum::<f64>()
            / trace.values().len() as f64
    };
    let (mut lo, mut hi) = (0.01_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if apply(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let a = 0.5 * (lo + hi);
    let _ = mean_cf(trace);
    Trace::from_parts(
        trace.start(),
        trace
            .values()
            .iter()
            .map(|v| PerUnit::new(v.value().powf(a).min(1.0)))
            .collect(),
    )
    .expect("uplifted trace")
}
