//! BOOKEND: give the CCC 2050 operator foresight, then re-solve the
//! deep-backup capacity requirement.
//!
//! WHAT THIS TESTS. `solve_backup_capacity` finds the smallest
//! `low_carbon_dispatchable` fleet that serves every half-hour of the
//! forty-year record under the engine's rule-based storage policy. That
//! policy is MYOPIC: it charges from surplus and discharges into deficit
//! with no knowledge of what is coming. A real operator facing a
//! forecast dunkelflaute would husband its stores, and this fleet can
//! discharge at 42.03 GW, so foresight is the largest single correction
//! that could move the requirement DOWN. Until it is measured, the
//! rule-based requirement is an upper bound presented as an answer.
//!
//! WHY THE WINDOW IS NOT A COMPROMISE HERE. A whole-horizon LP over
//! forty years is 8.4 M decision variables against the 2.5 M cap
//! ([`grid_adequacy::LP_VARIABLE_CAP`]) and, per
//! `docs/notes/d12-lp-tractability.md`, HiGHS aborts the process long
//! before that size. So this runs the receding-horizon LP
//! ([`grid_adequacy::run_multi_lp_rolling`]): each window is solved with
//! full foresight over its own span and the committed terminal state of
//! charge is carried into the next.
//!
//! The tractability note's window rule is that the look-ahead must cover
//! the longest drawdown-and-recharge episode, or the operator cannot see
//! the end of the event it is husbanding for. That note sized the window
//! against the Royal-Society lean case, whose seasonal hydrogen store
//! runs below full for 720 days and therefore needs years of look-ahead.
//! THIS fleet is the opposite case. Its stores are 433 GWh of pumped
//! hydro at 6.92 GW and 139 GWh of batteries at 35.11 GW: the pumped
//! hydro cannot take more than 63 hours to empty at full rate, nor more
//! than 63 hours of continuous pumping to refill, and the batteries
//! cannot take four. No episode this storage can be inside is longer
//! than days, so a look-ahead of weeks is many times the longest cycle
//! it has — windowed foresight and true perfect foresight are the same
//! answer for this fleet. That claim is not asserted, it is MEASURED:
//! the solve is repeated up a ladder of growing look-aheads (below) and
//! the requirement is only quoted from a rung at which the ladder has
//! gone flat.
//!
//! THE DIRECTION IS KNOWN AND THE BOOKEND RUNS IN THE PATHWAY'S FAVOUR.
//! The LP may replicate any rule-based dispatch, so at every capacity it
//! sheds no more than the rule-based engine does, and its requirement
//! can only come in at or below the rule-based one. A requirement that
//! survives foresight is a floor that survived its own best objection.
//!
//! WHAT IS UNCHANGED FROM THE RULE-BASED SOLVE. The added plant still
//! inherits this scenario's encoding of the deep backup: no fuel chain,
//! no fuel cost, no supply constraint, available in every period. This
//! is still the smallest fleet that could work under assumptions
//! generous to the pathway, not a construction estimate.
//!
//! ```sh
//! # one full-record foresight run at a stated capacity (the timing probe)
//! cargo run --release -p grid-adequacy --example bookend_foresight -- at 160.7 7 7
//!
//! # THE LADDER: window days, commit days, halvings of the 122 GW
//! # bracket. Each rung is independent and they are run CONCURRENTLY —
//! # HiGHS is single-threaded here (ADR-5) and each rung is one core.
//! # Seven halvings resolve the bracket to under 1 GW, which is what a
//! # convergence test needs; the quoted figure is re-solved at eleven.
//! for w in "14 7" "28 14" "56 28" "112 56"; do
//!   cargo run --release -p grid-adequacy --example bookend_foresight -- \
//!     solve $w 7 > foresight-$(echo $w | tr ' ' '-').txt 2>&1 &
//! done; wait
//! ```
//!
//! Window and commit lengths are in DAYS. A rung is only quotable if the
//! ladder above it has gone flat.

