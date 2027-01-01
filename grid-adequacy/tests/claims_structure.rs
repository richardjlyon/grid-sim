//! The claims test, the structure tier (fast; no data needed). It reads
//! `claims/claims.toml` and `claims/challenges.toml` and refuses a list that
//! is not well formed, naming the claim (and the challenge where there is
//! one). Each refusal is shown against a deliberately broken copy held here,
//! never by breaking the real files.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "claims_common/mod.rs"]
mod claims;

use claims::{ChallengesFile, ClaimsFile, parse_challenges, parse_claims, refusals};

/// A small pair of lists that are well formed. Every broken copy below is
/// this one with one fault put in.
const GOOD_CLAIMS: &str = r#"
[[claim]]
id = "fleet-short"
system = "future"
status = "draft"
kind = "direction"
sentence = "The fleet is short."
measure = "years short"
holds_if = "equals 40"
pins = ["alpha.one"]
challenges = ["rule"]
[claim.not_challenged]
"cables" = "Not a cable question."

[[claim]]
id = "fleet-size"
system = "future"
status = "draft"
kind = "central"
sentence = "The fleet needs 12 GW in the central case, against the 8 GW it publishes, over forty weather years."
measure = "size"
pins = ["alpha"]
challenges = ["rule", "cables"]
[[claim.figure]]
text = "12 GW"
pin = "alpha.one"
[[claim.figure]]
text = "8 GW"
input = "claims/claims.toml"
[[claim.figure]]
text = "forty"
input = "claims/claims.toml"

[[claim]]
id = "fleet-size-open"
system = "future"
status = "draft"
kind = "central"
sentence = "The fleet size is on the page."
measure = "size"
pins = ["alpha.two"]
challenges = ["rule", "cables"]

[[claim]]
id = "ccc2050-backup-no-shortfall"
system = "future"
status = "draft"
kind = "central"
sentence = "The backup is 103 GW in the central case. An independent reviewer's run gave 149 GW."
measure = "size"
pins = ["alpha.one"]
challenges = ["rule", "cables", "store-rule"]
[[claim.figure]]
text = "103 GW"
pin = "alpha.one"
[[claim.figure]]
text = "149 GW"
reviewer = "store-rule.2"

[[claim]]
id = "past-year"
system = "record"
status = "draft"
kind = "record"
sentence = "The recorded year."
pins = ["alpha.one"]
"#;

const GOOD_CHALLENGES: &str = r#"
[[challenge]]
id = "rule"
systems = ["future"]
choice = "How it is run"
settings = ["a", "b"]
from = "review"
source = "the engine"
built = true

[[challenge]]
id = "cables"
systems = ["future"]
choice = "What the cables give"
settings = [0.0, 0.5]
from = "review"
source = "a file"
built = true

[[challenge]]
id = "store-rule"
systems = ["elsewhere"]
choice = "How stores are run"
settings = ["a", "b", "c"]
from = "review"
source = "the engine"
built = true

[[challenge]]
id = "damping"
systems = ["other"]
choice = "Damping"
settings = [0.0, 1.0]
from = "review"
source = "a file"
built = true
"#;

fn pins() -> Vec<String> {
    vec!["alpha.one".to_owned(), "alpha.two".to_owned()]
}

fn good() -> (ClaimsFile, ChallengesFile) {
    (parse_claims(GOOD_CLAIMS), parse_challenges(GOOD_CHALLENGES))
}

/// Break the good lists with `fault`, and return what the check says.
fn refused(fault: impl FnOnce(&mut ClaimsFile, &mut ChallengesFile)) -> Vec<String> {
    let (mut claims, mut challenges) = good();
    fault(&mut claims, &mut challenges);
    refusals(&claims, &challenges, &pins())
}

fn names(lines: &[String], words: &[&str]) -> bool {
    lines
        .iter()
        .any(|line| words.iter().all(|word| line.contains(word)))
}

#[test]
fn the_good_copy_is_not_refused() {
    let (claims, challenges) = good();
    assert_eq!(
        refusals(&claims, &challenges, &pins()),
        Vec::<String>::new()
    );
}

