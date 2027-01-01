//! THE FOUR BOOKENDS on the CCC 2050 deep-backup capacity requirement,
//! each alone and then all at once.
//!
//! WHAT IS BEING TESTED. `solve_backup_capacity` measures the smallest
//! `low_carbon_dispatchable` fleet that serves every half-hour of
//! 1985-2024: 160.8 GW, against the 38.28 GW the Committee publishes.
//! That figure is the most assumption-sensitive number this study
//! produces, because it is set by the DEEPEST half-hours — and those are
//! exactly the hours an unstated assumption could be manufacturing. So
//! before it is quoted it is handed, one at a time and then together,
//! every advantage the pathway could reasonably ask for:
//!
//! 1. **Perfect foresight.** The engine's storage dispatch is myopic. An
//!    optimising operator would husband its stores into the worst
//!    half-hours, and this fleet can discharge at 42.03 GW. Run as a
//!    receding-horizon LP; see `examples/bookend_foresight` for the
//!    window-invariance ladder that licenses the window used here.
//! 2. **Managed charging.** The committed scenario charges vehicles on
//!    plug-in, which lands 84 GW of vehicle load on the evening peak.
//!    The managed profile level-fills the same energy across an
//!    overnight window instead — identical energy, different shape.
//! 3. **The Committee's own demand flexibility**, 32.55 GW, which the
//!    committed scenarios exclude. It SHIFTS load within a window and
//!    never sheds it: energy taken off a peak is returned to the same
//!    window's troughs, exactly.
//! 4. **Full firm interconnection.** The committed scenarios model
//!    Britain as an island (27.938 GW at zero availability). Here the
//!    full published capacity is supplied as firm imports in every
//!    period — no outage, no correlated European scarcity, no export
//!    obligation.
//!
//! EVERY ONE OF THESE RUNS IN THE PATHWAY'S FAVOUR, and the last row —
//! all four at once — is the decisive one. A requirement that survives
//! it is a floor that has survived every objection available to it. One
//! that does not should never have been the headline.
//!
//! WHAT NONE OF THEM CHANGES. The added plant still inherits this
//! scenario's encoding of the deep backup: no fuel chain, no fuel cost,
//! no supply constraint, available in every period. Every figure here
//! is the smallest fleet that COULD work under assumptions generous to
//! the pathway, not a construction estimate. A real fleet carrying
//! outages, a fuel limit or a supply chain needs more.
//!
//! ROUNDING. A capacity requirement is rounded UP to the quoted
//! resolution, never to nearest: the number is quoted for the property
//! "serves every half-hour", and a figure rounded down does not have
//! it. The bisection's bracket is printed alongside so the rounding is
//! visible rather than implied.
//!
//! ```sh
//! cargo run --release -p grid-adequacy --example bookend_capacity_requirement
//! ```

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};

use grid_adequacy::{
    MultiZoneInputs, firm_imports, load_multi_zone_inputs, managed_charging, run,
    run_multi_lp_rolling, shift_load,
};
use grid_core::scenario::Scenario;
use grid_core::units::Power;

/// The technology carrying the pathway's deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

/// The CCC's published deep-backup capacity, GW.
const PUBLISHED_GW: f64 = 38.28;

/// The CCC's smart demand flexibility at peak, GW.
const FLEX_GW: f64 = 32.55;

/// The flexibility window, in half-hourly periods (48 h). The CCC
/// publishes no window; `examples/bookend_flexibility` runs three and
/// reports the saturation, and 48 h is the most generous of them.
const FLEX_WINDOW: usize = 96;

/// The published aggregate interconnection in the CCC 2050 fleet, GW,
/// modelled at zero availability in the committed scenario.
const INTERCONNECTION_GW: f64 = 27.938;

/// Half-hourly periods in a day.
const PERIODS_PER_DAY: usize = 48;

/// The foresight LP's window and commit, in days. Licensed by the
/// window-invariance ladder in `examples/bookend_foresight`: the
/// requirement and the unserved energy at every bisection step are
/// identical at look-aheads of 7, 14, 28 and 56 days, because no store
/// in this fleet takes more than about 63 hours to empty or refill.
const LP_WINDOW_DAYS: usize = 56;
const LP_COMMIT_DAYS: usize = 28;

/// Bisection upper bracket, GW — the myopic requirement. Every bookend
/// runs in the pathway's favour, so no case here can need more; the
/// bracket is TESTED at each case rather than assumed.
const UPPER_GW: f64 = 160.8;

/// Unserved at or below this (GWh across the record) counts as zero.
const ZERO_GWH: f64 = 0.5;

/// Assumed turbine electrical efficiency (LHV) if the deep backup burns
/// hydrogen. OURS, not the Committee's — it publishes no figure, and
/// indeed publishes the fuel itself as unresolved. Every hydrogen
/// quantity scales inversely with it.
const TURBINE_EFFICIENCY: f64 = 0.55;

