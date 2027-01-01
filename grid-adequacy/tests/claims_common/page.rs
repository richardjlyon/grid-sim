//! `docs/11-claims.md`, made from the two lists and the pins (mark 7): every
//! claim beside its challenges and results. Nothing here runs the model; the
//! figures are read from the pins the runs wrote.

use super::{
    Challenge, ChallengesFile, Claim, ClaimsFile, CombinationResult, Outcome, State, Verdict,
    also_corners, combinations_of, judge, key, measures_of, outcome,
};

/// The unit a claim's figures are in.
pub fn unit(claim_id: &str) -> &'static str {
    match claim_id {
        "ccc2050-published-fleet-short" => "years short, out of 40",
        "ccc2050-backup-exceeds-published"
        | "ccc2050-backup-no-shortfall"
        | "ccc2050-backup-at-standard"
        | "ccc2050-record-peak" => "GW",
        "ccc2050-unserved-on-published-fleet"
        | "cp2030-wind-thrown-away-2024-wires"
        | "cp2030-wind-thrown-away-planned-wires"
        | "cp2030-wind-thrown-away-no-internal-limits" => "TWh a year",
        "cp2030-planned-wires-recover-part" => "share recovered, 0 to 1",
        "rs-store-size" => "TWh",
        "gb2024-emissions" => "Mt of CO2",
        "gb2050-largest-loss" => "MW",
        _ => "",
    }
}

/// What a named measure of a claim is, in words.
fn measure_title(name: &str) -> &'static str {
    match name {
        "no_shortfall" => "backup needed for no energy not served in forty years",
        "at_standard" => {
            "backup needed at the GB standard, counting unit breakdowns, of three expected hours short a year"
        }
        _ => "",
    }
}

/// A figure, trimmed: `86`, `40.99`, `1620.483`.
pub fn figure(value: f64) -> String {
    if value.is_infinite() {
        return "no size".to_owned();
    }
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_owned()
}

/// Every measure of a claim, as the pins hold it. A claim also judged at
/// another claim's corners gets those results too, from their own pins.
pub fn read_outcomes(
    claim: &Claim,
    claims: &ClaimsFile,
    challenges: &ChallengesFile,
    read: &dyn Fn(&str) -> f64,
) -> Vec<Outcome> {
    let mut outcomes: Vec<Outcome> = measures_of(claim)
        .into_iter()
        .map(|name| {
            let own = read(&key(&claim.id, name, "own_case"));
            let mut found = outcome(
                claim,
                name,
                challenges,
                own,
                &mut |challenge, index| {
                    read(&key(&claim.id, name, &format!("{challenge}.{index}")))
                },
                &mut |highest, _| {
                    let tail = if highest {
                        "corner_highest"
                    } else {
                        "corner_lowest"
                    };
                    read(&key(&claim.id, name, tail))
                },
            );
            for combo in combinations_of(claim, challenges) {
                found.combinations.push(CombinationResult {
                    id: combo.id.clone(),
                    settings: combo
                        .settings
                        .iter()
                        .map(|(n, i)| (n.clone(), *i))
                        .collect(),
                    value: read(&key(&claim.id, name, &format!("combination.{}", combo.id))),
                });
            }
            found
        })
        .collect();
    if let Some(other_id) = &claim.also_judged_at_corners_of
        && let Some(other) = claims.claim.iter().find(|c| &c.id == other_id)
        && let Some(first) = read_outcomes(other, claims, challenges, read).first()
    {
        let own = outcomes[0].own;
        outcomes[0].also = Some(also_corners(other_id, first, own, &mut |highest, _| {
            let tail = if highest {
                "corner_highest"
            } else {
                "corner_lowest"
            };
            read(&key(
                &claim.id,
                None,
                &format!("at_corners_of.{other_id}.{tail}"),
            ))
        }));
    }
    outcomes
}

/// The part of a challenge's source line from the sentence that starts with
/// `start` to its end: the words the page quotes beside a row.
fn source_from(challenge: &Challenge, start: &str) -> Option<String> {
    challenge
        .source
        .find(start)
        .map(|at| challenge.source[at..].to_owned())
}

/// A note the challenge's own source line gives for one setting of it on one
/// claim, to be printed beside that row.
fn row_note(claim: &Claim, challenge: &Challenge, index: usize) -> Option<String> {
    match (challenge.id.as_str(), index) {
        // The Committee's flexible demand is laid on in every run but the peak.
        ("vehicle-charging", 1)
            if claim.system == "ccc2050" && claim.id != "ccc2050-record-peak" =>
        {
            source_from(challenge, "On the Committee's central case")
        }
        ("wind-lift", 0) if claim.system == "royal-society" => {
            source_from(challenge, "The Royal Society files carry")
        }
        _ => None,
    }
}

