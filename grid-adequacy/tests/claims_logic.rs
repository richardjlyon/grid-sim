//! The claims test, the pass mark and the corners: plain functions of the
//! numbers (marks 3 and 5 of `docs/notes/publication-gate-results.md`,
//! "The claims test: the marks, fixed before any run"). No data needed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "claims_common/mod.rs"]
mod claims;

use claims::{Candidates, Claim, Condition, Verdict, corner_picks, judge, parse_claims};

fn claim(text: &str) -> Claim {
    parse_claims(text).claim.remove(0)
}

fn labelled(values: &[f64]) -> Vec<(String, f64)> {
    values
        .iter()
        .enumerate()
        .map(|(i, v)| (format!("result {i}"), *v))
        .collect()
}

#[test]
fn a_holds_if_is_read_in_each_of_its_four_forms() {
    assert_eq!(Condition::parse("equals 40"), Ok(Condition::Equals(40.0)));
    assert_eq!(
        Condition::parse("above 38 on both measures"),
        Ok(Condition::Above(38.0))
    );
    assert_eq!(
        Condition::parse("below 1,800"),
        Ok(Condition::Below(1800.0))
    );
    assert_eq!(
        Condition::parse("lies between 0.3 and 0.9"),
        Ok(Condition::Between(0.3, 0.9))
    );
    assert!(Condition::parse("is rather large").is_err());
}

#[test]
fn each_form_holds_exactly_where_its_words_say() {
    assert!(Condition::Equals(40.0).holds(40.0));
    assert!(!Condition::Equals(40.0).holds(39.0));
    assert!(Condition::Above(38.0).holds(38.5));
    assert!(!Condition::Above(38.0).holds(38.0));
    assert!(Condition::Below(1800.0).holds(1620.0));
    assert!(!Condition::Below(1800.0).holds(1800.0));
    assert!(Condition::Between(0.3, 0.9).holds(0.3));
    assert!(Condition::Between(0.3, 0.9).holds(0.9));
    assert!(!Condition::Between(0.3, 0.9).holds(0.95));
}

fn candidates() -> Vec<Candidates> {
    vec![
        Candidates {
            challenge: "rule".into(),
            as_built: 0,
            results: vec![(0, 100.0), (1, 103.0), (2, 90.0)],
        },
        Candidates {
            challenge: "cables".into(),
            as_built: 2,
            results: vec![(0, 139.0), (1, 113.0), (2, 100.0), (3, 97.0)],
        },
        Candidates {
            challenge: "tied".into(),
            as_built: 1,
            results: vec![(0, 5.0), (1, 5.0), (2, 5.0)],
        },
    ]
}

#[test]
fn the_highest_corner_takes_the_setting_with_the_highest_result_of_each_challenge() {
    assert_eq!(
        corner_picks(&candidates(), true),
        vec![
            ("rule".to_owned(), 1),
            ("cables".to_owned(), 0),
            ("tied".to_owned(), 1)
        ]
    );
}

#[test]
fn the_lowest_corner_takes_the_setting_with_the_lowest_result_of_each_challenge() {
    assert_eq!(
        corner_picks(&candidates(), false),
        vec![
            ("rule".to_owned(), 2),
            ("cables".to_owned(), 3),
            ("tied".to_owned(), 1)
        ]
    );
}

const DIRECTION: &str = r#"
[[claim]]
id = "d"
system = "future"
status = "draft"
kind = "direction"
holds_if = "above 38 on both measures"
pins = ["a"]
"#;

