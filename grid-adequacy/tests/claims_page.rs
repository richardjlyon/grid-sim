//! `docs/11-claims.md` is made from the two lists and the pins, and a test
//! holds it in step (mark 7). The suite also fails if a claim whose status
//! is "published" fails; a "draft" claim that fails is shown as failing on
//! the page and does not fail the suite.
//!
//! Regenerate the page after the pins change:
//! `cargo test --release -p grid-adequacy --test claims_page -- --ignored regenerate_claims_page`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "common/pins.rs"]
mod pins;

#[path = "claims_common/mod.rs"]
mod claims;

use claims::page::{failing_published, read_outcomes, render, verdict_of};

const PAGE: &str = "docs/11-claims.md";

fn made() -> String {
    render(&claims::load_claims(), &claims::load_challenges(), &|key| {
        pins::value(key)
    })
}

#[test]
fn the_page_is_made_from_the_files_and_the_pins_and_is_in_step() {
    let on_disk = std::fs::read_to_string(claims::root().join(PAGE))
        .unwrap_or_else(|_| panic!("{PAGE} is missing: regenerate it (see the top of this file)"));
    assert!(
        made() == on_disk,
        "{PAGE} is out of step with claims/claims.toml, claims/challenges.toml and the pins: \
         regenerate it (see the top of this file)"
    );
}

#[test]
#[ignore = "writes docs/11-claims.md: the regenerator"]
fn regenerate_claims_page() {
    std::fs::write(claims::root().join(PAGE), made()).unwrap();
}

#[test]
fn every_claim_and_every_setting_that_was_run_is_on_the_page() {
    let (claims_file, challenges) = (claims::load_claims(), claims::load_challenges());
    let page = made();
    for claim in &claims_file.claim {
        assert!(
            page.contains(&format!("## {}\n", claim.id)),
            "{} is not on the page",
            claim.id
        );
        assert!(
            page.contains(&claim.sentence),
            "{}'s sentence is not on the page",
            claim.id
        );
        for found in read_outcomes(claim, &claims_file, &challenges, &|key| pins::value(key)) {
            for row in &found.rows {
                for setting in &row.settings {
                    assert!(
                        page.contains(&setting.label),
                        "{}: {} = {} is not on the page",
                        claim.id,
                        row.challenge,
                        setting.label
                    );
                }
            }
        }
    }
}

#[test]
fn the_page_says_what_it_is_what_is_not_run_and_counts_the_claims() {
    let page = made();
    for needle in [
        "## What this page is",
        "no combinations beyond the two corners",
        "**Count.**",
        "Directions:",
        "Central figures:",
        "Recorded figures:",
        "store-power",
    ] {
        assert!(page.contains(needle), "the page lacks {needle:?}");
    }
}

#[test]
fn the_page_has_no_em_dash() {
    assert!(!made().contains('\u{2014}'));
}

/// The rule that makes the suite fail: no claim marked published fails.
#[test]
fn no_published_claim_fails() {
    let (claims_file, challenges) = (claims::load_claims(), claims::load_challenges());
    let verdicts: Vec<(String, claims::Verdict)> = claims_file
        .claim
        .iter()
        .map(|c| {
            let found = read_outcomes(c, &claims_file, &challenges, &|key| pins::value(key));
            (c.id.clone(), verdict_of(c, &found))
        })
        .collect();
    let failing = failing_published(&claims_file, &verdicts);
    assert!(
        failing.is_empty(),
        "published claims that fail: {failing:?}"
    );
}

// ---------------------------------------------------------------------
// Second pass: what the page says plainly. These read no pins: a made-up
// reader stands in, so they hold whatever the runs gave.
// ---------------------------------------------------------------------

/// Every result 6.0, except the cables at 0.0 (17) and at 0.8063 (1.8).
fn made_up(key: &str) -> f64 {
    if key.contains(".cables.0") {
        17.0
    } else if key.contains(".cables.3") {
        1.8
    } else if key.contains(".store-efficiency.0") {
        7.0
    } else if key.contains(".store-efficiency.2") {
        5.0
    } else {
        6.0
    }
}