/// The verdict on a claim from its outcomes.
pub fn verdict_of(claim: &Claim, outcomes: &[Outcome]) -> Verdict {
    let labelled: Vec<Vec<(String, f64)>> = outcomes.iter().map(Outcome::labelled).collect();
    judge(claim, &labelled)
}

/// The claims whose status is "published" and whose verdict is a failure.
/// A draft claim that fails is shown as failing and is not in this list.
pub fn failing_published(claims: &ClaimsFile, verdicts: &[(String, Verdict)]) -> Vec<String> {
    claims
        .claim
        .iter()
        .filter(|c| c.status == "published")
        .filter(|c| {
            verdicts
                .iter()
                .any(|(id, v)| id == &c.id && matches!(v, Verdict::Fails(_)))
        })
        .map(|c| c.id.clone())
        .collect()
}

fn setting_words(challenge: &Challenge, index: usize) -> String {
    challenge
        .settings
        .get(index)
        .map_or_else(|| index.to_string(), super::setting_label)
}

/// Whether one result meets the claim, in words for the last column.
fn meets(claim: &Claim, value: f64) -> &'static str {
    match judge(claim, &[vec![("result".to_owned(), value)]]) {
        Verdict::Passes => "yes",
        Verdict::Fails(_) => "no",
        Verdict::Central | Verdict::Record => "no pass mark",
    }
}

/// The fixed sentence after a central claim's highest and lowest cases.
const NOT_BOUNDS: &str = "These are cases that were run, not bounds: a choice nobody has yet named could give a figure outside them.\n\n";

/// A change from the central figure, signed, in the claim's unit.
fn change(value: f64, central: f64) -> String {
    if value.is_infinite() || central.is_infinite() {
        return "no size".to_owned();
    }
    let diff = value - central;
    let text = figure(diff.abs());
    if text == "0" {
        "0".to_owned()
    } else if diff < 0.0 {
        format!("-{text}")
    } else {
        format!("+{text}")
    }
}

/// One corner (or case run) in words.
fn corner_line(
    claim: &Claim,
    challenges: &ChallengesFile,
    title: &str,
    corner: &super::Corner,
    unit: &str,
    own: f64,
) -> String {
    let central = claim.kind.as_deref() == Some("central");
    let result = if central {
        format!(
            " Change from the central figure: {}.",
            change(corner.value, own)
        )
    } else {
        format!(" Result {}.", meets(claim, corner.value))
    };
    if !corner.ran {
        let own_words = if central {
            "the central case"
        } else {
            "the own case"
        };
        return format!(
            "{title}: every setting is as built, so this is {own_words} and nothing further was run. The figure is **{}** {unit}.{}\n\n",
            figure(corner.value),
            if central { "" } else { &result }
        );
    }
    format!(
        "{title}: **{}** {unit}, with {}.{result}\n\n",
        figure(corner.value),
        corner_words(challenges, corner)
    )
}

/// The figures a central claim's sentence prints, each with where it comes from.
fn figures_list(claim: &Claim, read: &dyn Fn(&str) -> f64, out: &mut String) {
    if claim.figure.is_empty() {
        return;
    }
    out.push_str("Figures in the sentence, and where each comes from:\n\n");
    for f in &claim.figure {
        let source = match (&f.pin, &f.reviewer, &f.input) {
            (Some(pin), _, _) => format!("ours, pin `{pin}` = {}", figure(read(pin))),
            (_, Some(at), _) => format!("the reviewer's, as recorded for {at} under \"Not run\""),
            (_, _, Some(path)) => format!("an input, from `{path}`"),
            _ => String::new(),
        };
        out.push_str(&format!("- {}: {source}\n", f.text));
    }
    out.push('\n');
}