#[test]
fn a_direction_passes_only_if_every_result_meets_it() {
    let c = claim(DIRECTION);
    assert_eq!(judge(&c, &[labelled(&[40.0, 50.0, 39.0])]), Verdict::Passes);
    let verdict = judge(&c, &[labelled(&[40.0, 37.0, 39.0])]);
    match verdict {
        Verdict::Fails(breaks) => {
            assert_eq!(breaks.len(), 1, "{breaks:?}");
            assert!(
                breaks[0].contains("result 1") && breaks[0].contains("37"),
                "{breaks:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_direction_with_two_measures_must_hold_on_both() {
    let c = claim(DIRECTION);
    let verdict = judge(&c, &[labelled(&[40.0, 50.0]), labelled(&[41.0, 30.0])]);
    assert!(matches!(verdict, Verdict::Fails(_)), "{verdict:?}");
}

const CENTRAL: &str = r#"
[[claim]]
id = "c"
system = "future"
status = "draft"
kind = "central"
sentence = "The fleet needs 86 GW, 6.0 TWh a year, 46% of it, 1,297 MW and forty years."
pins = ["a"]
[[claim.figure]]
text = "86 GW"
pin = "a.gw"
[[claim.figure]]
text = "6.0 TWh"
pin = "a.twh"
[[claim.figure]]
text = "46%"
pin = "a.share"
[[claim.figure]]
text = "1,297 MW"
pin = "a.mw"
[[claim.figure]]
text = "forty"
pin = "a.years"
"#;

fn read(key: &str) -> f64 {
    match key {
        "a.gw" => 86.0,
        "a.twh" => 6.009_318,
        "a.share" => 0.462_88,
        "a.mw" => 1_296.997,
        "a.years" => 40.0,
        other => panic!("no pin {other}"),
    }
}

#[test]
fn a_central_claim_has_no_pass_mark_and_no_verdict_of_holds_or_fails() {
    let c = claim(CENTRAL);
    assert_eq!(
        judge(&c, &[labelled(&[1.0, 500.0, -3.0])]),
        Verdict::Central
    );
}

#[test]
fn a_figure_is_held_to_its_pin_rounded_to_the_digits_printed() {
    let file = parse_claims(CENTRAL);
    assert_eq!(claims::figure_faults(&file, &read), Vec::<String>::new());
}

#[test]
fn a_figure_that_is_not_its_pin_rounded_fails_and_names_the_claim_and_figure() {
    for (key, moved, text) in [
        ("a.gw", 86.6, "86 GW"),
        ("a.twh", 6.06, "6.0 TWh"),
        ("a.share", 0.475, "46%"),
        ("a.mw", 1_297.6, "1,297 MW"),
        ("a.years", 39.0, "forty"),
    ] {
        let file = parse_claims(CENTRAL);
        let moved_read = |k: &str| if k == key { moved } else { read(k) };
        let said = claims::figure_faults(&file, &moved_read);
        assert_eq!(said.len(), 1, "{key}: {said:?}");
        assert!(said[0].contains('c') && said[0].contains(text), "{said:?}");
    }
}

#[test]
fn a_record_has_no_pass_mark() {
    let c = claim(
        r#"
[[claim]]
id = "p"
system = "record"
status = "draft"
kind = "record"
pins = ["a"]
"#,
    );
    assert_eq!(judge(&c, &[labelled(&[28.5])]), Verdict::Record);
}

// ---------------------------------------------------------------------
// The plan, read against the real lists.
// ---------------------------------------------------------------------

use claims::{Slot, key, load_challenges, load_claims, measures_of, plan};

/// The own case each claim ran at in the first pass, written out here as
/// plain numbers (from the pins of that pass), as an independent check that
/// reading the lists gives the same cases. Index of the setting, by system.
fn first_pass_own_case(claim: &claims::Claim, challenge: &str) -> usize {
    match (claim.system.as_str(), challenge) {
        ("ccc2050", "store-rule") => 0,
        ("ccc2050", "nuclear-minimum" | "cables") => 2,
        ("ccc2050", "electrolysis") => 1,
        ("cp2030", "store-rule" | "nuclear-minimum") => 2,
        ("royal-society", "wind-lift") => 2,
        ("royal-society", "store-efficiency") => 1,
        ("stability", "load-damping") => 2,
        // Moved from the 48.8 Hz floor to the 49.2 Hz floor by Richard's ruling of
        // 21 December 2026 (the standard's floor for a loss of 1,800 MW).
        ("stability", "frequency-floor") => 1,
        _ => 0,
    }
}

#[test]
fn reading_the_lists_gives_every_claim_the_own_case_it_ran_at_in_the_first_pass() {
    let (claims, challenges) = (load_claims(), load_challenges());
    for claim in &claims.claim {
        for name in &claim.challenges {
            let challenge = challenges.challenge.iter().find(|c| &c.id == name).unwrap();
            let index = claims::own_index(claim, challenge)
                .unwrap_or_else(|| panic!("{}: no own case for {name}", claim.id));
            assert!(
                index < challenge.settings.len(),
                "{}: {name} own case {index} of {}",
                claim.id,
                challenge.settings.len()
            );
            assert_eq!(
                index,
                first_pass_own_case(claim, name),
                "{}: {name}",
                claim.id
            );
        }
    }
}

#[test]
fn claims_of_one_system_agree_on_the_own_case_of_each_challenge() {
    let (claims, challenges) = (load_claims(), load_challenges());
    for challenge in &challenges.challenge {
        for system in &challenge.systems {
            let mut seen: Vec<(String, usize)> = Vec::new();
            for claim in claims
                .claim
                .iter()
                .filter(|c| &c.system == system && c.challenges.contains(&challenge.id))
            {
                seen.push((
                    claim.id.clone(),
                    claims::own_index(claim, challenge).unwrap(),
                ));
            }
            assert!(
                seen.windows(2).all(|w| w[0].1 == w[1].1),
                "{system}, {}: {seen:?}",
                challenge.id
            );
        }
    }
}

fn slots(claim_id: &str, measure: Option<&str>, challenge: &str) -> Vec<Slot> {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims.claim.iter().find(|c| c.id == claim_id).unwrap();
    plan(claim, measure, &challenges)
        .into_iter()
        .find(|row| row.challenge == challenge)
        .unwrap_or_else(|| panic!("{claim_id} has no row for {challenge}"))
        .settings
        .into_iter()
        .map(|(_, _, slot)| slot)
        .collect()
}

#[test]
fn a_setting_the_challenges_file_says_cannot_be_built_is_never_run() {
    // store-power is `built = false`: the as-built row is still the own case.
    let slots = slots("rs-store-size", None, "store-power");
    assert_eq!(slots[0], Slot::AsBuilt);
    assert!(
        matches!(slots[1], Slot::NotRun(n) if n.reason.contains("rating") && !n.push.is_empty())
    );
}

#[test]
fn a_backup_figure_is_not_run_under_cycling_but_a_shortfall_figure_is() {
    // The engine refuses a capacity requirement under the cycling rule.
    let backup = slots("ccc2050-backup-no-shortfall", None, "store-rule");
    assert_eq!(backup[0], Slot::AsBuilt);
    assert_eq!(backup[1], Slot::Run);
    assert!(matches!(backup[2], Slot::NotRun(_)));
    let shortfall = slots("ccc2050-published-fleet-short", None, "store-rule");
    assert_eq!(shortfall, vec![Slot::AsBuilt, Slot::Run, Slot::Run]);
}

#[test]
fn the_claim_tested_on_two_measures_names_both() {
    let claims = load_claims();
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-exceeds-published")
        .unwrap();
    assert_eq!(
        measures_of(claim),
        vec![Some("no_shortfall"), Some("at_standard")]
    );
    let other = claims
        .claim
        .iter()
        .find(|c| c.id == "rs-store-size")
        .unwrap();
    assert_eq!(measures_of(other), vec![None]);
}

#[test]
fn pin_keys_start_with_claims_then_the_claim_then_the_measure_if_any() {
    assert_eq!(
        key("rs-store-size", None, "own_case"),
        "claims.rs-store-size.own_case"
    );
    assert_eq!(
        key(
            "ccc2050-backup-exceeds-published",
            Some("at_standard"),
            "cables.3"
        ),
        "claims.ccc2050-backup-exceeds-published.at_standard.cables.3"
    );
}

// ---------------------------------------------------------------------
// The outcome of a measure, built from the plan.
// ---------------------------------------------------------------------

use claims::{State, outcome};

#[test]
fn the_outcome_runs_only_the_settings_the_plan_runs_and_builds_both_corners_from_them() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "rs-store-size")
        .unwrap();
    let mut asked: Vec<(String, usize)> = Vec::new();
    let mut one = |challenge: &str, index: usize| {
        asked.push((challenge.to_owned(), index));
        // efficiency 0.35 (index 0) needs a bigger store, 0.45 (index 2) a smaller one;
        // 0.34, 0.32 and 0.30 (indexes 3 to 5, added by the fourth review) bigger still
        match (challenge, index) {
            ("store-efficiency", 0) => 47.7,
            ("store-efficiency", 2) => 38.9,
            ("store-efficiency", 3) => 48.7,
            ("store-efficiency", 4) => 54.3,
            ("store-efficiency", 5) => 66.9,
            // the lifted wind of the second pass shrinks the store
            ("wind-lift", 0) => 30.0,
            // the fleet at other multiples of demand (indexes 1 to 6)
            ("supply-over-demand", 1) => 237.4,
            ("supply-over-demand", 2) => 103.0,
            ("supply-over-demand", 3) => 85.3,
            ("supply-over-demand", 4) => 48.5,
            ("supply-over-demand", 5) => 28.0,
            ("supply-over-demand", 6) => 23.7,
            other => panic!("asked for {other:?}"),
        }
    };
    let mut corner_asked: Vec<Vec<(String, usize)>> = Vec::new();
    let mut corner = |_highest: bool, picks: &[(String, usize)]| {
        corner_asked.push(picks.to_vec());
        picks.iter().map(|(_, i)| *i as f64).sum::<f64>() + 100.0
    };
    let got = outcome(claim, None, &challenges, 42.9, &mut one, &mut corner);
    assert_eq!(got.own, 42.9);
    let mut expected: Vec<(String, usize)> = [0, 2, 3, 4, 5]
        .iter()
        .map(|i| ("store-efficiency".to_owned(), *i))
        .collect();
    expected.push(("wind-lift".to_owned(), 0));
    expected.extend((1..=6).map(|i| ("supply-over-demand".to_owned(), i)));
    assert_eq!(asked, expected);
    let pick = |c: &claims::Corner, name: &str| c.picks.iter().find(|(n, _)| n == name).unwrap().1;
    assert_eq!(pick(&got.highest, "store-efficiency"), 5);
    assert_eq!(pick(&got.lowest, "store-efficiency"), 2);
    assert_eq!(pick(&got.highest, "store-power"), 0);
    assert_eq!(pick(&got.highest, "wind-lift"), 2);
    assert_eq!(pick(&got.lowest, "wind-lift"), 0);
    assert_eq!(pick(&got.highest, "supply-over-demand"), 2 - 1);
    assert_eq!(pick(&got.lowest, "supply-over-demand"), 6);
    assert_eq!(pick(&got.highest, "store-unit"), 0);
    assert_eq!(got.highest.value, 100.0 + 5.0 + 0.0 + 2.0 + 1.0 + 0.0);
    assert_eq!(got.lowest.value, 100.0 + 2.0 + 0.0 + 0.0 + 6.0 + 0.0);
    let store_power = got
        .rows
        .iter()
        .find(|r| r.challenge == "store-power")
        .unwrap();
    assert_eq!(store_power.settings[0].state, State::AsBuilt);
    assert!(matches!(store_power.settings[1].state, State::NotRun(_)));
    let labelled = got.labelled();
    assert_eq!(labelled.len(), 1 + 12 + 2);
}

#[test]
fn a_corner_with_every_challenge_as_built_is_the_own_case_and_runs_nothing() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "gb2050-largest-loss")
        .unwrap();
    // Every setting of every challenge gives the own-case figure: ties go to as built.
    let mut one = |_: &str, _: usize| 1620.0;
    let mut corner = |_: bool, _: &[(String, usize)]| panic!("a corner at the own case was run");
    let got = outcome(claim, None, &challenges, 1620.0, &mut one, &mut corner);
    assert_eq!(got.highest.value, 1620.0);
    assert_eq!(got.lowest.value, 1620.0);
    assert!(!got.highest.ran && !got.lowest.ran, "nothing was run");
}

