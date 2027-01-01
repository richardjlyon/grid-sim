//! The fourth blind review, settling pass 1: what its findings put on the two
//! lists and in the files around them. Fast: no data pack, no model run.
//! Each test reads a file as committed and holds it to what
//! `docs/notes/publication-gate-results.md` ("The fourth blind review (21
//! December 2026): result, and the marks for settling it") says.
//!
//! The lists are read here as plain TOML on purpose: a test that names the
//! words it expects cannot be satisfied by a change to the list's own types.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn text(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|_| panic!("{path} is unreadable"))
}

fn table(path: &str) -> toml::Table {
    text(path).parse().unwrap()
}

fn challenges() -> Vec<toml::Table> {
    table("claims/challenges.toml")["challenge"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_table().unwrap().clone())
        .collect()
}

fn challenge(id: &str) -> toml::Table {
    challenges()
        .into_iter()
        .find(|c| c["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("challenge {id} is not on the list"))
}

fn settings(id: &str) -> Vec<toml::Value> {
    challenge(id)["settings"].as_array().unwrap().clone()
}

fn label(value: &toml::Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

// ---------------------------------------------------------------------
// Mark 1: every setting the reviewer used is on the list, or listed as
// refused with the reason.
// ---------------------------------------------------------------------

#[test]
fn the_ten_new_challenges_are_on_the_list_with_the_settings_the_rulings_give() {
    for (id, system, count, built) in [
        ("backup-availability", "ccc2050", 2, true),
        ("nuclear-availability-2050", "ccc2050", 3, true),
        ("reserve", "ccc2050", 2, true),
        ("flexibility-window", "ccc2050", 6, true),
        ("commercial-vehicle-charging", "ccc2050", 3, true),
        ("demand-growth-shape", "ccc2050", 3, true),
        ("heat-temperature-memory", "ccc2050", 2, true),
        ("electrolysis-2030", "cp2030", 4, false),
        ("supply-over-demand", "royal-society", 7, true),
        ("store-unit", "royal-society", 2, false),
    ] {
        let c = challenge(id);
        assert_eq!(
            c["systems"].as_array().unwrap(),
            &vec![toml::Value::from(system)],
            "{id}"
        );
        assert_eq!(c["settings"].as_array().unwrap().len(), count, "{id}");
        assert_eq!(c["built"].as_bool(), Some(built), "{id}");
        assert!(
            c["from"]
                .as_str()
                .unwrap()
                .starts_with("fourth review, section"),
            "{id}: from"
        );
        assert!(!c["source"].as_str().unwrap().trim().is_empty(), "{id}");
        // The as-built setting comes first, so no existing index or table moves.
        assert!(
            label(&settings(id)[0]).contains("as built)"),
            "{id}: the first setting is the as-built one"
        );
    }
}

#[test]
fn the_flexibility_window_has_the_six_settings_each_its_own() {
    let words: Vec<String> = settings("flexibility-window").iter().map(label).collect();
    for (i, expect) in [
        "48 hours from the first half-hour of the record (as built)",
        "48 hours, the first block starting 12 hours later",
        "48 hours, the first block starting 24 hours later",
        "48 hours, the first block starting 36 hours later",
        "a 24-hour window",
        "a 96-hour window",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(&words[i], expect);
    }
}

#[test]
fn the_royal_society_supply_setting_is_the_reviewers_seven_with_the_lean_file_first() {
    let words = settings("supply-over-demand");
    let numbers: Vec<f64> = words
        .iter()
        .map(|v| {
            v.as_float().unwrap_or_else(|| {
                label(v)
                    .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap()
            })
        })
        .collect();
    assert_eq!(numbers, vec![1.47, 1.234, 1.30, 1.33, 1.40, 1.79, 2.10]);
}

#[test]
fn the_existing_challenges_gain_the_reviewers_settings_at_the_end() {
    let efficiency: Vec<f64> = settings("store-efficiency")
        .iter()
        .map(|v| v.as_float().unwrap())
        .collect();
    assert_eq!(efficiency, vec![0.35, 0.40, 0.45, 0.34, 0.32, 0.30]);
    let floors: Vec<String> = settings("frequency-floor").iter().map(label).collect();
    assert_eq!(
        floors,
        vec![
            "48.8 Hz (first stage of load shedding, as built)",
            "49.2 Hz (the standard for an infrequent loss, 1,800 MW)",
            "49.5 Hz (the standard for a normal loss, 1,320 MW)",
        ]
    );
}

#[test]
fn the_store_power_line_says_the_fourth_review_re_ran_the_store_rule_outside_the_engine() {
    let source = challenge("store-power")["source"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        source.contains("fourth review") && source.contains("outside the engine"),
        "{source}"
    );
}

#[test]
fn the_heat_pump_line_says_what_is_run_and_that_yearly_demand_moves() {
    let source = challenge("heat-pump-performance")["source"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        source.contains("not recalibrated") && source.contains("yearly demand"),
        "{source}"
    );
}

#[test]
fn a_setting_with_no_source_in_the_repository_is_listed_as_refused_with_the_reason() {
    let file = table("claims/challenges.toml");
    let refused = file["refused"].as_array().unwrap();
    let cables = refused
        .iter()
        .map(|v| v.as_table().unwrap())
        .find(|r| {
            r["challenge"].as_str() == Some("cables") && r["setting"].as_str() == Some("0.918")
        })
        .expect("cables 0.918 is listed as refused");
    assert!(
        cables["reason"]
            .as_str()
            .unwrap()
            .contains("no source for it is in the repository")
    );
    assert!(
        !settings("cables")
            .iter()
            .any(|v| (v.as_float().unwrap() - 0.918).abs() < 1e-9),
        "0.918 is not a setting: the derating file does not carry it"
    );
    for r in refused.iter().map(|v| v.as_table().unwrap()) {
        for field in ["challenge", "setting", "from", "reason"] {
            assert!(!r[field].as_str().unwrap().trim().is_empty(), "{r:?}");
        }
        challenge(r["challenge"].as_str().unwrap());
    }
}

#[test]
fn the_cables_file_really_has_no_figure_of_0_918() {
    let file = text("data/reference/interconnector-derating.toml");
    assert!(!file.contains("0.918"));
}

// ---------------------------------------------------------------------
// The labels hold against the reference files they quote.
// ---------------------------------------------------------------------

fn number_at_start(words: &str) -> f64 {
    words
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

/// "1,800 MW" in a label.
fn loss_in(words: &str) -> Option<f64> {
    let at = words.find(" MW")?;
    let before = &words[..at];
    let start = before
        .rfind(|c: char| !(c.is_ascii_digit() || c == ','))
        .map_or(0, |i| i + 1);
    before[start..].replace(',', "").parse().ok()
}

#[test]
fn each_frequency_floor_label_holds_its_frequency_and_loss_against_the_reference_file() {
    let file = table("data/reference/stability-2019-event.toml");
    let now = file["standards_current"].as_table().unwrap();
    let then = file["standards_2019"].as_table().unwrap();
    let floors: Vec<String> = settings("frequency-floor").iter().map(label).collect();
    assert_eq!(floors.len(), 3);
    // 48.8 Hz: the first stage of load shedding. It names no loss.
    assert_eq!(
        number_at_start(&floors[0]),
        now["lfdd_stage1_hz"].as_float().unwrap()
    );
    assert_eq!(loss_in(&floors[0]), None);
    // 49.2 Hz: the floor for the infrequent loss, 1,800 MW.
    assert_eq!(
        number_at_start(&floors[1]),
        now["sqss_infrequent_loss_floor_hz"].as_float().unwrap()
    );
    assert_eq!(
        loss_in(&floors[1]),
        Some(then["sqss_infrequent_infeed_loss_mw"].as_integer().unwrap() as f64)
    );
    assert!(floors[1].contains("infrequent loss"));
    // 49.5 Hz: the floor for a normal loss, 1,320 MW (the bottom of the statutory range).
    assert_eq!(
        number_at_start(&floors[2]),
        then["statutory_range_hz"].as_array().unwrap()[0]
            .as_float()
            .unwrap()
    );
    assert_eq!(
        loss_in(&floors[2]),
        Some(then["sqss_normal_infeed_loss_mw"].as_integer().unwrap() as f64)
    );
    assert!(floors[2].contains("normal loss"));
}

#[test]
fn the_backup_and_nuclear_availability_labels_hold_against_the_plant_availability_file() {
    let file = table("data/reference/plant-availability.toml");
    let factors = file["availability"].as_table().unwrap();
    let backup: Vec<f64> = settings("backup-availability")
        .iter()
        .map(|v| number_at_start(&label(v)))
        .collect();
    assert_eq!(
        backup[0],
        factors["low_carbon_dispatchable"].as_float().unwrap()
    );
    assert_eq!(backup[1], factors["hydrogen_turbine"].as_float().unwrap());
    let nuclear: Vec<f64> = settings("nuclear-availability-2050")
        .iter()
        .map(|v| v.as_float().unwrap_or_else(|| number_at_start(&label(v))))
        .collect();
    assert_eq!(nuclear[0], factors["nuclear"].as_float().unwrap());
    assert_eq!(nuclear[1..], [0.85, 0.90]);
}

// ---------------------------------------------------------------------
// Mark 5 and the page's opening: the combinations a reviewer found.
// ---------------------------------------------------------------------

#[test]
fn the_combinations_a_reviewer_found_are_on_the_list_with_their_claims_and_settings() {
    let file = table("claims/challenges.toml");
    let combos = file["combination"].as_array().unwrap();
    let get = |id: &str| {
        combos
            .iter()
            .map(|v| v.as_table().unwrap())
            .find(|c| c["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("combination {id} is missing"))
    };
    let claims_of = |c: &toml::Table| -> Vec<String> {
        c["claims"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };
    let low = get("committee-low-corner-top-up");
    assert_eq!(
        claims_of(low),
        vec![
            "ccc2050-backup-exceeds-published",
            "ccc2050-backup-no-shortfall",
            "ccc2050-backup-at-standard",
            "ccc2050-unserved-on-published-fleet",
        ]
    );
    let every = get("committee-every-advantage");
    assert_eq!(claims_of(every).len(), 5);
    for id in ["clean-power-share-lowest", "clean-power-share-highest"] {
        assert_eq!(
            claims_of(get(id)),
            vec!["cp2030-planned-wires-recover-part"],
            "{id}"
        );
    }
    let settings_of = |c: &toml::Table, name: &str| c["settings"][name].as_integer();
    assert_eq!(settings_of(low, "store-rule"), Some(1));
    assert_eq!(settings_of(low, "cables"), Some(3));
    assert_eq!(settings_of(every, "nuclear-availability-2050"), Some(2));
    assert_eq!(settings_of(every, "backup-availability"), Some(1));
    assert_eq!(settings_of(every, "demand-growth-shape"), Some(2));
    // Read from the row names `s2 n2 t2 w2 f1 o0` and `s0 n2 t2 w2 f0 o1` of the fourth review.
    let lowest = get("clean-power-share-lowest");
    assert_eq!(settings_of(lowest, "trade-in-surplus"), Some(2));
    assert_eq!(settings_of(lowest, "wind-lift"), Some(2));
    assert_eq!(settings_of(lowest, "flow-rule"), Some(1));
    let highest = get("clean-power-share-highest");
    assert_eq!(settings_of(highest, "store-rule"), Some(0));
    assert_eq!(settings_of(highest, "trade-in-surplus"), Some(2));
    assert_eq!(settings_of(highest, "wind-lift"), Some(2));
    assert_eq!(settings_of(highest, "wire-outages"), Some(1));
    for c in combos.iter().map(|v| v.as_table().unwrap()) {
        assert!(c["from"].as_str().unwrap().starts_with("fourth review"));
        assert!(!c["source"].as_str().unwrap().trim().is_empty());
    }
}

// ---------------------------------------------------------------------
// Plain faults (item 7).
// ---------------------------------------------------------------------

#[test]
fn the_stale_sentence_about_electrolyser_sizes_is_gone_and_what_is_known_is_said() {
    let stale = "found no size that serves all demand at 80 GW or 60 GW";
    for path in [
        "docs/10-limits.md",
        "docs/11-claims.md",
        "claims/challenges.toml",
    ] {
        assert!(!text(path).contains(stale), "{path} still says it");
    }
    let limits = text("docs/10-limits.md");
    let at = limits.find("R3-M14").expect("R3-M14 is in the limits page");
    let entry = &limits[at..(at + 4000).min(limits.len())];
    assert!(entry.contains("fourth review"), "{entry}");
    assert!(entry.contains("89") && entry.contains("58 GW"), "{entry}");
    assert!(
        entry.to_lowercase().contains("we have not run it"),
        "{entry}"
    );
}

#[test]
fn the_lean_royal_society_file_says_one_thing_about_comparability() {
    let file = text("scenarios/royal-society-37y-lean.toml");
    let head: String = file
        .lines()
        .take(60)
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\n# ", " ");
    assert!(head.contains("no file here is directly comparable"));
    for stale in [
        "~1.35x",
        "sits inside that range",
        "is the RS-COMPARABLE point",
        "58,432",
    ] {
        assert!(!head.contains(stale), "the file still says {stale:?}");
    }
}

#[test]
fn the_claims_list_header_says_what_happened_to_the_bounds() {
    let file = text("claims/claims.toml");
    let header: String = file
        .lines()
        .take_while(|l| l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !header.contains("before any challenge run"),
        "the header still says the claims were fixed before any challenge run"
    );
    let header = header.replace("\n# ", " ");
    assert!(
        header.contains("Three bounds were changed after the first run"),
        "{header}"
    );
}

#[test]
fn the_challenges_list_header_says_which_settings_were_fixed_before_the_first_run() {
    let file = text("claims/challenges.toml");
    let header: String = file
        .lines()
        .take_while(|l| l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !header.contains("Fixed on 21 December 2026, before any challenge run"),
        "{header}"
    );
    let header = header.replace("\n# ", " ");
    assert!(
        header.contains("The first list was fixed before the first run"),
        "{header}"
    );
    assert!(header.contains("marked by their `from` line"), "{header}");
}