fn describe_claim(
    claim: &Claim,
    challenges: &ChallengesFile,
    outcomes: &[Outcome],
    read: &dyn Fn(&str) -> f64,
    out: &mut String,
) {
    let unit = unit(&claim.id);
    out.push_str(&format!("## {}\n\n> {}\n\n", claim.id, claim.sentence));
    if claim.sentence.to_lowercase().contains("the gb standard") {
        out.push_str("The standard here is the one counting unit breakdowns.\n\n");
    }
    let central = claim.kind.as_deref() == Some("central");
    let kind = match claim.kind.as_deref() {
        Some("direction") => format!(
            "a direction, which holds if the result {}",
            claim.holds_if.as_deref().unwrap_or("")
        ),
        Some("central") => "a central figure: what the model gives on the assumptions in its sentence, with no pass mark".to_owned(),
        _ => "a recorded figure".to_owned(),
    };
    out.push_str(&format!(
        "Status: {}. This claim is {kind}. Measured in: {unit}.\n\n",
        claim.status
    ));
    if claim.kind.as_deref() == Some("record") {
        out.push_str(&format!(
            "Own case: **{}** {unit}. A figure about the recorded past; no challenge bears on it.\n\n",
            figure(outcomes[0].own)
        ));
    }
    for found in outcomes {
        if let Some(name) = found.measure {
            out.push_str(&format!("### Measure: {}\n\n", measure_title(name)));
        }
        if claim.kind.as_deref() != Some("record") {
            if central {
                out.push_str(&format!(
                    "Central figure: **{}** {unit}.\n\n",
                    figure(found.own)
                ));
                figures_list(claim, read, out);
                out.push_str("### What moves it\n\n");
                out.push_str("| Challenge | What was set | Result | Change from the central figure |\n|---|---|---|---|\n");
            } else {
                out.push_str(&format!("Own case: **{}** {unit}.\n\n", figure(found.own)));
                out.push_str(
                    "| Challenge | What was set | Result | Holds or covers |\n|---|---|---|---|\n",
                );
            }
            for row in &found.rows {
                let Some(challenge) = challenges.challenge.iter().find(|c| c.id == row.challenge)
                else {
                    continue;
                };
                for setting in &row.settings {
                    let mut words = format!("{}: {}", row.choice, setting.label);
                    if let Some(note) = row_note(claim, challenge, setting.index) {
                        words.push_str(&format!(" Note: {note}"));
                    }
                    let last = |value: f64| {
                        if central {
                            change(value, found.own)
                        } else {
                            meets(claim, value).to_owned()
                        }
                    };
                    match &setting.state {
                        State::AsBuilt => out.push_str(&format!(
                            "| {} | {words}{} | {} | {} |\n",
                            row.challenge,
                            if words.contains("as built)") {
                                if central {
                                    " (the central case)"
                                } else {
                                    " (the own case)"
                                }
                            } else if central {
                                " (as built, the central case)"
                            } else {
                                " (as built, the own case)"
                            },
                            figure(found.own),
                            last(found.own)
                        )),
                        State::Result(value) => out.push_str(&format!(
                            "| {} | {words} | {} | {} |\n",
                            row.challenge,
                            figure(*value),
                            last(*value)
                        )),
                        State::NotRun(_) => out.push_str(&format!(
                            "| {} | {words} | not run | not run |\n",
                            row.challenge
                        )),
                    }
                }
            }
            out.push('\n');
            let (high_title, low_title) = if central {
                ("Highest case run", "Lowest case run")
            } else {
                ("Highest corner", "Lowest corner")
            };
            for (title, corner) in [(high_title, &found.highest), (low_title, &found.lowest)] {
                out.push_str(&corner_line(
                    claim, challenges, title, corner, unit, found.own,
                ));
            }
            if central {
                out.push_str(NOT_BOUNDS);
            }
            if let Some(also) = &found.also {
                out.push_str(&format!(
                    "Also judged at the corners of {}, because this figure does not move one challenge at a time. These are runs of this claim's own measure at those two cases.\n\n",
                    also.other
                ));
                let (high_title, low_title) = if central {
                    (
                        "Highest case run of that claim's corners",
                        "Lowest case run of that claim's corners",
                    )
                } else {
                    (
                        "Highest corner of that claim",
                        "Lowest corner of that claim",
                    )
                };
                for (title, corner) in [(high_title, &also.highest), (low_title, &also.lowest)] {
                    out.push_str(&corner_line(
                        claim, challenges, title, corner, unit, found.own,
                    ));
                }
            }
            if !found.combinations.is_empty() {
                out.push_str("### Combinations a reviewer found\n\n");
                out.push_str(if central {
                    "Each is a case of listed settings, run on its own and shown with the rest (a challenge not named takes its as-built setting).\n\n"
                } else {
                    "Each is a case of listed settings, run on its own and judged with the rest (a challenge not named takes its as-built setting).\n\n"
                });
                for combo in &found.combinations {
                    let found_in = challenges.combination.iter().find(|c| c.id == combo.id);
                    let words: Vec<String> = combo
                        .settings
                        .iter()
                        .filter_map(|(name, index)| {
                            let challenge = challenges.challenge.iter().find(|c| &c.id == name)?;
                            Some(format!("{name} = {}", setting_words(challenge, *index)))
                        })
                        .collect();
                    let verdict = if central {
                        String::new()
                    } else {
                        format!(" Result {}.", meets(claim, combo.value))
                    };
                    out.push_str(&format!(
                        "- **{}** ({}): {}. {} Result **{}** {unit}.{verdict}\n",
                        combo.id,
                        found_in.map_or("", |c| c.from.as_str()),
                        words.join("; "),
                        found_in.map_or("", |c| c.source.as_str()),
                        figure(combo.value)
                    ));
                }
                out.push('\n');
            }
            let unrun: Vec<_> = found
                .rows
                .iter()
                .flat_map(|row| {
                    row.settings.iter().filter_map(move |s| match &s.state {
                        State::NotRun(note) => Some((row, s, *note)),
                        _ => None,
                    })
                })
                .collect();
            if !unrun.is_empty() {
                out.push_str("Not run:\n\n");
                for (row, setting, note) in unrun {
                    out.push_str(&format!(
                        "- {}, {}. {} Which way it would push: {}",
                        row.challenge, setting.label, note.reason, note.push
                    ));
                    if !note.reviewers.is_empty() {
                        out.push_str(&format!(" {}", note.reviewers));
                    }
                    out.push('\n');
                }
                out.push('\n');
            }
        }
    }
    let verdict = verdict_of(claim, outcomes);
    out.push_str(&format!(
        "{}\n\n",
        verdict_words(claim, &verdict, outcomes, unit)
    ));
}