// ---------------------------------------------------------------------
// The suite fails for a published claim that fails, and not for a draft.
// ---------------------------------------------------------------------

#[test]
fn a_published_claim_that_fails_is_named_and_a_draft_that_fails_is_not() {
    let both = |status_of_second: &str| {
        parse_claims(&format!(
            r#"
[[claim]]
id = "first"
system = "future"
status = "published"
kind = "direction"
holds_if = "above 38"
pins = ["a"]

[[claim]]
id = "second"
system = "future"
status = "{status_of_second}"
kind = "direction"
holds_if = "above 38"
pins = ["a"]
"#
        ))
    };
    let failing = |claims: &claims::ClaimsFile| {
        let verdicts: Vec<(String, Verdict)> = claims
            .claim
            .iter()
            .map(|c| (c.id.clone(), Verdict::Fails(vec!["x: 1".into()])))
            .collect();
        claims::page::failing_published(claims, &verdicts)
    };
    assert_eq!(failing(&both("draft")), vec!["first".to_owned()]);
    assert_eq!(
        failing(&both("published")),
        vec!["first".to_owned(), "second".to_owned()]
    );
    // A published claim that passes is not named.
    let claims = both("draft");
    let verdicts = vec![
        ("first".to_owned(), Verdict::Passes),
        ("second".to_owned(), Verdict::Fails(vec![])),
    ];
    assert!(claims::page::failing_published(&claims, &verdicts).is_empty());
}

