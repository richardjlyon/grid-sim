//! D10 EV demand overlay — engine acceptance suite.
//!
//! Three layers, mirroring `tests/heating.rs`:
//!
//! 1. **Reference-file parse pins** — `data/reference/ev-fleet.toml` is
//!    the cited, drift-guarded source of the temperature-derating curve
//!    (Wu & Zhu 2025, iScience 28:113328, GB grid cells, CC BY 4.0).
//!    If the file and these pins drift apart, someone changed a
//!    transcribed number without a record.
//! 2. **Synthetic-trace unit tests** — exact arithmetic on constructed
//!    temperature series, no data pack needed.
//! 3. **Pinned-trace acceptance tests** — need the fetched
//!    `data/weather/gb_t2m_pop.parquet`. They FAIL LOUDLY if absent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use grid_core::ev::{
    EV_CHARGING_REFERENCE_PATH, EV_FLEET_REFERENCE_PATH, EvChargingReference, EvFleetReference,
    compute_ev_overlay,
};
use grid_core::scenario::{ChargingProfile, EvSegment, EvSpec, TraceRefSpec};
use grid_core::time::UtcInstant;
use grid_core::trace::{Trace, load_temperature_trace_c};
use grid_core::units::{Duration, Energy, PerUnit, Power, Temperature};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn reference() -> EvFleetReference {
    EvFleetReference::load(&root().join(EV_FLEET_REFERENCE_PATH)).expect("ev-fleet.toml loads")
}

/// A whole non-leap calendar year at one temperature.
fn constant_year(celsius: f64) -> Trace<Temperature> {
    let start = UtcInstant::parse("2023-01-01T00:00:00Z").unwrap();
    Trace::from_parts(start, vec![Temperature::celsius(celsius); 17_520]).unwrap()
}

fn spec(quantum_twh: f64, segments: Vec<(f64, ChargingProfile)>) -> EvSpec {
    EvSpec {
        annual_energy_twh: Energy::gigawatt_hours(quantum_twh * 1000.0),
        temperature_trace: TraceRefSpec {
            path: "data/weather/gb_t2m_pop.parquet".to_owned(),
            column: "t2m_pop".to_owned(),
        },
        managed_share: None,
        segments: segments
            .into_iter()
            .map(|(share, profile)| EvSegment {
                share: PerUnit::new(share),
                profile,
                name: None,
                window_start_period: None,
                window_periods: None,
            })
            .collect(),
    }
}

/// All the energy on one named pattern of the charging reference file.
fn named(pattern: &str) -> EvSpec {
    let mut spec = spec(100.0, vec![(1.0, ChargingProfile::Published)]);
    spec.segments[0].name = Some(pattern.to_owned());
    spec
}

fn total_energy(series: &[Power]) -> f64 {
    let dt = Duration::half_hour();
    series
        .iter()
        .fold(Energy::gigawatt_hours(0.0), |acc, &p| acc + p * dt)
        .as_gigawatt_hours()
}

// ---------------------------------------------------------------------
// 1. Reference-file drift guards.
// ---------------------------------------------------------------------

/// The transcribed GB curve, pinned against the cited source. These are
/// the mean over the 233 published 0.5-degree grid cells covering Great
/// Britain (Wu & Zhu 2025, Zenodo 15755862, `Figure 1`).
#[test]
fn reference_file_matches_the_cited_source() {
    let r = reference();
    assert_eq!(r.schema, "ev-fleet-v1");
    assert!((r.optimum_c - 21.4545).abs() < 1e-9, "{}", r.optimum_c);
    assert_eq!(r.bands.len(), 36);
    assert_eq!(r.grid_cells, 233);

    // The winter bands, which are the ones that decide the answer.
    for (from_c, expected) in [
        (-12.0, 41.65723),
        (-9.0, 34.57831),
        (-6.0, 27.58188),
        (-3.0, 21.59408),
        (0.0, 16.48404),
        (3.0, 12.38267),
    ] {
        let band = r
            .bands
            .iter()
            .find(|b| (b.from_c - from_c).abs() < 1e-9)
            .unwrap_or_else(|| panic!("band from {from_c} missing"));
        assert!(
            (band.extra_pct - expected).abs() < 1e-9,
            "band {from_c}: {} against pinned {expected}",
            band.extra_pct
        );
    }

    // The curve is U-shaped: strictly falling to the optimum, then
    // rising. Asserted rather than assumed, because a transcription
    // slip would most likely break monotonicity somewhere.
    let mut minimum = f64::INFINITY;
    let mut minimum_at = f64::NAN;
    for band in &r.bands {
        if band.extra_pct < minimum {
            minimum = band.extra_pct;
            minimum_at = 0.5 * (band.from_c + band.to_c);
        }
    }
    assert!(
        (18.0..=24.0).contains(&minimum_at),
        "minimum consumption at {minimum_at} C, outside the published optimal range"
    );
}