fn section<'a>(page: &'a str, claim: &str) -> &'a str {
    let start = page.find(&format!("\n## {claim}\n")).unwrap();
    let rest = &page[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    &rest[..end]
}

fn made_from_nothing() -> String {
    render(&claims::load_claims(), &claims::load_challenges(), &made_up)
}

#[test]
fn a_corner_with_every_setting_as_built_is_said_to_be_the_own_case_and_not_printed_as_a_run() {
    let page = made_from_nothing();
    let peak = section(&page, "ccc2050-record-peak");
    assert!(
        peak.contains(
            "every setting is as built, so this is the central case and nothing further was run"
        ),
        "{peak}"
    );
    let rs = section(&page, "rs-store-size");
    assert!(
        !rs.contains("Highest corner: every setting is as built"),
        "the rs corners are runs"
    );
}

#[test]
fn the_years_short_claim_shows_the_corners_of_the_energy_claim_it_is_also_judged_at() {
    let page = made_from_nothing();
    let years = section(&page, "ccc2050-published-fleet-short");
    assert!(
        years.contains("Also judged at the corners of ccc2050-unserved-on-published-fleet"),
        "{years}"
    );
    assert!(years.contains("cables = 0.0"), "{years}");
    assert!(years.contains("cables = 0.8063"), "{years}");
}

#[test]
fn the_vehicle_row_for_1_0_carries_the_challenges_own_words_on_the_committee_claims_that_use_flexibility()
 {
    let page = made_from_nothing();
    let words = "the 1.0 setting can therefore count some of the same flexibility twice";
    for id in [
        "ccc2050-backup-exceeds-published",
        "ccc2050-backup-no-shortfall",
        "ccc2050-backup-at-standard",
        "ccc2050-unserved-on-published-fleet",
        "ccc2050-published-fleet-short",
    ] {
        let text = section(&page, id);
        let row = text
            .lines()
            .find(|l| l.starts_with("| vehicle-charging |") && l.contains(": 1.0"))
            .unwrap_or_else(|| panic!("{id}: no 1.0 row"));
        assert!(row.contains(words), "{id}: {row}");
        assert!(
            row.contains("favours the pathway") || row.contains("favours"),
            "{id}: {row}"
        );
    }
    // The peak is worked with no flexibility, so nothing is counted twice there.
    assert!(!section(&page, "ccc2050-record-peak").contains(words));
}

#[test]
fn the_royal_society_row_on_lifted_wind_is_printed_as_a_stand_in_in_the_challenges_words() {
    let page = made_from_nothing();
    let rs = section(&page, "rs-store-size");
    let row = rs
        .lines()
        .find(|l| l.starts_with("| wind-lift |") && l.contains("wind speed lifted"))
        .unwrap();
    assert!(row.contains("as a stand-in, on the same turbines"), "{row}");
    assert!(!row.contains("not run"), "{row}");
    assert!(
        rs.contains("name no yearly energy"),
        "scaled wind says why it was not run"
    );
}

#[test]
fn the_page_opens_with_what_zone_order_was_and_was_not_run_under() {
    let page = made_from_nothing();
    for needle in [
        "Zone order is run only under the joint rule",
        "order-free by construction",
        "refused flows",
        "docs/10-limits.md",
    ] {
        assert!(page.contains(needle), "the page lacks {needle:?}");
    }
}

// ---------------------------------------------------------------------
// The fourth review, settling pass 1.
// ---------------------------------------------------------------------

#[test]
fn the_page_opens_with_what_is_run_one_at_a_time_two_corners_and_the_named_combinations() {
    let page = made_from_nothing();
    assert!(
        page.contains(
            "no combinations beyond the two corners and the named combinations a reviewer found"
        ),
        "the opening does not say what is run"
    );
}