#[test]
fn a_claim_with_no_kind_is_refused() {
    let said = refused(|c, _| c.claim[0].kind = None);
    assert!(names(&said, &["fleet-short", "kind"]), "{said:?}");
}

#[test]
fn a_claim_with_no_pins_is_refused() {
    let said = refused(|c, _| c.claim[1].pins.clear());
    assert!(names(&said, &["fleet-size", "pins"]), "{said:?}");
}

#[test]
fn a_pin_prefix_that_matches_no_key_is_refused() {
    let said = refused(|c, _| c.claim[0].pins = vec!["alpha.one".into(), "beta.nothing".into()]);
    assert!(names(&said, &["fleet-short", "beta.nothing"]), "{said:?}");
}

#[test]
fn an_unknown_challenge_id_is_refused() {
    let said = refused(|c, _| c.claim[1].challenges.push("gravity".into()));
    assert!(names(&said, &["fleet-size", "gravity"]), "{said:?}");
    let said = refused(|c, _| {
        c.claim[0]
            .not_challenged
            .insert("tides".into(), "Not a tide question.".into());
    });
    assert!(names(&said, &["fleet-short", "tides"]), "{said:?}");
}

#[test]
fn a_challenge_the_claim_neither_names_nor_excuses_is_refused() {
    let said = refused(|c, _| c.claim[1].challenges = vec!["rule".into()]);
    assert!(names(&said, &["fleet-size", "cables"]), "{said:?}");
}

#[test]
fn a_challenge_of_another_system_need_not_be_named() {
    // `damping` is for the system "other": the good copy never mentions it.
    let (claims, challenges) = good();
    let said = refusals(&claims, &challenges, &pins());
    assert!(!names(&said, &["damping"]), "{said:?}");
}

#[test]
fn a_challenge_both_named_and_excused_is_refused() {
    let said = refused(|c, _| {
        c.claim[0]
            .not_challenged
            .insert("rule".into(), "A reason.".into());
    });
    assert!(names(&said, &["fleet-short", "rule"]), "{said:?}");
}

#[test]
fn an_excuse_with_no_reason_is_refused() {
    let said = refused(|c, _| {
        c.claim[0]
            .not_challenged
            .insert("cables".into(), "  ".into());
    });
    assert!(
        names(&said, &["fleet-short", "cables", "reason"]),
        "{said:?}"
    );
}

#[test]
fn a_claim_about_a_future_system_that_is_a_record_is_refused() {
    let said = refused(|c, _| c.claim[0].kind = Some("record".into()));
    assert!(names(&said, &["fleet-short", "record"]), "{said:?}");
}

#[test]
fn a_record_about_the_record_is_not_refused() {
    let (claims, challenges) = good();
    let said = refusals(&claims, &challenges, &pins());
    assert!(!names(&said, &["past-year"]), "{said:?}");
}

#[test]
fn a_claim_with_a_range_is_refused_whatever_its_kind() {
    let said = refused(|c, _| c.claim[1].range = Some(toml::Value::String("from the runs".into())));
    assert!(names(&said, &["fleet-size", "range"]), "{said:?}");
    let said = refused(|c, _| {
        c.claim[1].range = Some(toml::Value::Array(vec![
            toml::Value::Float(1.0),
            toml::Value::Float(2.0),
        ]));
    });
    assert!(names(&said, &["fleet-size", "range"]), "{said:?}");
    let said = refused(|c, _| c.claim[0].range = Some(toml::Value::String("from the runs".into())));
    assert!(names(&said, &["fleet-short", "range"]), "{said:?}");
}

#[test]
fn the_kind_range_no_longer_exists() {
    let said = refused(|c, _| c.claim[1].kind = Some("range".into()));
    assert!(
        names(&said, &["fleet-size", "range", "central"]),
        "{said:?}"
    );
}

#[test]
fn a_central_claim_with_a_pass_mark_is_refused() {
    let said = refused(|c, _| c.claim[1].holds_if = Some("above 5".into()));
    assert!(names(&said, &["fleet-size", "pass mark"]), "{said:?}");
}