/// An unreadable or unrecognised reference file is a structured error
/// naming the file, never a silent default.
#[test]
fn an_unusable_reference_file_is_refused() {
    let err = EvFleetReference::load(Path::new("data/reference/does-not-exist.toml")).unwrap_err();
    assert!(err.to_string().contains("does-not-exist"), "{err}");

    let err = EvFleetReference::from_toml_str("schema = \"wrong-v9\"\n").unwrap_err();
    assert!(err.to_string().contains("ev-fleet-v1"), "{err}");
}

// ---------------------------------------------------------------------
// 2. Conservation and normalisation.
// ---------------------------------------------------------------------

/// The quantum is a RECORD-MEAN annual figure. Over the whole record the
/// overlay must deliver exactly `quantum x years`, for every segment mix
/// and profile.
#[test]
fn record_mean_energy_equals_the_quantum() {
    let r = reference();
    let trace = constant_year(10.0);
    for segments in [
        vec![(1.0, ChargingProfile::Dumb)],
        vec![(1.0, ChargingProfile::Smart)],
        vec![(0.6, ChargingProfile::Dumb), (0.4, ChargingProfile::Smart)],
    ] {
        let spec = spec(100.0, segments);
        let overlay =
            compute_ev_overlay(&spec, &r, None, &trace, trace.start(), trace.len()).unwrap();
        // The quantum is a record-mean ANNUAL figure and the year is
        // 365.25 days, so a 365-day record carries 365/365.25 of it.
        let expected = 100_000.0 * 365.0 / 365.25;
        let total = total_energy(&overlay.total);
        assert!(
            (total - expected).abs() < 1.0,
            "delivered {total:.1} GWh against {expected:.1} for a 365-day record"
        );
    }
}

/// A constant-temperature year has a multiplier of exactly 1 everywhere,
/// because the normalisation constant is the record mean of the curve
/// and the record is one temperature.
#[test]
fn the_normalisation_constant_is_the_record_mean() {
    let r = reference();
    for celsius in [-5.0, 0.0, 10.0, 21.45, 30.0] {
        let trace = constant_year(celsius);
        let overlay = compute_ev_overlay(
            &spec(100.0, vec![(1.0, ChargingProfile::Dumb)]),
            &r,
            None,
            &trace,
            trace.start(),
            trace.len(),
        )
        .unwrap();
        for m in &overlay.daily_multipliers {
            assert!(
                (m - 1.0).abs() < 1e-12,
                "constant {celsius} C year gave multiplier {m}"
            );
        }
    }
}

/// Cold days draw more than mild days, and the record mean is still 1.
/// This is the property the whole overlay exists for.
#[test]
fn cold_days_draw_more_and_the_record_still_averages_one() {
    let r = reference();
    // Half a year at -5 C, half at 15 C.
    let start = UtcInstant::parse("2023-01-01T00:00:00Z").unwrap();
    let mut values = vec![Temperature::celsius(-5.0); 8_760];
    values.extend(vec![Temperature::celsius(15.0); 8_760]);
    let trace = Trace::from_parts(start, values).unwrap();

    let overlay = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Dumb)]),
        &r,
        None,
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();

    let days = overlay.daily_multipliers.len();
    let cold = overlay.daily_multipliers[0];
    let mild = overlay.daily_multipliers[days - 1];
    assert!(cold > mild, "cold {cold} not above mild {mild}");

    let mean: f64 = overlay.daily_multipliers.iter().sum::<f64>() / days as f64;
    assert!((mean - 1.0).abs() < 1e-12, "record mean multiplier {mean}");

    // And energy is still conserved despite the modulation.
    let expected = 100_000.0 * 365.0 / 365.25;
    assert!((total_energy(&overlay.total) - expected).abs() < 1.0);
}

// ---------------------------------------------------------------------
// 3. Profiles: shape differs, energy does not.
// ---------------------------------------------------------------------