#[test]
fn each_combination_is_shown_under_its_own_heading_for_each_claim_it_names() {
    let page = made_from_nothing();
    let low = section(&page, "ccc2050-backup-no-shortfall");
    assert!(low.contains("### Combinations a reviewer found"), "{low}");
    assert!(low.contains("committee-low-corner-top-up"), "{low}");
    let share = section(&page, "cp2030-planned-wires-recover-part");
    assert!(share.contains("clean-power-share-lowest"), "{share}");
    assert!(share.contains("clean-power-share-highest"), "{share}");
    assert!(share.contains("fourth review, section 3.7"), "{share}");
    // A claim no combination names has no such heading.
    let record = section(&page, "ccc2050-record-peak");
    assert!(
        !record.contains("Combinations a reviewer found"),
        "{record}"
    );
}

#[test]
fn a_setting_not_run_by_us_prints_the_reviewers_figure_labelled_as_the_fourth_reviews() {
    let page = made_from_nothing();
    let rs = section(&page, "rs-store-size");
    assert!(
        rs.contains("The fourth review's figures, the reviewer's and not ours"),
        "{rs}"
    );
    assert!(rs.contains("50.2"), "{rs}");
    assert!(rs.contains("45.4"), "{rs}");
    assert!(!rs.contains("80 GW or 60 GW"), "{rs}");
    let backup = section(&page, "ccc2050-backup-no-shortfall");
    assert!(
        backup.contains("The fourth review's figures, the reviewer's and not ours"),
        "{backup}"
    );
    assert!(backup.contains("211"), "{backup}");
}

#[test]
fn the_page_lists_the_settings_refused_with_their_reasons() {
    let page = made_from_nothing();
    let at = page
        .find("## Settings listed as refused")
        .expect("a refused section");
    let refused = &page[at..];
    assert!(refused.contains("0.918"), "{refused}");
    assert!(
        refused.contains("no source for it is in the repository"),
        "{refused}"
    );
}

#[test]
fn the_page_says_how_the_royal_society_supply_settings_were_made() {
    let page = made_from_nothing();
    let rs = section(&page, "rs-store-size");
    assert!(rs.contains("supply-over-demand"), "{rs}");
    assert!(rs.contains("2.1"), "{rs}");
}

// ---------------------------------------------------------------------
// The claims reshaped (21 December 2026): direction, central figure, record.
// ---------------------------------------------------------------------

const CENTRAL_IDS: [&str; 11] = [
    "ccc2050-published-fleet-short",
    "ccc2050-backup-no-shortfall",
    "ccc2050-backup-at-standard",
    "ccc2050-unserved-on-published-fleet",
    "ccc2050-record-peak",
    "cp2030-wind-thrown-away-2024-wires",
    "cp2030-wind-thrown-away-planned-wires",
    "cp2030-wind-thrown-away-no-internal-limits",
    "cp2030-planned-wires-recover-part",
    "rs-store-size",
    "gb2050-largest-loss",
];

#[test]
fn no_claim_is_a_range_and_eleven_are_central_figures_published() {
    let file = claims::load_claims();
    assert!(file.claim.iter().all(|c| c.range.is_none()));
    for id in CENTRAL_IDS {
        let c = file.claim.iter().find(|c| c.id == id).unwrap();
        assert_eq!(c.kind.as_deref(), Some("central"), "{id}");
        // Published on Richard's yes to the wording (21 December 2026).
        assert_eq!(c.status, "published", "{id}");
        assert!(c.holds_if.is_none(), "{id}");
    }
    let direction = file
        .claim
        .iter()
        .find(|c| c.id == "ccc2050-backup-exceeds-published")
        .unwrap();
    assert_eq!(direction.kind.as_deref(), Some("direction"));
    assert_eq!(direction.status, "published");
    let record = file
        .claim
        .iter()
        .find(|c| c.id == "gb2024-emissions")
        .unwrap();
    assert_eq!(record.kind.as_deref(), Some("record"));
    assert_eq!(record.status, "published");
}

#[test]
fn every_figure_a_central_sentence_prints_is_its_pin_rounded_to_the_digits_printed() {
    let said = claims::figure_faults(&claims::load_claims(), &|key| pins::value(key));
    assert!(said.is_empty(), "{said:#?}");
}