#[test]
fn a_number_in_a_central_sentence_that_no_figure_names_is_refused() {
    let said = refused(|c, _| c.claim[1].sentence.push_str(" It costs 7 pounds."));
    assert!(names(&said, &["fleet-size", "7", "no figure"]), "{said:?}");
    let said = refused(|c, _| c.claim[1].sentence.push_str(" It has three parts."));
    assert!(
        names(&said, &["fleet-size", "three", "no figure"]),
        "{said:?}"
    );
    // A number with a comma or a decimal is one number.
    let said = refused(|c, _| {
        c.claim[1].sentence = "The fleet needs 1,800 MW, or 6.0 TWh.".into();
        c.claim[1].figure.clear();
    });
    assert!(names(&said, &["fleet-size", "1,800"]), "{said:?}");
    assert!(names(&said, &["fleet-size", "6.0"]), "{said:?}");
}

#[test]
fn a_figure_must_say_where_it_comes_from_once() {
    let said = refused(|c, _| c.claim[1].figure[0].pin = None);
    assert!(names(&said, &["fleet-size", "12 GW", "source"]), "{said:?}");
    let said = refused(|c, _| c.claim[1].figure[0].input = Some("claims/claims.toml".into()));
    assert!(names(&said, &["fleet-size", "12 GW", "source"]), "{said:?}");
}

#[test]
fn a_figure_whose_text_is_not_in_the_sentence_is_refused() {
    let said = refused(|c, _| c.claim[1].figure[0].text = "13 GW".into());
    assert!(
        names(&said, &["fleet-size", "13 GW", "not in the sentence"]),
        "{said:?}"
    );
}

#[test]
fn a_figure_pin_that_is_not_a_key_and_an_input_that_is_not_a_file_are_refused() {
    let said = refused(|c, _| c.claim[1].figure[0].pin = Some("alpha.nothing".into()));
    assert!(names(&said, &["fleet-size", "alpha.nothing"]), "{said:?}");
    let said = refused(|c, _| c.claim[1].figure[1].input = Some("nowhere/file.toml".into()));
    assert!(
        names(&said, &["fleet-size", "nowhere/file.toml"]),
        "{said:?}"
    );
}

#[test]
fn a_central_sentence_may_not_carry_a_bound() {
    for words in [
        "It is between 1 and 2 GW.",
        "It is at least 9 GW.",
        "It is at most 9 GW.",
        "Across every case run it holds.",
        "The range is wide.",
    ] {
        let said = refused(|c, _| {
            c.claim[1].sentence.push(' ');
            c.claim[1].sentence.push_str(words);
            c.claim[1].figure.clear();
            c.claim[1]
                .figure
                .push(claims::Figure::input("12 GW", "claims/claims.toml"));
            c.claim[1]
                .figure
                .push(claims::Figure::input("8 GW", "claims/claims.toml"));
            c.claim[1]
                .figure
                .push(claims::Figure::input("forty", "claims/claims.toml"));
            c.claim[1]
                .figure
                .push(claims::Figure::input("1", "claims/claims.toml"));
            c.claim[1]
                .figure
                .push(claims::Figure::input("2", "claims/claims.toml"));
            c.claim[1]
                .figure
                .push(claims::Figure::input("9", "claims/claims.toml"));
        });
        assert!(names(&said, &["fleet-size", "bound"]), "{words}: {said:?}");
    }
}

#[test]
fn the_word_between_is_a_bound_only_before_a_number() {
    let said = refused(|c, _| {
        c.claim[1]
            .sentence
            .push_str(" The loss is shared between filling and emptying.");
    });
    assert!(!names(&said, &["fleet-size"]), "{said:?}");
}

#[test]
fn a_reviewers_figure_must_sit_in_a_sentence_that_says_it_is_a_reviewers() {
    let said = refused(|c, _| {
        c.claim[3].sentence = "The backup is 103 GW in the central case. A run gave 149 GW.".into();
    });
    assert!(
        names(
            &said,
            &["ccc2050-backup-no-shortfall", "149 GW", "reviewer"]
        ),
        "{said:?}"
    );
}