// ---------------------------------------------------------------------
// Second pass: a claim also judged at another claim's corners.
// ---------------------------------------------------------------------

fn unserved_outcome(challenges: &claims::ChallengesFile) -> (claims::Claim, claims::Outcome) {
    let claims = load_claims();
    let other = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-unserved-on-published-fleet")
        .unwrap()
        .clone();
    // Results that make every setting but the cables tie with the own case,
    // so the corners differ from the own case only in the cables.
    let mut one = |challenge: &str, index: usize| match (challenge, index) {
        ("cables", 0) => 17.0,
        ("cables", 3) => 1.8,
        _ => 6.0,
    };
    let mut corner = |_: bool, _: &[(String, usize)]| 99.0;
    let got = outcome(&other, None, challenges, 6.0, &mut one, &mut corner);
    (other, got)
}

#[test]
fn a_claim_also_judged_at_another_claims_corners_is_asked_for_exactly_those_cases() {
    let challenges = load_challenges();
    let (_, other) = unserved_outcome(&challenges);
    assert!(other.highest.ran && other.lowest.ran);
    let mut asked: Vec<Vec<(String, usize)>> = Vec::new();
    let mut ask = |_: bool, picks: &[(String, usize)]| {
        asked.push(picks.to_vec());
        40.0
    };
    let also = claims::also_corners(
        "ccc2050-unserved-on-published-fleet",
        &other,
        40.0,
        &mut ask,
    );
    assert_eq!(also.other, "ccc2050-unserved-on-published-fleet");
    // Only the picks that are not the own case are handed over.
    assert_eq!(
        asked,
        vec![
            vec![("cables".to_owned(), 0)],
            vec![("cables".to_owned(), 3)]
        ]
    );
    assert!(also.highest.ran && also.lowest.ran);
    assert_eq!((also.highest.value, also.lowest.value), (40.0, 40.0));
}