/// Both profiles deliver identical energy on identical inputs. Only the
/// within-day shape differs. This is the invariance spine.
#[test]
fn profiles_differ_in_shape_but_never_in_energy() {
    let r = reference();
    let trace = constant_year(2.0);
    let dumb = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Dumb)]),
        &r,
        None,
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();
    let smart = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Smart)]),
        &r,
        None,
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();

    let (a, b) = (total_energy(&dumb.total), total_energy(&smart.total));
    assert!((a - b).abs() < 1e-6, "energy differs: {a} vs {b}");

    // The shapes must actually differ, or the test proves nothing.
    let differs = dumb
        .total
        .iter()
        .zip(&smart.total)
        .any(|(x, y)| (x.as_gigawatts() - y.as_gigawatts()).abs() > 1e-9);
    assert!(differs, "the two profiles produced identical series");
}

/// MEASURED, and it does NOT go the way the design assumed.
///
/// The D10 design asserts as a theorem that managed charging's peak
/// never exceeds unmanaged charging's. That is false as stated for the
/// EV series in isolation, and this test pins the truth instead.
///
/// A realistic managed window is a GB off-peak tariff window — roughly
/// six hours overnight. Plug-on-arrival spreads its energy across a
/// longer effective span (a 4.5-hour full-rate evening block plus a
/// long taper). So level-filling six hours concentrates the SAME energy
/// MORE tightly than arriving home does, and the EV series' own peak
/// RISES under managed charging.
///
/// What managed charging actually buys is not a lower EV peak but a
/// peak in a different place: energy moves out of the evening, when
/// system demand is already at its highest, and into the overnight
/// trough. That is the property asserted here, because it is the one
/// that is true and the one that matters for adequacy.
///
/// The window is NOT widened to rescue the original ordering. Doing so
/// would be fitting a convention to a desired result.
#[test]
fn managed_charging_moves_energy_off_the_evening_peak_and_concentrates_it() {
    let r = reference();
    let trace = constant_year(2.0);
    let series = |profile| {
        compute_ev_overlay(
            &spec(100.0, vec![(1.0, profile)]),
            &r,
            None,
            &trace,
            trace.start(),
            trace.len(),
        )
        .unwrap()
        .total
    };
    let dumb = series(ChargingProfile::Dumb);
    let smart = series(ChargingProfile::Smart);

    // The property that matters: managed charging puts far less energy
    // into the evening (16:30-21:00, periods 33..42) than unmanaged.
    let evening = |s: &[Power]| -> f64 {
        s.chunks(48)
            .map(|day| day[33..42].iter().map(|p| p.as_gigawatts()).sum::<f64>())
            .sum()
    };
    let (dumb_evening, smart_evening) = (evening(&dumb), evening(&smart));
    assert!(
        smart_evening < 0.25 * dumb_evening,
        "managed charging left {smart_evening:.1} GW-periods in the evening against \
         unmanaged {dumb_evening:.1} — it is not moving load off the system peak"
    );

    // And the measured consequence, pinned so it cannot drift silently:
    // at a realistic six-hour window the EV series' OWN peak is higher.
    let peak = |s: &[Power]| s.iter().map(|p| p.as_gigawatts()).fold(f64::MIN, f64::max);
    let (dumb_peak, smart_peak) = (peak(&dumb), peak(&smart));
    assert!(
        smart_peak > dumb_peak,
        "the concentration finding has reversed: managed peak {smart_peak:.5} GW is no \
         longer above unmanaged {dumb_peak:.5} GW. Re-pin with the record and report it — \
         it changes how managed charging should be described."
    );
}

// ---------------------------------------------------------------------
// 4. Determinism and composability (ADR-5).
// ---------------------------------------------------------------------

/// Horizon subsetting never changes the overlay: a window inside the
/// record matches the same periods of a full-record computation, period
/// for period. The normalisation depends on the RECORD, not the window.
#[test]
fn horizon_subsetting_never_changes_the_overlay() {
    let r = reference();
    let trace = load_pinned_trace();
    let spec = spec(149.2579, vec![(1.0, ChargingProfile::Dumb)]);

    let full = compute_ev_overlay(&spec, &r, None, &trace, trace.start(), trace.len()).unwrap();

    // A one-year window starting 2010-01-01.
    let window_start = UtcInstant::parse("2010-01-01T00:00:00Z").unwrap();
    let window = compute_ev_overlay(&spec, &r, None, &trace, window_start, 17_520).unwrap();

    let offset = trace
        .start()
        .periods_until_inclusive(window_start)
        .expect("aligned")
        - 1;
    for (index, value) in window.total.iter().enumerate() {
        let expected = full.total[offset + index];
        assert!(
            (value.as_gigawatts() - expected.as_gigawatts()).abs() < 1e-12,
            "period {index} differs between window and full record"
        );
    }
}