#[test]
fn a_central_claim_shows_the_central_figure_what_moves_it_and_the_cases_run_not_bounds() {
    let page = made_from_nothing();
    for id in CENTRAL_IDS {
        let text = section(&page, id);
        assert!(text.contains("Central figure: **"), "{id}");
        assert!(text.contains("### What moves it"), "{id}");
        assert!(
            text.contains("| Challenge | What was set | Result | Change from the central figure |"),
            "{id}"
        );
        assert!(!text.contains("Holds or covers"), "{id}");
        assert!(!text.contains("Own case:"), "{id}");
        assert!(
            !text.contains("Verdict: passes") && !text.contains("Verdict: fails"),
            "{id}"
        );
        assert!(text.contains("Highest case run"), "{id}");
        assert!(text.contains("Lowest case run"), "{id}");
        assert!(
            text.contains("These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them."),
            "{id}"
        );
    }
}

#[test]
fn the_change_from_the_central_figure_is_signed_in_the_same_unit() {
    let page = made_from_nothing();
    let rs = section(&page, "rs-store-size");
    let up = rs
        .lines()
        .find(|l| l.starts_with("| store-efficiency |") && l.contains("| 7 |"))
        .unwrap_or_else(|| panic!("{rs}"));
    assert!(up.ends_with("| +1 |"), "{up}");
    let down = rs
        .lines()
        .find(|l| l.starts_with("| store-efficiency |") && l.contains("| 5 |"))
        .unwrap();
    assert!(down.ends_with("| -1 |"), "{down}");
    let same = rs
        .lines()
        .find(|l| l.contains("(the central case)") || l.contains("(as built, the central case)"))
        .unwrap();
    assert!(same.ends_with("| 0 |"), "{same}");
}

#[test]
fn the_direction_keeps_its_pass_or_fail_layout_and_the_record_its_own() {
    let page = made_from_nothing();
    let d = section(&page, "ccc2050-backup-exceeds-published");
    assert!(d.contains("Holds or covers"), "{d}");
    assert!(d.contains("Own case:"), "{d}");
    assert!(d.contains("Highest corner"), "{d}");
    assert!(!d.contains("What moves it"), "{d}");
    let r = section(&page, "gb2024-emissions");
    assert!(r.contains("A figure about the recorded past"), "{r}");
}

#[test]
fn the_table_at_a_glance_has_kind_central_figure_lowest_highest_and_standing() {
    let page = made();
    assert!(page.contains(
        "| Claim | Kind | Central figure | Lowest case run | Highest case run | Standing |"
    ));
    let row = |id: &str| {
        page.lines()
            .find(|l| l.starts_with(&format!("| {id} |")))
            .unwrap_or_else(|| panic!("no row for {id}"))
            .to_owned()
    };
    assert!(row("ccc2050-backup-exceeds-published").ends_with("| holds in every case run |"));
    assert!(row("rs-store-size").ends_with("| central figure, no pass mark |"));
    assert!(row("gb2024-emissions").ends_with("| recorded figure |"));
}

#[test]
fn the_opening_names_four_reviews_three_kinds_and_why_there_are_no_ranges() {
    let page = made_from_nothing();
    for needle in [
        "the four hostile reviews",
        "A **direction**",
        "A **central figure**",
        "A **recorded figure**",
        "There are no ranges.",
        "broken by the next choice",
    ] {
        assert!(page.contains(needle), "the page lacks {needle:?}");
    }
    for gone in [
        "three hostile reviews",
        "A range with bounds",
        "from the runs",
        "bounds from the runs",
    ] {
        assert!(!page.contains(gone), "the page still says {gone:?}");
    }
}

#[test]
fn a_central_claims_sentence_is_on_the_page_with_its_figures_and_their_sources() {
    let page = made();
    let text = section(&page, "ccc2050-backup-no-shortfall");
    assert!(
        text.contains("Figures in the sentence, and where each comes from:"),
        "{text}"
    );
    assert!(text.contains("- 149 GW: the reviewer's"), "{text}");
    assert!(
        text.contains("- 103 GW: ours, pin `claims.ccc2050-backup-no-shortfall.own_case`"),
        "{text}"
    );
}