#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use grid_adequacy::{
    LP_VARIABLE_CAP, MultiZoneInputs, estimate_lp_variables, load_multi_zone_inputs,
    load_run_inputs, run, run_multi_lp_rolling,
};
use grid_core::scenario::Scenario;
use grid_core::units::Power;

/// The technology carrying the pathway's deep backup.
const BACKUP: &str = "low_carbon_dispatchable";

/// Half-hourly periods in a day.
const PERIODS_PER_DAY: usize = 48;

/// The published CCC capacity, GW — the bisection's lower bracket, known
/// to shed (the companion study measures it failing in all forty years).
const PUBLISHED_GW: f64 = 38.28;

/// The rule-based requirement, GW (`solve_backup_capacity`, whose
/// bisection places the threshold at 160.71 GW and which is quoted
/// ROUNDED UP — a requirement rounded to nearest is not a requirement,
/// since at 160.7 GW the record still sheds 0.7 GWh). This is the
/// bisection's upper bracket: the LP requirement cannot exceed it, and
/// the run asserts it sheds nothing here rather than trusting the
/// invariant.
const RULE_BASED_GW: f64 = 160.8;

/// Unserved at or below this (GWh across the record) counts as zero: the
/// oracle's own tolerance, well inside LP solver noise on a 767 TWh/yr
/// system.
const ZERO_GWH: f64 = 0.5;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("solve");

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let base = Scenario::load(&root.join("scenarios/ccc-cb7-bp-2050-40y-heated.toml"))
        .expect("scenario loads");

    // Traces are read once and reused for every solve: only the fleet
    // capacity changes between iterations, and that lives in the
    // scenario, not the inputs.
    let load = Instant::now();
    let inputs = load_multi_zone_inputs(&base, &root).expect("inputs load");
    let periods = inputs.zones[0].inputs.demand.len();
    eprintln!(
        "loaded {periods} periods ({:.1} years) in {:.1}s",
        periods as f64 / (PERIODS_PER_DAY as f64 * 365.25),
        load.elapsed().as_secs_f64()
    );

    match mode {
        "at" => {
            let capacity: f64 = args
                .get(1)
                .expect("usage: at <capacity_gw> [window_days] [commit_days]")
                .parse()
                .expect("capacity is a number");
            let (window, commit) = window_args(&args, 2, (56, 28));
            report_window(&base, periods, window);
            let started = Instant::now();
            let shed = unserved_at(&base, &inputs, capacity, window, commit);
            println!(
                "{capacity:.2} GW backup, {}d window / {}d commit: {shed:.1} GWh unserved \
                 ({:.1} s)",
                window / PERIODS_PER_DAY,
                commit / PERIODS_PER_DAY,
                started.elapsed().as_secs_f64()
            );
        }
        "solve" => {
            let (window, commit) = window_args(&args, 1, (56, 28));
            let halvings: usize = args.get(3).map_or(11, |a| a.parse().expect("halvings"));
            report_window(&base, periods, window);
            println!(
                "BOOKEND — the deep-backup requirement under foresight\n\
                 scenario: {}\nwindow {}d, commit {}d, look-ahead {}d, {halvings} halvings\n",
                base.name,
                window / PERIODS_PER_DAY,
                commit / PERIODS_PER_DAY,
                (window - commit) / PERIODS_PER_DAY,
            );
            let started = Instant::now();
            let required = solve(&base, &inputs, window, commit, halvings);
            summarise(&base, &root, required, window, commit);
            println!("  wall {:.0} s", started.elapsed().as_secs_f64());
        }
        other => panic!("unknown mode {other:?} — expected at or solve"),
    }
}

/// Parse `[window_days] [commit_days]` from `args` at `from`, in periods.
fn window_args(args: &[String], from: usize, default_days: (usize, usize)) -> (usize, usize) {
    let days = |index: usize, fallback: usize| -> usize {
        args.get(index)
            .map_or(fallback, |a| a.parse().expect("days is a whole number"))
    };
    (
        days(from, default_days.0) * PERIODS_PER_DAY,
        days(from + 1, default_days.1) * PERIODS_PER_DAY,
    )
}

