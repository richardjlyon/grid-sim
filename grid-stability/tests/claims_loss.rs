//! The claims test, the largest loss the 2050 grid survives on the response
//! services bought in 2019: the claim `gb2050-largest-loss`, its own case,
//! each of the four stability challenges one at a time, and both corners,
//! pinned under `claims.` (marks 3, 4 and 6 of
//! `docs/notes/publication-gate-results.md`, "The claims test").
//!
//! Each setting is a change to the pathway's assumptions held in memory;
//! no reference file is edited.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../grid-adequacy/tests/common/pins.rs"]
mod pins;

#[path = "../../grid-adequacy/tests/claims_common/mod.rs"]
mod claims;

use claims::Case;

mod loss {
    use grid_core::units::{Damping, Frequency, Rocof};
    use grid_stability::{PathwaySpec, run_pathway};

    use super::Case;
    use super::claims::root;

    /// Load damping, % of demand per Hz, by setting: "0 %/Hz", "0.97 %/Hz",
    /// "1.836 %/Hz (as built)", "2.18 %/Hz", "2.5 %/Hz".
    const DAMPING: [f64; 5] = [0.0, 0.97, 1.836, 2.18, 2.5];
    /// The condition tested, by setting: "the lowest-inertia hours of the year
    /// (as built)", "the average hour".
    const CONDITION: [&str; 2] = ["min", "mean"];
    /// The frequency to stay above, Hz: "48.8 Hz (first stage of load
    /// shedding, as built)", "49.2 Hz (the standard for an infrequent loss,
    /// 1,800 MW)", "49.5 Hz (the standard for a normal loss, 1,320 MW)". A
    /// test in `claims_fourth_review.rs` holds each label against the
    /// reference file.
    const FLOOR_HZ: [f64; 3] = [48.8, 49.2, 49.5];
    /// The fastest fall allowed, Hz/s: "1.0 Hz/s (relay setting, as built)",
    /// "0.5 Hz/s (design limit)".
    const RATE_HZ_S: [f64; 2] = [1.0, 0.5];

    /// The largest single loss of infeed the 2050 grid rides through at its
    /// chosen hours (the lowest-inertia ones as built), on 2019's response
    /// holdings, MW.
    pub fn largest_mw(case: &Case) -> f64 {
        let mut spec = PathwaySpec::load(&root().join("data/reference/fes-pathway.toml")).unwrap();
        let at = |challenge: &str| {
            case.get(challenge)
                .copied()
                .unwrap_or_else(|| super::claims::own_for_system("stability", challenge).unwrap())
        };
        let assumptions = &mut spec.assumptions;
        assumptions.load_damping =
            Damping::percent_of_demand_per_hertz(DAMPING[at("load-damping")]);
        assumptions.survival_floor = Frequency::hertz(FLOOR_HZ[at("frequency-floor")]);
        assumptions.rocof_limit = Rocof::hertz_per_second(RATE_HZ_S[at("rate-limit")]);
        assert_eq!(
            at("response-counted"),
            0,
            "the 2019 holdings have one way to be counted"
        );
        let condition = CONDITION[at("system-condition")];
        let points = run_pathway(&spec).unwrap();
        let point = points
            .iter()
            .find(|p| p.year == 2050 && p.condition == condition)
            .unwrap();
        point.survivable.largest_survivable_loss.as_gigawatts() * 1000.0
    }
}

/// The central case is judged at 49.2 Hz, the floor the standard sets for a
/// loss of 1,800 MW (Richard, 21 December 2026). It is the run the pathway
/// already pins at that floor, 1,296.997 MW.
#[test]
fn the_central_case_of_the_largest_loss_claim_is_the_pinned_figure_at_49_2_hz() {
    let got = loss::largest_mw(&Case::new());
    let pinned = pins::value("q8.2019-holdings.2050.min.loss_at_49_2_hz_mw");
    assert!((got - pinned).abs() < 1e-6, "{got} against {pinned}");
    assert!((got - 1296.997).abs() < 5e-4, "{got}");
}

/// The 48.8 Hz setting is now a one-at-a-time case from the central case, and
/// it is the pathway's headline pin: 1,620 MW.
#[test]
fn the_48_8_hz_floor_is_the_pinned_headline_figure() {
    let mut case = Case::new();
    case.insert("frequency-floor".to_owned(), 0);
    let (got, pinned) = (
        loss::largest_mw(&case),
        pins::value("q8.2019-holdings.2050.min.largest_loss_mw"),
    );
    assert!((got - pinned).abs() < 1e-6, "{got} against {pinned}");
}

/// The claim says its central case is the 49.2 Hz floor.
#[test]
fn the_claim_names_the_49_2_hz_floor_as_its_central_case() {
    let (claims, challenges) = (claims::load_claims(), claims::load_challenges());
    let claim = claims
        .claim
        .iter()
        .find(|c| c.id == "gb2050-largest-loss")
        .unwrap();
    let floor = challenges
        .challenge
        .iter()
        .find(|c| c.id == "frequency-floor")
        .unwrap();
    let index = claims::own_index(claim, floor).unwrap();
    assert!(claims::setting_label(&floor.settings[index]).starts_with("49.2 Hz"));
}