#[test]
fn a_reviewers_figure_must_be_one_the_lists_record() {
    let said = refused(|c, _| c.claim[3].figure[1].reviewer = Some("rule.1".into()));
    assert!(
        names(&said, &["ccc2050-backup-no-shortfall", "149 GW", "record"]),
        "{said:?}"
    );
    let said = refused(|c, _| c.claim[3].figure[1].text = "150 GW".into());
    assert!(names(&said, &["ccc2050-backup-no-shortfall"]), "{said:?}");
}

#[test]
fn a_direction_with_no_holds_if_is_refused() {
    let said = refused(|c, _| c.claim[0].holds_if = None);
    assert!(names(&said, &["fleet-short", "holds_if"]), "{said:?}");
}

#[test]
fn a_status_that_is_neither_draft_nor_published_is_refused() {
    let said = refused(|c, _| c.claim[0].status = "maybe".into());
    assert!(names(&said, &["fleet-short", "status"]), "{said:?}");
}

/// The real lists, against the real pins.
#[test]
fn the_committed_lists_are_well_formed() {
    let said = refusals(
        &claims::load_claims(),
        &claims::load_challenges(),
        &claims::pin_keys(),
    );
    assert!(said.is_empty(), "{said:#?}");
}

#[test]
fn a_direction_whose_holds_if_cannot_be_read_is_refused() {
    let said = refused(|c, _| c.claim[0].holds_if = Some("is rather large".into()));
    assert!(names(&said, &["fleet-short", "holds_if"]), "{said:?}");
}

// ---------------------------------------------------------------------
// The own case is carried by the lists (second pass).
// ---------------------------------------------------------------------

const OWN_CASE_CLAIMS: &str = r#"
[[claim]]
id = "store"
system = "future"
status = "draft"
kind = "central"
sentence = "The store is sized."
pins = ["alpha.one"]
challenges = ["lift", "trade", "plain"]
[claim.own_case]
"lift" = 2

[[claim]]
id = "years"
system = "future"
status = "draft"
kind = "direction"
holds_if = "equals 40"
also_judged_at_corners_of = "store"
pins = ["alpha.one"]
challenges = ["lift", "trade", "plain"]
"#;

const OWN_CASE_CHALLENGES: &str = r#"
[[challenge]]
id = "lift"
systems = ["future"]
settings = ["lifted (as built)", "scaled", "not lifted"]
built = true

[[challenge]]
id = "trade"
systems = ["future"]
settings = ["export", "frozen", "none"]
published_case = 0
built = true

[[challenge]]
id = "plain"
systems = ["future"]
settings = ["a", "b (as built)"]
built = true
"#;

#[test]
fn the_claims_own_case_beats_the_published_case_which_beats_the_as_built_mark() {
    let claims = parse_claims(OWN_CASE_CLAIMS);
    let challenges = parse_challenges(OWN_CASE_CHALLENGES);
    let own = |claim: usize, id: &str| {
        let challenge = challenges.challenge.iter().find(|c| c.id == id).unwrap();
        claims::own_index(&claims.claim[claim], challenge)
    };
    assert_eq!(own(0, "lift"), Some(2), "the claim's own_case");
    assert_eq!(own(1, "lift"), Some(0), "the (as built) mark");
    assert_eq!(own(0, "trade"), Some(0), "the published_case");
    assert_eq!(own(0, "plain"), Some(1), "the (as built) mark");
    assert_eq!(
        claims.claim[1].also_judged_at_corners_of.as_deref(),
        Some("store")
    );
}

#[test]
fn an_own_case_or_published_case_outside_the_settings_is_refused() {
    let said = refused(|c, ch| {
        c.claim[1].own_case.insert("cables".into(), 9);
        ch.challenge[0].published_case = Some(7);
    });
    assert!(
        names(&said, &["fleet-size", "own_case", "cables"]),
        "{said:?}"
    );
    assert!(names(&said, &["rule", "published_case"]), "{said:?}");
}

