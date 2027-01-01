//! How full the cables to Britain run in Britain's tightest hours in 2050,
//! read from the publisher's own results (`pathway-imports-and-flexibility`,
//! part B as changed by Richard's ruling of 20 December 2026; the second
//! hostile review's finding F-05).
//!
//! The source is the ENTSO-E and ENTSOG TYNDP 2024 scenario results
//! (CC BY 4.0, "TYNDP 2024 Scenarios"): Distributed Energy and Global
//! Ambition, 2050, weather years 1995, 2008 and 2009. Grid Sim runs
//! nothing here. `scripts/tyndp-2050-cables/extract.py` copies the hourly
//! figures into the pack `data/packs/tyndp2024-gb-cables`; this file
//! computes every reported figure from the pack and pins it.
//!
//! The definitions were fixed in `docs/notes/publication-gate-results.md`
//! before any hourly figure was looked at, and are repeated on the
//! functions below. Nothing here has a pass mark: it is a reading of
//! someone else's model, set against the government's 62%.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

use std::collections::BTreeMap;
use std::path::PathBuf;

const PACK: &str = "data/packs/tyndp2024-gb-cables";

/// The six result sets, in the order they are reported.
const SETS: [&str; 6] = [
    "DE2050CY1995",
    "DE2050CY2008",
    "DE2050CY2009",
    "GA2050CY1995",
    "GA2050CY2008",
    "GA2050CY2009",
];

/// The tightest week is this many hours in a row.
const WEEK_HOURS: usize = 168;

/// A result set holds 52 whole weeks, not a calendar year. One hundredth
/// of that, rounded up, is still 88 hours.
const SET_HOURS: usize = 8736;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The tight hours of a year: every hour whose marginal cost is at or
/// above the year's 99th percentile, taken as the value of the k-th
/// highest hour with k one hundredth of the year rounded up (88 of
/// 8,760). Hours tied with that value are all in.
fn tight_hours(marginal_cost: &[f64]) -> Vec<usize> {
    let k = marginal_cost.len().div_ceil(100);
    let mut sorted = marginal_cost.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let threshold = sorted[k - 1];
    (0..marginal_cost.len())
        .filter(|&h| marginal_cost[h] >= threshold)
        .collect()
}

/// The first hour of the `window` hours in a row with the highest mean
/// marginal cost; the earliest such window if several tie.
fn tightest_window(marginal_cost: &[f64], window: usize) -> usize {
    let mut sum: f64 = marginal_cost[..window].iter().sum();
    let mut best = (sum, 0);
    for start in 1..=marginal_cost.len() - window {
        sum += marginal_cost[start + window - 1] - marginal_cost[start - 1];
        // Strictly greater, by more than rounding: the earliest wins a tie.
        if sum > best.0 + 1e-9 * best.0.abs().max(1.0) {
            best = (sum, start);
        }
    }
    best.1
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = values.fold((0.0, 0usize), |(s, n), v| (s + v, n + 1));
    assert!(n > 0, "mean of nothing");
    sum / n as f64
}

// ---------------------------------------------------------------------
// The definitions, on cases worked by hand.
// ---------------------------------------------------------------------

#[test]
fn tight_hours_are_the_top_hundredth_and_everything_tied_with_it() {
    // 200 hours: k = 2. Costs 1..=200 except that hours 10, 20 and 30 all
    // cost 500 and hour 40 costs 900. The second highest value is 500, so
    // the tight hours are 40 and all three tied at 500: four, not two.
    let mut cost: Vec<f64> = (1..=200).map(f64::from).collect();
    cost[10] = 500.0;
    cost[20] = 500.0;
    cost[30] = 500.0;
    cost[40] = 900.0;
    assert_eq!(tight_hours(&cost), vec![10, 20, 30, 40]);
}

#[test]
fn a_set_of_8736_hours_has_88_tight_hours_when_nothing_ties() {
    let cost: Vec<f64> = (0..8736).map(f64::from).collect();
    let tight = tight_hours(&cost);
    assert_eq!(tight.len(), 88);
    assert_eq!(tight[0], 8736 - 88);
}

#[test]
fn the_tightest_window_is_the_run_with_the_highest_mean_and_the_first_on_a_tie() {
    // Windows of 3 over 0 5 5 5 0 9 0 0 5 5 5: sums are 10 15 10 14 9 9 5
    // 10 15. The best is 15, first reached at hour 1 (and again at 8).
    let cost = [0.0, 5.0, 5.0, 5.0, 0.0, 9.0, 0.0, 0.0, 5.0, 5.0, 5.0];
    assert_eq!(tightest_window(&cost, 3), 1);
    // One spike decides it: 0 0 0 100 0 0, windows of 2: the first window
    // holding the spike starts at hour 2.
    assert_eq!(tightest_window(&[0.0, 0.0, 0.0, 100.0, 0.0, 0.0], 2), 2);
}

// ---------------------------------------------------------------------
// The pack.
// ---------------------------------------------------------------------

struct Set {
    /// Net flow into Britain over all cables, MW, hour by hour.
    net_import_mw: Vec<f64>,
    /// Marginal cost at UK00, hour by hour.
    marginal_cost: Vec<f64>,
    /// Energy not served at UK00, MW, hour by hour.
    ens_mw: Vec<f64>,
    /// The sum over the cables of each one's largest hourly flow into
    /// Britain, MW.
    rating_mw: f64,
    /// The yearly flow to shore from Britain's own wind hubs, GWh: the
    /// check on the sign of a line.
    hub_to_shore_gwh: f64,
    cables: usize,
}