#[test]
fn a_corner_of_the_other_claim_that_is_the_own_case_is_not_run_for_this_claim_either() {
    let challenges = load_challenges();
    let claims = load_claims();
    let other = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-unserved-on-published-fleet")
        .unwrap();
    let mut one = |_: &str, _: usize| 6.0;
    let mut corner = |_: bool, _: &[(String, usize)]| panic!("run");
    let other = outcome(other, None, &challenges, 6.0, &mut one, &mut corner);
    let mut ask = |_: bool, _: &[(String, usize)]| panic!("run");
    let also = claims::also_corners("x", &other, 40.0, &mut ask);
    assert!(!also.highest.ran && !also.lowest.ran);
    assert_eq!(also.highest.value, 40.0);
}

#[test]
fn the_results_at_the_other_claims_corners_are_judged_with_the_rest() {
    let challenges = load_challenges();
    let claims = load_claims();
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-published-fleet-short")
        .unwrap();
    let (_, other) = unserved_outcome(&challenges);
    let mut one = |_: &str, _: usize| 40.0;
    let mut corner = |_: bool, _: &[(String, usize)]| panic!("run");
    let mut found = outcome(claim, None, &challenges, 40.0, &mut one, &mut corner);
    let mut ask = |_: bool, _: &[(String, usize)]| 37.0;
    found.also = Some(claims::also_corners(
        "ccc2050-unserved-on-published-fleet",
        &other,
        40.0,
        &mut ask,
    ));
    let labelled = found.labelled();
    assert!(
        labelled
            .iter()
            .any(|(label, v)| label.contains("ccc2050-unserved-on-published-fleet") && *v == 37.0),
        "{labelled:?}"
    );
    // The years-short claim is a central figure now: its cases are shown, and
    // none of them fails it.
    let verdict = claims::page::verdict_of(claim, &[found]);
    assert_eq!(verdict, Verdict::Central);
}

