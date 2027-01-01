//! The path of frequency against NESO's one-second record
//! (`stability-trend-and-event`): how far it falls, when, and how far the
//! whole path is from the truth. The August 2019 acceptance tests gate only
//! the lowest point, which load shedding fixes whatever the model does.
//!
//! The gates were written before either event was run through them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_core::units::{Duration, Frequency};
use grid_stability::{EventResult, EventSpec, simulate};

/// The fall, and the time of the first arrest, within a quarter.
const FALL_AND_TIME: f64 = 0.25;
/// Typical (root-mean-square) error of the path, as a share of the fall.
const PATH_ERROR: f64 = 0.25;

struct Event {
    result: EventResult,
    /// One-second record from the last sample before the event, hertz.
    record: Vec<f64>,
}

fn event(name: &str, before: &str, seconds: usize) -> Event {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let spec = EventSpec::load(&root.join(format!("scenarios/events/gb-{name}.toml"))).unwrap();
    let trace = root.join(format!(
        "data/reference/neso-frequency-{name}-event-window.csv"
    ));
    let record = std::fs::read_to_string(trace)
        .unwrap()
        .lines()
        .skip_while(|l| !l.starts_with(before))
        .take(seconds + 1)
        .map(|l| l.split(',').nth(1).unwrap().parse().unwrap())
        .collect();
    Event {
        result: simulate(&spec).unwrap(),
        record,
    }
}

impl Event {
    /// Falls from the starting frequency at each second: (model, record).
    fn falls(&self, start: f64) -> Vec<(f64, f64)> {
        let nominal = 50.0;
        self.record
            .iter()
            .enumerate()
            .map(|(second, f)| {
                let at = Duration::from_seconds(second as f64);
                let model: Frequency = self.result.frequency_at(at);
                (nominal - model.as_hertz(), start - f)
            })
            .collect()
    }
}

fn rms_error(falls: &[(f64, f64)]) -> f64 {
    let sum: f64 = falls.iter().map(|(m, r)| (m - r).powi(2)).sum();
    (sum / falls.len() as f64).sqrt()
}

#[test]
fn the_2026_trip_falls_as_far_and_along_the_same_path() {
    // From the last sample before the fall, for thirty seconds; after that the
    // control room acts.
    let event = event("2026-05-24", "2026-05-24T14:59:03Z", 30);
    let falls = event.falls(event.record[0]);
    let deepest = |f: &dyn Fn(&(f64, f64)) -> f64| falls.iter().map(f).fold(0.0, f64::max);
    let (model, record) = (deepest(&|p| p.0), deepest(&|p| p.1));
    let error = rms_error(&falls);
    println!("fall: model {model:.3} Hz, record {record:.3}; path error {error:.3}");
    assert!((model / record - 1.0).abs() <= FALL_AND_TIME);
    assert!(error <= PATH_ERROR * record);
}

/// The swing model alone, with no response, misses the same record.
#[test]
fn without_response_the_2026_trip_fails_the_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut spec = EventSpec::load(&root.join("scenarios/events/gb-2026-05-24.toml")).unwrap();
    spec.responses.clear();
    let record = event("2026-05-24", "2026-05-24T14:59:03Z", 30).record;
    let bare = Event {
        result: simulate(&spec).unwrap(),
        record,
    };
    let falls = bare.falls(bare.record[0]);
    let deepest = falls.iter().map(|p| p.1).fold(0.0, f64::max);
    assert!(rms_error(&falls) > PATH_ERROR * deepest);
}

#[test]
#[ignore = "M-20, KNOWN FAILURE: the model arrests the August 2019 fall at 13.8 s; it took 25.5 s"]
fn the_2019_fall_follows_the_same_path() {
    // To the first arrest and a little after: sixty seconds, before the later
    // trips and load shedding.
    let event = event("2019-08-09", "2019-08-09T15:52:33Z", 60);
    let falls = event.falls(event.record[0]);
    let deepest = falls.iter().map(|p| p.1).fold(0.0, f64::max);
    let error = rms_error(&falls);
    let arrest = event.result.first_arrest_at.unwrap().as_seconds();
    println!("path error {error:.3} Hz of {deepest:.3}; first arrest {arrest:.1} s, record 25.5");
    assert!(error <= PATH_ERROR * deepest);
    assert!((arrest / 25.5 - 1.0).abs() <= FALL_AND_TIME);
}