fn corner_words(challenges: &ChallengesFile, corner: &super::Corner) -> String {
    let picks: Vec<String> = corner
        .picks
        .iter()
        .filter_map(|(name, index)| {
            let challenge = challenges.challenge.iter().find(|c| &c.id == name)?;
            Some(format!("{name} = {}", setting_words(challenge, *index)))
        })
        .collect();
    picks.join("; ")
}

/// The verdict, in words.
pub fn verdict_words(claim: &Claim, verdict: &Verdict, outcomes: &[Outcome], unit: &str) -> String {
    match verdict {
        Verdict::Passes => "**Verdict: passes.** Every result met the pass mark.".to_owned(),
        Verdict::Fails(broken) => format!(
            "**Verdict: fails.** The results that break it: {}.",
            broken.join("; ")
        ),
        Verdict::Central => {
            let _ = (outcomes, unit);
            "**Standing: a central figure.** It is what the model gives on the assumptions in the sentence. It has no pass mark, so it neither holds nor fails; the suite fails only if its own case no longer reproduces its pin or a figure in the sentence is not its pin rounded to the digits printed.".to_owned()
        }
        Verdict::Record => {
            let _ = claim;
            "**Verdict: a recorded figure.** It is a closure check on recorded inputs, not a forecast, and no pass mark applies.".to_owned()
        }
    }
}