// ---------------------------------------------------------------------
// Second pass: the reasons for settings left unrun.
// ---------------------------------------------------------------------

#[test]
fn the_cycling_reason_is_the_design_records_rule_not_new_arithmetic() {
    let backup = slots("ccc2050-backup-no-shortfall", None, "store-rule");
    let Slot::NotRun(note) = backup[2] else {
        panic!("run")
    };
    assert!(
        note.reason.contains("ADR-6 amendment of 20 December 2026"),
        "{}",
        note.reason
    );
    assert!(
        note.reason.contains("no capacity figure is quoted"),
        "{}",
        note.reason
    );
    assert!(
        !note.reason.contains("new dispatch arithmetic"),
        "{}",
        note.reason
    );
}

#[test]
fn dynamic_containment_only_is_left_unrun_because_the_2019_holdings_contain_none() {
    let slots = slots("gb2050-largest-loss", None, "response-counted");
    let Slot::NotRun(note) = slots[1] else {
        panic!("run")
    };
    assert!(
        note.reason.contains("contain no Dynamic Containment"),
        "{}",
        note.reason
    );
    assert!(note.reason.contains("counts nothing"), "{}", note.reason);
    assert!(note.push.contains("only lower"), "{}", note.push);
}

#[test]
fn the_royal_society_lifted_wind_is_run_and_the_scaled_wind_is_not_and_says_why() {
    let slots = slots("rs-store-size", None, "wind-lift");
    assert_eq!(slots[0], Slot::Run);
    assert!(matches!(slots[1], Slot::NotRun(n) if n.reason.contains("name no yearly energy")));
    assert_eq!(slots[2], Slot::AsBuilt);
}

#[test]
fn the_largest_loss_claim_runs_the_new_damping_and_condition_settings() {
    let damping = slots("gb2050-largest-loss", None, "load-damping");
    assert_eq!(damping.len(), 5);
    assert_eq!(damping[4], Slot::Run);
    let condition = slots("gb2050-largest-loss", None, "system-condition");
    assert_eq!(condition, vec![Slot::AsBuilt, Slot::Run]);
}

// ---------------------------------------------------------------------
// The fourth review, settling pass 1.
// ---------------------------------------------------------------------

fn rows(claim_id: &str, measure: Option<&str>) -> Vec<String> {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims.claim.iter().find(|c| c.id == claim_id).unwrap();
    plan(claim, measure, &challenges)
        .into_iter()
        .map(|r| r.challenge)
        .collect()
}

#[test]
fn reserve_bears_only_on_the_measure_at_the_standard() {
    let none = rows("ccc2050-backup-exceeds-published", Some("no_shortfall"));
    assert!(!none.contains(&"reserve".to_owned()), "{none:?}");
    let standard = rows("ccc2050-backup-exceeds-published", Some("at_standard"));
    assert!(standard.contains(&"reserve".to_owned()), "{standard:?}");
    assert!(rows("ccc2050-backup-at-standard", None).contains(&"reserve".to_owned()));
}

fn not_run_note(
    claim_id: &str,
    measure: Option<&str>,
    challenge: &str,
    index: usize,
) -> claims::NotRun {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims.claim.iter().find(|c| c.id == claim_id).unwrap();
    let row = plan(claim, measure, &challenges)
        .into_iter()
        .find(|r| r.challenge == challenge)
        .unwrap();
    let Slot::NotRun(note) = row.settings[index].2 else {
        panic!("{claim_id} {challenge} {index} is run")
    };
    note
}

#[test]
fn a_setting_not_run_prints_the_fourth_reviews_figure_as_the_reviewers() {
    let cycling = not_run_note("ccc2050-backup-no-shortfall", None, "store-rule", 2);
    for figure in ["149", "211", "91"] {
        assert!(cycling.reviewers.contains(figure), "{}", cycling.reviewers);
    }
    let at_standard = not_run_note("ccc2050-backup-at-standard", None, "store-rule", 2);
    for figure in ["111", "174", "83"] {
        assert!(
            at_standard.reviewers.contains(figure),
            "{}",
            at_standard.reviewers
        );
    }
    let power = not_run_note("rs-store-size", None, "store-power", 1);
    for figure in ["43.1", "43.3", "43.8", "45.4"] {
        assert!(power.reviewers.contains(figure), "{}", power.reviewers);
    }
    let unit = not_run_note("rs-store-size", None, "store-unit", 1);
    assert!(unit.reviewers.contains("50.2"), "{}", unit.reviewers);
    let wires = not_run_note(
        "cp2030-wind-thrown-away-2024-wires",
        None,
        "electrolysis-2030",
        2,
    );
    assert!(wires.reviewers.contains("39.684"), "{}", wires.reviewers);
    for note in [cycling, at_standard, power, unit, wires] {
        assert!(
            note.reviewers.contains("fourth review"),
            "{}",
            note.reviewers
        );
        assert!(note.reviewers.contains("not ours"), "{}", note.reviewers);
    }
}