fn read_csv(name: &str) -> Vec<Vec<String>> {
    let path = repo_root().join(PACK).join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "{} is missing: build the pack with scripts/tyndp-2050-cables/extract.py \
             (see data/PROVENANCE.md)",
            path.display()
        )
    });
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}

fn load() -> BTreeMap<String, Set> {
    let mut sets: BTreeMap<String, Set> = BTreeMap::new();
    // lines.csv: set,line,kind,rating_in_mw,sum_into_britain_gwh
    for row in read_csv("lines.csv") {
        let set = sets.entry(row[0].clone()).or_insert_with(|| Set {
            net_import_mw: Vec::new(),
            marginal_cost: Vec::new(),
            ens_mw: Vec::new(),
            rating_mw: 0.0,
            hub_to_shore_gwh: 0.0,
            cables: 0,
        });
        match row[2].as_str() {
            "cable" => {
                // A candidate line the publisher's model did not build
                // carries nothing and has no rating.
                let rating = row[3].parse::<f64>().unwrap();
                set.rating_mw += rating;
                set.cables += usize::from(rating > 0.0);
            }
            "hub_to_shore" => set.hub_to_shore_gwh += row[4].parse::<f64>().unwrap(),
            other => panic!("unknown line kind {other}"),
        }
    }
    // hourly.csv: set,hour,net_import_mw,marginal_cost_eur,ens_mw
    for row in read_csv("hourly.csv") {
        let set = sets
            .get_mut(&row[0])
            .expect("a set in hourly.csv is in lines.csv");
        assert_eq!(
            row[1].parse::<usize>().unwrap(),
            set.net_import_mw.len() + 1,
            "hours in order"
        );
        set.net_import_mw.push(row[2].parse().unwrap());
        set.marginal_cost.push(row[3].parse().unwrap());
        set.ens_mw.push(row[4].parse().unwrap());
    }
    sets
}

#[test]
fn the_pack_holds_six_sets_of_52_weeks_and_the_sign_of_a_line_is_as_read() {
    let sets = load();
    assert_eq!(sets.keys().map(String::as_str).collect::<Vec<_>>(), SETS);
    for (name, set) in &sets {
        assert_eq!(set.net_import_mw.len(), SET_HOURS, "{name}: 52 whole weeks");
        assert!(
            set.cables > 0 && set.rating_mw > 0.0,
            "{name}: cables found"
        );
        // A line is "from-to", positive from the first to the second. The
        // lines from Britain's own wind hubs to shore carry wind ashore, so
        // over a year they must be positive if that is right.
        assert!(
            set.hub_to_shore_gwh > 0.0,
            "{name}: wind hubs to shore sum to {} GWh",
            set.hub_to_shore_gwh
        );
    }
}

/// Every figure the method lists, for each set, and the headline. A
/// reading is the net flow into Britain over the sum of the ratings.
#[test]
fn the_reading_in_britains_tightest_hours_is_pinned() {
    let sets = load();
    let mut headline = Vec::new();
    for name in SETS {
        let set = &sets[name];
        let reading: Vec<f64> = set
            .net_import_mw
            .iter()
            .map(|mw| mw / set.rating_mw)
            .collect();
        let tight = tight_hours(&set.marginal_cost);
        let tight_mean = mean(tight.iter().map(|&h| reading[h]));
        let tight_min = tight
            .iter()
            .map(|&h| reading[h])
            .fold(f64::INFINITY, f64::min);
        let exporting = tight.iter().filter(|&&h| reading[h] < 0.0).count();
        let week = tightest_window(&set.marginal_cost, WEEK_HOURS);
        let week_mean = mean(reading[week..week + WEEK_HOURS].iter().copied());
        let short: Vec<usize> = (0..SET_HOURS).filter(|&h| set.ens_mw[h] > 0.0).collect();

        let key = |k: &str| format!("tyndp2050.cables.{name}.{k}");
        pins::num(&key("tight_mean"), tight_mean, 5e-5);
        pins::num(&key("tight_min"), tight_min, 5e-5);
        pins::text(&key("tight_hours"), tight.len());
        pins::text(&key("tight_hours_exporting"), exporting);
        let tight_price = tight
            .iter()
            .map(|&h| set.marginal_cost[h])
            .fold(f64::INFINITY, f64::min);
        pins::num(&key("tight_price"), tight_price, 5e-3);
        pins::text(&key("tightest_week_first_hour"), week + 1);
        pins::num(&key("tightest_week_mean"), week_mean, 5e-5);
        pins::text(&key("hours_not_served"), short.len());
        if !short.is_empty() {
            pins::num(
                &key("not_served_mean"),
                mean(short.iter().map(|&h| reading[h])),
                5e-5,
            );
        }
        pins::num(&key("all_hours_mean"), mean(reading.iter().copied()), 5e-5);
        pins::num(&key("rating_gw"), set.rating_mw / 1000.0, 5e-4);
        pins::text(&key("cables"), set.cables);
        pins::num(
            &key("net_import_twh"),
            set.net_import_mw.iter().sum::<f64>() / 1e6,
            5e-4,
        );
        headline.push(tight_mean);
    }
    pins::num(
        "tyndp2050.cables.headline.mean",
        mean(headline.iter().copied()),
        5e-5,
    );
    pins::num(
        "tyndp2050.cables.headline.low",
        headline.iter().copied().fold(f64::INFINITY, f64::min),
        5e-5,
    );
    pins::num(
        "tyndp2050.cables.headline.high",
        headline.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        5e-5,
    );
}