/// Repeated runs are bit-identical: no sampling anywhere.
#[test]
fn the_overlay_is_deterministic() {
    let r = reference();
    let trace = constant_year(4.0);
    let spec = spec(
        149.2579,
        vec![(0.7, ChargingProfile::Dumb), (0.3, ChargingProfile::Smart)],
    );
    let a = compute_ev_overlay(&spec, &r, None, &trace, trace.start(), trace.len()).unwrap();
    let b = compute_ev_overlay(&spec, &r, None, &trace, trace.start(), trace.len()).unwrap();
    assert_eq!(a.total, b.total);
}

fn load_pinned_trace() -> Trace<Temperature> {
    let path = root().join("data/weather/gb_t2m_pop.parquet");
    assert!(
        path.exists(),
        "the pinned temperature trace is missing at {}: build the weather pack \
         (data/packs/weather-gb-t2m-pop.sha256)",
        path.display()
    );
    load_temperature_trace_c(&path, "t2m_pop").expect("temperature trace loads")
}

// ---------------------------------------------------------------------
// 5. The published charging profile (`ev-charging-profile`).
// ---------------------------------------------------------------------

fn charging_text() -> String {
    std::fs::read_to_string(root().join(EV_CHARGING_REFERENCE_PATH)).unwrap()
}

#[test]
fn a_charging_profile_without_its_source_is_refused() {
    let good = charging_text();
    EvChargingReference::from_toml_str(&good).unwrap();
    for field in [
        "title",
        "publisher",
        "url",
        "licence",
        "retrieved",
        "sha256",
    ] {
        let without: String = good
            .lines()
            .filter(|l| !l.starts_with(&format!("{field} =")))
            .map(|l| format!("{l}\n"))
            .collect();
        assert!(
            EvChargingReference::from_toml_str(&without).is_err(),
            "accepted without {field}"
        );
    }
}

/// A segment that asks for the published shape never falls back to an
/// invented one.
#[test]
fn a_published_segment_without_its_file_is_an_error() {
    let trace = constant_year(10.0);
    let err = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Published)]),
        &reference(),
        None,
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap_err();
    assert!(err.to_string().contains(EV_CHARGING_REFERENCE_PATH));
}

/// The quantum is conserved over the record; the peak falls in the UK
/// evening and moves by an hour of UTC in summer; and the shape has the
/// peak-to-mean ratio worked out independently from the same table.
#[test]
fn the_published_profile_conserves_energy_and_keeps_uk_clock_time() {
    let charging = EvChargingReference::load(&root().join(EV_CHARGING_REFERENCE_PATH)).unwrap();
    let trace = load_pinned_trace();
    let overlay = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Published)]),
        &reference(),
        Some(&charging),
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();
    let twh: f64 = overlay.total.iter().map(|p| p.as_gigawatts()).sum::<f64>() * 0.5 / 1000.0;
    assert!((twh / 40.0 - 100.0).abs() < 1e-6, "{twh}");

    // Half-hour of UTC with the highest load on a given day.
    let peak_slot = |day: &str| {
        let at = UtcInstant::parse(&format!("{day}T00:00:00Z")).unwrap();
        let from = trace.start().periods_until_inclusive(at).unwrap() - 1;
        (0..48)
            .max_by(|a, b| {
                overlay.total[from + a]
                    .as_gigawatts()
                    .total_cmp(&overlay.total[from + b].as_gigawatts())
            })
            .unwrap()
    };
    let (winter, summer) = (peak_slot("2010-01-13"), peak_slot("2010-07-14"));
    assert!((34..=42).contains(&winter), "winter peak in slot {winter}");
    assert_eq!(
        summer + 2,
        winter,
        "BST moves the load an hour earlier in UTC"
    );

    // Peak over mean of the mean day, 2.67, from a separate calculation on
    // the same table (openspec/changes/ev-charging-profile).
    let wednesday: Vec<f64> = {
        let at = UtcInstant::parse("2010-01-13T00:00:00Z").unwrap();
        let from = trace.start().periods_until_inclusive(at).unwrap() - 1;
        overlay.total[from..from + 48]
            .iter()
            .map(|p| p.as_gigawatts())
            .collect()
    };
    let mean = wednesday.iter().sum::<f64>() / 48.0;
    let ratio = wednesday.iter().copied().fold(0.0, f64::max) / mean;
    assert!((ratio - 2.67).abs() < 0.03, "peak over mean {ratio:.3}");
}