/// The whole page.
pub fn render(
    claims: &ClaimsFile,
    challenges: &ChallengesFile,
    read: &dyn Fn(&str) -> f64,
) -> String {
    let outcomes: Vec<(&Claim, Vec<Outcome>)> = claims
        .claim
        .iter()
        .map(|c| (c, read_outcomes(c, claims, challenges, read)))
        .collect();
    let verdicts: Vec<Verdict> = outcomes.iter().map(|(c, o)| verdict_of(c, o)).collect();
    let count = |want: fn(&Verdict) -> bool| verdicts.iter().filter(|v| want(v)).count();
    let not_run = outcomes
        .iter()
        .filter(|(_, o)| {
            o.iter()
                .flat_map(|m| &m.rows)
                .flat_map(|r| &r.settings)
                .any(|s| matches!(s.state, State::NotRun(_)))
        })
        .count();
    let mut out = String::new();
    out.push_str("# Claims, and the challenges they face\n\n");
    out.push_str(
        "<!-- Made by `cargo test --release -p grid-adequacy --test claims_page -- --ignored regenerate_claims_page` from `claims/claims.toml`, `claims/challenges.toml` and the pins. A test fails when this page is out of step. Do not edit it by hand. -->\n\n",
    );
    out.push_str("## What this page is\n\n");
    out.push_str(
        "Every sentence this project publishes that carries a number or a direction is a claim, and the claims are listed in `claims/claims.toml`. Every other defensible way of making a choice that the four hostile reviews attacked is a challenge, listed in `claims/challenges.toml`. This page puts each claim beside the challenges that bear on it and the results.\n\n\
There are three kinds of claim. A **direction** says which way something goes, and it holds only if it holds in every case run; it either passes or fails. A **central figure** says what the model gives on the assumptions its sentence states: it has no pass mark and no bounds, and its page entry shows what moves it. A **recorded figure** is about the recorded past or an input, and no challenge bears on it.\n\n\
There are no ranges. A range drawn at the edge of the runs is broken by the next choice nobody had tried, however often it is widened. A central figure says what the model gives, on stated assumptions, and shows what moves it, and claims no more.\n\n\
Each claim is run in its own case, then with each challenge set to each of its other settings, one challenge at a time. Then it is run at two corners: every challenge at the setting that gave the highest result, and every challenge at the setting that gave the lowest. **Nothing else is run: no combinations beyond the two corners and the named combinations a reviewer found.** A combination a reviewer finds joins the list under its own name and is run for the claims it names, on its own, like any other case. For a central figure the two corners are shown as the highest and lowest case run, and they are cases that were run, not bounds. A corner is not always the extreme: where two settings of a challenge tie, the as-built one is taken, and a share, which is a ratio of differences, is not bounded by its corners at all.\n\n\
A direction passes only if it holds in every one of those runs. A direction that fails is a result, not a fault: the claim is reworded or withdrawn, and the pass mark and the challenges do not move. A claim marked draft that fails is shown as failing here and does not fail the test suite. A claim marked published that fails does. A central figure fails the suite only if its own case does not reproduce its pin, or a figure printed in its sentence is not its pin rounded to the digits printed. A figure that is a reviewer's and not ours is named as the reviewer's in its sentence and is held against the figure recorded as the reviewer's.\n\n\
A setting that could not be made without new arithmetic, or that the model cannot yet be set to, or that the design record forbids for that figure, is not improvised. It is listed under \"Not run\" with the way it would push the figure.\n\n\
A corner whose every setting is as built is the own case: the page says so, and nothing further was run for it. A claim whose figure does not move one challenge at a time is also judged at the two corners of another claim, named on its entry; those are runs.\n\n\
Zone order is run only under the joint rule, which settles every border at once and is order-free by construction. A network with a loop under the border-by-border rule is refused flows (see `docs/10-limits.md`), so order is not run there.\n\n",
    );
    let kind_count = |kind: &str| {
        outcomes
            .iter()
            .filter(|(c, _)| c.kind.as_deref() == Some(kind))
            .count()
    };
    out.push_str(&format!(
        "**Count.** {} claims. Directions: {}, of which holding in every case run: {} and failing: {}. Central figures: {}. Recorded figures: {}. Claims with at least one setting not run: {}.\n\n",
        claims.claim.len(),
        kind_count("direction"),
        count(|v| matches!(v, Verdict::Passes)),
        count(|v| matches!(v, Verdict::Fails(_))),
        kind_count("central"),
        count(|v| matches!(v, Verdict::Record)),
        not_run
    ));
    out.push_str("## The claims at a glance\n\n| Claim | Kind | Central figure | Lowest case run | Highest case run | Standing |\n|---|---|---|---|---|---|\n");
    for ((claim, found), verdict) in outcomes.iter().zip(&verdicts) {
        let unit = unit(&claim.id);
        let all: Vec<f64> = found
            .iter()
            .flat_map(|o| o.labelled())
            .map(|(_, v)| v)
            .collect();
        let least = all.iter().copied().fold(f64::INFINITY, f64::min);
        let most = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let own: Vec<String> = found.iter().map(|o| figure(o.own)).collect();
        let draft = if claim.status == "draft" {
            ", draft"
        } else {
            ""
        };
        let (kind, standing) = match verdict {
            Verdict::Passes => ("direction", format!("holds in every case run{draft}")),
            Verdict::Fails(_) => ("direction", format!("fails{draft}")),
            Verdict::Central => (
                "central figure",
                format!("central figure, no pass mark{draft}"),
            ),
            Verdict::Record => ("recorded figure", format!("recorded figure{draft}")),
        };
        out.push_str(&format!(
            "| {} | {kind} | {} {unit} | {} | {} | {standing} |\n",
            claim.id,
            own.join(" and "),
            figure(least),
            figure(most)
        ));
    }
    out.push('\n');
    for (claim, found) in &outcomes {
        describe_claim(claim, challenges, found, read, &mut out);
    }
    if !challenges.refused.is_empty() {
        out.push_str("## Settings listed as refused\n\nA setting a reviewer used that is not on the list of challenges, with the reason. None is run.\n\n");
        for entry in &challenges.refused {
            out.push_str(&format!(
                "- {}, {} ({}). {}\n",
                entry.challenge, entry.setting, entry.from, entry.reason
            ));
        }
        out.push('\n');
    }
    out
}