#[test]
fn the_largest_loss_claim_is_run_against_its_challenges_and_pinned() {
    let (claims, challenges) = (claims::load_claims(), claims::load_challenges());
    for claim in claims.claim.iter().filter(|c| c.system == "stability") {
        let outcomes = claims::run_claim(
            claim,
            &challenges,
            &mut |_, case| loss::largest_mw(case),
            &mut |key, value| pins::num(key, value, 1e-6),
        );
        for outcome in &outcomes {
            println!(
                "CLAIM {}: own {}, highest corner {}, lowest corner {}",
                claim.id, outcome.own, outcome.highest.value, outcome.lowest.value
            );
        }
    }
}

/// The damping, floor and condition cases the pathway already pins are the
/// same cases the claims runs make (marks 6): 2.5 %/Hz is the top of the
/// range the pathway pins as `loss_at_high_damping_mw`, and "mean" is its
/// other condition. The pathway's own pins are at 48.8 Hz, and the claim's
/// central case is now 49.2 Hz, so those cases name the 48.8 Hz floor.
#[test]
fn the_new_damping_and_condition_cases_are_cases_the_pathway_already_pins() {
    let case = |settings: &[(&str, usize)]| -> Case {
        settings
            .iter()
            .map(|(n, i)| ((*n).to_owned(), *i))
            .collect()
    };
    for (label, settings, key) in [
        (
            "2.5 %/Hz, lowest-inertia hours, at 48.8 Hz",
            case(&[("load-damping", 4), ("frequency-floor", 0)]),
            "q8.2019-holdings.2050.min.loss_at_high_damping_mw",
        ),
        (
            "the average hour, at 48.8 Hz",
            case(&[("system-condition", 1), ("frequency-floor", 0)]),
            "q8.2019-holdings.2050.mean.largest_loss_mw",
        ),
        (
            "2.5 %/Hz, the average hour, at 48.8 Hz",
            case(&[
                ("load-damping", 4),
                ("system-condition", 1),
                ("frequency-floor", 0),
            ]),
            "q8.2019-holdings.2050.mean.loss_at_high_damping_mw",
        ),
        (
            "49.2 Hz, the average hour",
            case(&[("frequency-floor", 1), ("system-condition", 1)]),
            "q8.2019-holdings.2050.mean.loss_at_49_2_hz_mw",
        ),
    ] {
        let (got, pinned) = (loss::largest_mw(&settings), pins::value(key));
        assert!(
            (got - pinned).abs() < 1e-6,
            "{label}: {got} against {pinned}"
        );
    }
}

#[test]
fn the_pathways_high_damping_is_the_top_setting_of_the_list() {
    let challenges = claims::load_challenges();
    let damping = challenges
        .challenge
        .iter()
        .find(|c| c.id == "load-damping")
        .unwrap();
    assert!(claims::setting_label(damping.settings.last().unwrap()).starts_with("2.5 "));
    assert_eq!(grid_stability::DAMPING_RANGE[1], 2.5);
}

/// The fourth review's figures for the 49.5 Hz floor and for the 49.2 Hz floor
/// at the damping settings, each as the reviewer printed it (three decimals,
/// MW), against our own run. They agree to the digits the reviewer printed, or
/// the difference is reported (mark 2 of the settling pass).
#[test]
fn our_runs_agree_with_the_fourth_reviews_figures_to_the_digits_it_printed() {
    let case = |floor: usize, damping: usize, condition: usize| -> Case {
        [
            ("frequency-floor", floor),
            ("load-damping", damping),
            ("system-condition", condition),
        ]
        .iter()
        .map(|(n, i)| ((*n).to_owned(), *i))
        .collect()
    };
    // (floor index, damping index, condition index, reviewer's MW)
    for (floor, damping, condition, reviewers) in [
        (2, 0, 0, 763.550),
        (2, 1, 0, 880.737),
        (2, 2, 0, 987.549),
        (2, 3, 0, 1030.884),
        (2, 4, 0, 1071.167),
        (2, 0, 1, 908.813),
        (2, 4, 1, 1207.886),
        (1, 0, 0, 962.524),
        (1, 2, 0, 1296.997),
        (1, 4, 1, 1615.601),
        (0, 4, 1, 1925.659),
    ] {
        let ours = loss::largest_mw(&case(floor, damping, condition));
        println!(
            "FOURTH-REVIEW floor {floor} damping {damping} condition {condition}: ours {ours:.3}, reviewer's {reviewers:.3}"
        );
        assert!(
            (ours - reviewers).abs() <= 5e-4,
            "floor {floor} damping {damping} condition {condition}: ours {ours}, the reviewer's {reviewers}"
        );
    }
}