#[test]
fn a_claim_also_judged_at_another_claims_corners_must_name_a_claim_of_its_system_with_the_same_challenges()
 {
    let said = refused(|c, _| c.claim[0].also_judged_at_corners_of = Some("nothing".into()));
    assert!(names(&said, &["fleet-short", "nothing"]), "{said:?}");
    let said = refused(|c, _| c.claim[0].also_judged_at_corners_of = Some("past-year".into()));
    assert!(
        names(&said, &["fleet-short", "past-year", "system"]),
        "{said:?}"
    );
    let said = refused(|c, _| c.claim[0].also_judged_at_corners_of = Some("fleet-size".into()));
    assert!(
        names(&said, &["fleet-short", "fleet-size", "challenges"]),
        "{said:?}"
    );
    let said = refused(|c, _| {
        c.claim[0].challenges = vec!["rule".into(), "cables".into()];
        c.claim[0].not_challenged.clear();
        c.claim[0].also_judged_at_corners_of = Some("fleet-size".into());
    });
    assert!(!names(&said, &["fleet-short", "fleet-size"]), "{said:?}");
}

// ---------------------------------------------------------------------
// The fourth review: combinations a reviewer found, and settings refused.
// ---------------------------------------------------------------------

use claims::{Combination, Refused};

fn combination(claims: &[&str], settings: &[(&str, usize)]) -> Combination {
    Combination {
        id: "found".to_owned(),
        claims: claims.iter().map(|c| (*c).to_owned()).collect(),
        settings: settings
            .iter()
            .map(|(n, i)| ((*n).to_owned(), *i))
            .collect(),
        from: "a review".to_owned(),
        source: "a case a reviewer ran".to_owned(),
    }
}

#[test]
fn a_combination_of_listed_settings_for_a_claim_that_names_them_is_not_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["fleet-size"], &[("rule", 1), ("cables", 1)]));
    });
    assert!(said.is_empty(), "{said:?}");
}

#[test]
fn a_combination_for_a_claim_that_is_not_on_the_list_is_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["nothing"], &[("rule", 1)]))
    });
    assert!(
        names(&said, &["found", "nothing", "not a claim"]),
        "{said:?}"
    );
}

#[test]
fn a_combination_with_a_challenge_that_is_not_on_the_list_is_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["fleet-size"], &[("gone", 1)]))
    });
    assert!(
        names(&said, &["found", "gone", "not in the challenges file"]),
        "{said:?}"
    );
}

#[test]
fn a_combination_with_a_setting_outside_the_challenges_settings_is_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["fleet-size"], &[("rule", 7)]))
    });
    assert!(names(&said, &["found", "rule", "outside"]), "{said:?}");
}

#[test]
fn a_combination_for_a_claim_that_does_not_name_the_challenge_is_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["fleet-short"], &[("cables", 1)]))
    });
    assert!(
        names(&said, &["found", "fleet-short", "cables", "does not name"]),
        "{said:?}"
    );
}

#[test]
fn a_combination_with_no_claim_or_no_source_is_refused() {
    let said = refused(|_, ch| ch.combination.push(combination(&[], &[("rule", 1)])));
    assert!(names(&said, &["found", "no claim"]), "{said:?}");
    let said = refused(|_, ch| {
        let mut c = combination(&["fleet-size"], &[("rule", 1)]);
        c.source.clear();
        ch.combination.push(c);
    });
    assert!(names(&said, &["found", "source"]), "{said:?}");
}

#[test]
fn two_combinations_with_one_id_are_refused() {
    let said = refused(|_, ch| {
        ch.combination
            .push(combination(&["fleet-size"], &[("rule", 1)]));
        ch.combination
            .push(combination(&["fleet-size"], &[("rule", 0)]));
    });
    assert!(names(&said, &["found", "twice"]), "{said:?}");
}

#[test]
fn a_refused_setting_with_no_reason_or_an_unknown_challenge_is_refused() {
    let said = refused(|_, ch| {
        ch.refused.push(Refused {
            challenge: "rule".to_owned(),
            setting: "z".to_owned(),
            from: "a review".to_owned(),
            reason: " ".to_owned(),
        })
    });
    assert!(names(&said, &["rule", "refused", "no reason"]), "{said:?}");
    let said = refused(|_, ch| {
        ch.refused.push(Refused {
            challenge: "gone".to_owned(),
            setting: "z".to_owned(),
            from: "a review".to_owned(),
            reason: "no source".to_owned(),
        })
    });
    assert!(
        names(&said, &["gone", "refused", "not in the challenges file"]),
        "{said:?}"
    );
}