/// Print the per-window LP size against the cap, so an oversized window
/// is visible before it is attempted rather than as a solver failure.
fn report_window(scenario: &Scenario, periods: usize, window: usize) {
    eprintln!(
        "per-window LP: {} variables at a {}-day window (cap {LP_VARIABLE_CAP}); \
         whole-horizon would be {}",
        estimate_lp_variables(scenario, window),
        window / PERIODS_PER_DAY,
        estimate_lp_variables(scenario, periods),
    );
}

/// Total unserved across the record, GWh, at `capacity_gw` of backup
/// under the receding-horizon foresight LP.
fn unserved_at(
    base: &Scenario,
    inputs: &MultiZoneInputs,
    capacity_gw: f64,
    window: usize,
    commit: usize,
) -> f64 {
    let scenario = with_backup(base, capacity_gw);
    let result =
        run_multi_lp_rolling(&scenario, inputs, window, commit).expect("rolling LP completes");
    result
        .zones
        .iter()
        .map(|z| z.total_unserved().as_gigawatt_hours())
        .sum()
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

/// Bisect the backup capacity for zero unserved under foresight.
///
/// The bracket is the published capacity below (known to shed) and the
/// rule-based requirement above. The upper end is TESTED, not assumed:
/// the LP may replicate any rule-based dispatch, so it must shed nothing
/// there, and if it does the invariant is broken and the run stops.
fn solve(
    base: &Scenario,
    inputs: &MultiZoneInputs,
    window: usize,
    commit: usize,
    halvings: usize,
) -> f64 {
    let (mut lo, mut hi) = (PUBLISHED_GW, RULE_BASED_GW);
    let at_hi = unserved_at(base, inputs, hi, window, commit);
    assert!(
        at_hi <= ZERO_GWH,
        "foresight sheds {at_hi:.1} GWh at the rule-based requirement of {hi} GW — \
         the LP-below-rule-based invariant is broken and the solve is unsound"
    );
    eprintln!("  {hi:.2} GW -> {at_hi:.1} GWh (upper bracket, holds)");
    for _ in 0..halvings {
        let mid = 0.5 * (lo + hi);
        let shed = unserved_at(base, inputs, mid, window, commit);
        eprintln!("  {mid:.2} GW -> {shed:.1} GWh");
        if shed > ZERO_GWH {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// What the solved fleet is then doing, and how far foresight moved the
/// requirement. The rule-based figure at the same capacity is printed
/// alongside so the two policies are read off the same run.
fn summarise(base: &Scenario, root: &Path, required: f64, window: usize, commit: usize) {
    println!(
        "\nsmallest deep-backup fleet that sheds nothing UNDER FORESIGHT: {required:.1} GW \
         ({}d window / {}d commit)",
        window / PERIODS_PER_DAY,
        commit / PERIODS_PER_DAY
    );
    println!(
        "  against the myopic rule-based requirement of {RULE_BASED_GW} GW: foresight takes \
         off {:.1} GW ({:.1}%)",
        RULE_BASED_GW - required,
        100.0 * (RULE_BASED_GW - required) / RULE_BASED_GW
    );
    println!(
        "  against the published {PUBLISHED_GW} GW: a factor of {:.2}",
        required / PUBLISHED_GW
    );

    // The rule-based run at the SAME capacity, so the gap between the
    // two policies is not read across two different solves.
    let scenario = with_backup(base, required);
    let single = load_run_inputs(&scenario, root).expect("inputs load");
    let shed = run(&scenario, &single)
        .expect("run completes")
        .total_unserved()
        .as_gigawatt_hours();
    println!("  at {required:.1} GW the MYOPIC policy still sheds {shed:.1} GWh");
}