/// Halvings of the bracket. 12 takes 160.8 GW to under 0.04 GW, inside
/// the 0.1 GW resolution the study quotes.
const HALVINGS: usize = 12;

/// Which advantages a case grants the pathway.
#[derive(Clone, Copy)]
struct Bookends {
    foresight: bool,
    managed_charging: bool,
    flexibility: bool,
    interconnection: bool,
}

impl Bookends {
    const fn none() -> Self {
        Self {
            foresight: false,
            managed_charging: false,
            flexibility: false,
            interconnection: false,
        }
    }
    const fn all() -> Self {
        Self {
            foresight: true,
            managed_charging: true,
            flexibility: true,
            interconnection: true,
        }
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let base = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");

    println!("THE FOUR BOOKENDS on the deep-backup capacity requirement");
    println!("scenario: {} (heated, losses included)", base.name);
    println!("published capacity: {PUBLISHED_GW} GW\n");
    println!(
        "  {:<38} {:>12} {:>10} {:>10} {:>10} {:>18}",
        "case", "requirement", "x published", "TWh/yr", "load factor", "H2 TWh/yr  tank TWh"
    );

    let cases: [(&str, Bookends); 6] = [
        ("as committed (myopic)", Bookends::none()),
        (
            "+ perfect foresight",
            Bookends {
                foresight: true,
                ..Bookends::none()
            },
        ),
        (
            "+ managed charging",
            Bookends {
                managed_charging: true,
                ..Bookends::none()
            },
        ),
        (
            "+ the CCC's own flexibility",
            Bookends {
                flexibility: true,
                ..Bookends::none()
            },
        ),
        (
            "+ full firm interconnection",
            Bookends {
                interconnection: true,
                ..Bookends::none()
            },
        ),
        ("ALL FOUR AT ONCE", Bookends::all()),
    ];

    // The published fleet's own duty cycle, for the row the Committee
    // itself describes: same scenario, no bookends, its 38.28 GW.
    let (twh, lf, h2, tank) = duty_cycle(&base, &root, Bookends::none(), PUBLISHED_GW);
    println!(
        "  {:<38} {PUBLISHED_GW:>9.2} GW {:>10.2} {twh:>10.1} {lf:>9.1}% {h2:>9.1} {tank:>9.1}",
        "the CCC's own fleet (fails)", 1.00
    );

    for (label, bookends) in cases {
        let (lo, hi) = solve(&base, &root, bookends);
        // Round UP to the quoted 0.1 GW: the figure is quoted for
        // "serves every half-hour", which a rounded-down value lacks.
        let quoted = (hi * 10.0).ceil() / 10.0;
        // The duty cycle is measured in the SAME configuration the
        // requirement was solved in — granting a bookend changes what
        // the plant is asked to do, so reading its load factor off the
        // committed scenario would be a different fleet's number.
        let (twh, load_factor, h2, tank) = duty_cycle(&base, &root, bookends, quoted);
        println!(
            "  {label:<38} {quoted:>9.1} GW {:>10.2} {twh:>10.1} {load_factor:>9.1}% \
             {h2:>9.1} {tank:>9.1}   ({lo:.2}, {hi:.2}]",
            quoted / PUBLISHED_GW
        );
    }

    println!(
        "\nEvery row hands the pathway an advantage it does not have in the committed \
         scenario, and the last hands it all of them together. None of them is an \
         estimate of what the system would do; each is a ceiling on what the advantage \
         could contribute. The plant added in every row still has unlimited free fuel and \
         never breaks down."
    );
}

/// The deep backup's annual energy (TWh/yr) and load factor (% of
/// installed capacity) at `capacity_gw`, in the configuration `bookends`
/// describes. Always the rule-based dispatch: the foresight cases are
/// solved under the LP but their duty cycle is reported here on the same
/// footing as every other row, so the column compares like with like.
fn duty_cycle(
    base: &Scenario,
    root: &Path,
    bookends: Bookends,
    capacity_gw: f64,
) -> (f64, f64, f64, f64) {
    let scenario = base.clone();
    let inputs = inputs_for(&scenario, root, bookends);
    let sized = with_backup(&scenario, capacity_gw);
    let result = run(&sized, &inputs.zones[0].inputs).expect("run completes");
    let series = &result
        .thermal
        .iter()
        .find(|t| t.tech.as_str() == BACKUP)
        .expect("backup present")
        .power;
    let dt = grid_core::units::Duration::half_hour();
    let energy: f64 = series.iter().map(|p| (*p * dt).as_gigawatt_hours()).sum();
    let hours = series.len() as f64 * 0.5;

    // The hydrogen this fleet implies, IN THIS CONFIGURATION. Computing
    // it anywhere else is the error this column exists to prevent: a
    // fleet size only has a fuel bill in the configuration that makes it
    // adequate, and the advantages that shrink the fleet also supply
    // energy, so they cut the burn twice over. Method as
    // `examples/dump_hydrogen_inventory`.
    let burn: Vec<f64> = series
        .iter()
        .map(|p| (*p * dt).as_gigawatt_hours() / TURBINE_EFFICIENCY / 1000.0)
        .collect();
    let total: f64 = burn.iter().sum();
    let production = total / burn.len() as f64;
    let mut level = 0.0_f64;
    let (mut fullest, mut deepest) = (f64::NEG_INFINITY, f64::INFINITY);
    for b in &burn {
        level += production - b;
        fullest = fullest.max(level);
        deepest = deepest.min(level);
    }

    (
        energy / 1000.0 / 40.0,
        100.0 * energy / (capacity_gw * hours),
        total / 40.0,
        fullest - deepest,
    )
}

/// Bisect the backup capacity for zero unserved under `bookends`,
/// returning the bracket `(lo, hi)`: `lo` sheds, `hi` does not.
fn solve(base: &Scenario, root: &Path, bookends: Bookends) -> (f64, f64) {
    let scenario = base.clone();
    let inputs = inputs_for(&scenario, root, bookends);

    // The rule-based leg runs through the SINGLE-ZONE `run`, not
    // `run_multi`. This is not an optimisation: the multi-zone engine
    // looks its thermal plant up in the six-rung FLOW ladder, which is
    // frozen because the scarcity signal it feeds is numerically
    // index-based and the committed multi-zone digests pin its values —
    // so it rejects `beccs` and `low_carbon_dispatchable` outright. The
    // pathway scenarios are single-zone and `run` is what
    // `solve_backup_capacity` uses, so this is also the like-for-like
    // path for the myopic anchor. (The LP has no such constraint: it
    // uses the ladder only to order its variables, which is why the
    // foresight leg can widen it.)
    let single = &inputs.zones[0].inputs;
    let shed_at = |capacity_gw: f64| -> f64 {
        let sized = with_backup(&scenario, capacity_gw);
        if bookends.foresight {
            run_multi_lp_rolling(
                &sized,
                &inputs,
                LP_WINDOW_DAYS * PERIODS_PER_DAY,
                LP_COMMIT_DAYS * PERIODS_PER_DAY,
            )
            .expect("rolling LP completes")
            .zones
            .iter()
            .map(|z| z.total_unserved().as_gigawatt_hours())
            .sum()
        } else {
            run(&sized, single)
                .expect("run completes")
                .total_unserved()
                .as_gigawatt_hours()
        }
    };

    // Both ends of the bracket are TESTED, never assumed: the upper end
    // because a bookend that somehow raised the requirement would
    // otherwise be silently truncated, the lower because a case generous
    // enough to need no deep backup at all must be reported as such and
    // not bisected toward a floor that does not exist.
    let at_hi = shed_at(UPPER_GW);
    assert!(
        at_hi <= ZERO_GWH,
        "{UPPER_GW} GW sheds {at_hi:.1} GWh — a bookend has RAISED the requirement above the \
         myopic bracket, which is not possible for an advantage and means the case is \
         mis-encoded"
    );
    let (mut lo, mut hi) = (0.0_f64, UPPER_GW);
    let at_lo = shed_at(lo);
    assert!(
        at_lo > ZERO_GWH,
        "the fleet serves the whole record with NO deep backup at all under this case \
         ({at_lo:.1} GWh) — report that, do not bisect it"
    );
    for _ in 0..HALVINGS {
        let mid = 0.5 * (lo + hi);
        if shed_at(mid) > ZERO_GWH {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo, hi)
}

/// `base` with the deep backup resized to `capacity_gw`.
fn with_backup(base: &Scenario, capacity_gw: f64) -> Scenario {
    let mut scenario = base.clone();
    for zone in &mut scenario.zones {
        for unit in &mut zone.fleet {
            if unit.technology.as_str() == BACKUP {
                unit.capacity_gw = Power::gigawatts(capacity_gw);
            }
        }
    }
    scenario
}

/// The inputs a case runs, with the flexibility and interconnection
/// bookends applied to the loaded traces.
fn inputs_for(scenario: &Scenario, root: &Path, bookends: Bookends) -> MultiZoneInputs {
    let mut inputs = load_multi_zone_inputs(scenario, root).expect("inputs load");
    for (zone, spec) in inputs.zones.iter_mut().zip(&scenario.zones) {
        if bookends.managed_charging {
            assert!(
                managed_charging(spec, &mut zone.inputs).expect("managed charging"),
                "the scenario carries no vehicles, so this row would repeat the baseline"
            );
        }
        if bookends.flexibility {
            zone.inputs.demand =
                shift_load(&zone.inputs.demand, FLEX_WINDOW, Power::gigawatts(FLEX_GW))
                    .expect("flexibility shift");
        }
        if bookends.interconnection {
            firm_imports(&mut zone.inputs, Power::gigawatts(INTERCONNECTION_GW))
                .expect("firm imports");
        }
    }
    inputs
}