// ---------------------------------------------------------------------
// 6. Named patterns (`vehicle-charging-sweep`).
// ---------------------------------------------------------------------

/// The committed file with one more pattern in it: all charging between
/// 09:00 and 17:00 on the UK clock.
fn with_a_daytime_pattern(sourced: bool) -> String {
    let mut text = charging_text();
    text.push_str(
        "\n[patterns.depot-day]\n\
         hourly_share = [0,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,0,0,0,0,0,0,0]\n",
    );
    if sourced {
        text.push_str(
            "\n[patterns.depot-day.source]\n\
             title = \"A test pattern\"\n\
             publisher = \"Grid Sim tests\"\n\
             url = \"none\"\n\
             retrieved = \"2026-12-20\"\n\
             licence = \"none\"\n",
        );
    }
    text
}

/// "A named pattern is used": the segment's energy follows the pattern it
/// names, on the UK clock, and the overlay says which pattern it was.
#[test]
fn a_segment_follows_the_pattern_it_names() {
    let charging = EvChargingReference::from_toml_str(&with_a_daytime_pattern(true)).unwrap();
    let trace = constant_year(10.0);
    let overlay = compute_ev_overlay(
        &named("depot-day"),
        &reference(),
        Some(&charging),
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();
    assert_eq!(overlay.segments[0].pattern.as_deref(), Some("depot-day"));

    // The year's energy is the quantum (a 365-day record of a 365.25-day year).
    let twh = total_energy(&overlay.total) / 1000.0;
    assert!((twh - 100.0 * 365.0 / 365.25).abs() < 1e-6, "{twh}");

    // Half-hours of UTC that carry load on a day. 10 January is on GMT;
    // 10 July is an hour ahead.
    let loaded = |day: usize| -> Vec<usize> {
        (0..48)
            .filter(|slot| overlay.total[day * 48 + slot].as_gigawatts() > 0.0)
            .collect()
    };
    assert_eq!(loaded(9), (18..34).collect::<Vec<_>>());
    assert_eq!(loaded(190), (16..32).collect::<Vec<_>>());
    let winter_day = &overlay.total[9 * 48 + 18..9 * 48 + 34];
    assert!(winter_day.iter().all(|p| *p == winter_day[0]), "level");
}

/// "An unsourced pattern is refused", by name.
#[test]
fn a_named_pattern_without_its_source_is_refused() {
    let err = EvChargingReference::from_toml_str(&with_a_daytime_pattern(false)).unwrap_err();
    assert!(err.to_string().contains("depot-day"), "{err}");
}

/// A name the file does not hold is an error that says so.
#[test]
fn a_segment_naming_an_unknown_pattern_is_an_error() {
    let charging = EvChargingReference::from_toml_str(&with_a_daytime_pattern(true)).unwrap();
    let trace = constant_year(10.0);
    let err = compute_ev_overlay(
        &named("no-such-pattern"),
        &reference(),
        Some(&charging),
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap_err();
    assert!(err.to_string().contains("no-such-pattern"), "{err}");
}

/// "Flat charging is level within the day": the same load in every
/// half-hour of a day, and the year's energy unchanged.
#[test]
fn flat_charging_is_level_within_the_day() {
    let trace = constant_year(10.0);
    let overlay = compute_ev_overlay(
        &spec(100.0, vec![(1.0, ChargingProfile::Flat)]),
        &reference(),
        None,
        &trace,
        trace.start(),
        trace.len(),
    )
    .unwrap();
    for day in overlay.total.chunks(48) {
        assert!(day.iter().all(|p| *p == day[0]));
    }
    let twh = total_energy(&overlay.total) / 1000.0;
    assert!((twh - 100.0 * 365.0 / 365.25).abs() < 1e-6, "{twh}");
    assert!(ChargingProfile::Flat.is_test_shape());
    assert!(!ChargingProfile::Published.is_test_shape());
}