#[test]
fn the_stale_sentence_is_not_in_the_reason_for_store_power() {
    let power = not_run_note("rs-store-size", None, "store-power", 1);
    assert!(!power.push.contains("80 GW or 60 GW"), "{}", power.push);
    assert!(power.push.contains("fourth review"), "{}", power.push);
}

#[test]
fn a_combination_is_run_and_pinned_for_each_claim_it_names_and_judged_with_the_rest() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-no-shortfall")
        .unwrap();
    let mut cases: Vec<claims::Case> = Vec::new();
    let mut pinned: Vec<(String, f64)> = Vec::new();
    let outcomes = claims::run_claim(
        claim,
        &challenges,
        &mut |_, case| {
            cases.push(case.clone());
            100.0 - case.len() as f64
        },
        &mut |key, value| pinned.push((key.to_owned(), value)),
    );
    let key = "claims.ccc2050-backup-no-shortfall.combination.committee-low-corner-top-up";
    assert!(pinned.iter().any(|(k, _)| k == key), "{pinned:?}");
    let ran = cases
        .iter()
        .find(|c| c.get("store-rule") == Some(&1) && c.get("cables") == Some(&3) && c.len() == 4)
        .expect("the combination's own settings were run, nothing more");
    assert_eq!(ran.get("vehicle-charging"), Some(&1));
    assert_eq!(ran.get("heat-pump-performance"), Some(&1));
    let found = &outcomes[0].combinations;
    assert!(found.iter().any(|c| c.id == "committee-low-corner-top-up"));
    assert!(found.iter().any(|c| c.id == "committee-every-advantage"));
    assert!(!found.iter().any(|c| c.id.starts_with("clean-power")));
    let labels: Vec<String> = outcomes[0].labelled().into_iter().map(|(l, _)| l).collect();
    assert!(
        labels
            .iter()
            .any(|l| l.contains("committee-low-corner-top-up")),
        "{labels:?}"
    );
}

#[test]
fn a_combination_for_a_claim_with_two_measures_is_run_on_each_measure() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-exceeds-published")
        .unwrap();
    let mut pinned: Vec<String> = Vec::new();
    claims::run_claim(claim, &challenges, &mut |_, _| 100.0, &mut |key, _| {
        pinned.push(key.to_owned())
    });
    for measure in ["no_shortfall", "at_standard"] {
        let key = format!(
            "claims.ccc2050-backup-exceeds-published.{measure}.combination.committee-every-advantage"
        );
        assert!(pinned.contains(&key), "{key}");
    }
}

#[test]
fn a_combination_that_breaks_a_direction_fails_the_claim() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-exceeds-published")
        .unwrap();
    let outcomes = claims::run_claim(
        claim,
        &challenges,
        &mut |_, case| {
            if case.len() == 4 && case.get("store-rule") == Some(&1) {
                30.0
            } else {
                100.0
            }
        },
        &mut |_, _| {},
    );
    let Verdict::Fails(broken) = claims::page::verdict_of(claim, &outcomes) else {
        panic!("a result of 30 against above 38 passed")
    };
    assert!(
        broken
            .iter()
            .any(|b| b.contains("committee-low-corner-top-up")),
        "{broken:?}"
    );
}

#[test]
fn a_combination_a_central_claim_names_is_shown_and_never_fails_it() {
    let (claims, challenges) = (load_claims(), load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-no-shortfall")
        .unwrap();
    let outcomes = claims::run_claim(claim, &challenges, &mut |_, _| 1.0, &mut |_, _| {});
    assert_eq!(claims::page::verdict_of(claim, &outcomes), Verdict::Central);
}
