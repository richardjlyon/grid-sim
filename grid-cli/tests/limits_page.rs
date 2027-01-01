//! The model's limits are stated once, in `docs/10-limits.md`, and the other
//! places point at it (F-06 to F-29, Richard's ruling of 20 December 2026).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_page_names_all_ten_findings() {
    let page = read("docs/10-limits.md");
    for finding in [
        "F-06", "F-07", "F-08", "F-09", "F-18", "F-20", "F-21", "F-24", "F-26", "F-29",
    ] {
        assert!(
            page.contains(finding),
            "docs/10-limits.md does not name {finding}"
        );
    }
}

#[test]
fn the_page_says_which_way_each_limit_pushes_and_what_is_not_offered() {
    let page = read("docs/10-limits.md");
    assert!(
        page.matches("Which way it pushes").count() >= 10,
        "each limit says which way it pushes"
    );
    assert!(
        page.matches("Not offered").count() >= 10,
        "each limit says what is not offered"
    );
}

#[test]
fn the_page_carries_the_limits_of_the_breakdowns_measure_and_the_other_rounds() {
    let page = read("docs/10-limits.md");
    for needle in [
        "counting unit breakdowns",
        "88 GW",
        "Electricity Capacity Regulations 2014",
        "67 GW",
        "the one-gigawatt step",
        "120 seconds",
        "48.93",
        "single-year store figure",
        "a scan and not a proof",
        "half_hours_short",
        "one platform",
        "eighteen",
        "panel-tilt",
        "rate-of-change limit",
    ] {
        assert!(page.contains(needle), "docs/10-limits.md lacks {needle:?}");
    }
    assert!(!page.contains('\u{2014}'), "no em dashes in the page");
}

#[test]
fn the_other_places_point_at_the_page() {
    for file in [
        "docs/00-doc-map.md",
        "README.md",
        "docs/notes/limitations.md",
    ] {
        assert!(
            read(file).contains("10-limits.md"),
            "{file} does not point at docs/10-limits.md"
        );
    }
}

/// The text of one `## ` section of the page, from its heading to the next.
fn section(page: &str, heading_start: &str) -> String {
    let mut inside = false;
    let mut text = String::new();
    for line in page.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.starts_with(heading_start);
            continue;
        }
        if inside {
            text.push_str(line);
            text.push('\n');
        }
    }
    assert!(!text.is_empty(), "no section starting {heading_start:?}");
    text
}

/// R3-C2, mark 3.
#[test]
fn the_page_says_no_store_rule_both_cycles_and_holds_back_and_which_way_each_errs() {
    let page = read("docs/10-limits.md");
    // Lines are wrapped and sentences start with capitals: compare words.
    let text = section(&page, "How stores are run")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for needle in [
        "no rule the engine has both cycles daily and holds energy back for a shortage",
        "`rule_based`",
        "`top_up`",
        "`cycling`",
        "energy not served",
        "wind thrown away",
        "side by side",
        "built after the release",
    ] {
        assert!(text.contains(needle), "the stores section lacks {needle:?}");
    }
    assert!(!text.contains('\u{2014}'), "no em dashes");
}

/// R3-C3, mark 3.
#[test]
fn the_page_says_which_networks_are_refused_flows_and_why() {
    let page = read("docs/10-limits.md");
    let text = section(&page, "Flows between zones")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for needle in [
        "gb-2024-8zone.toml",
        "loop",
        "one border at a time",
        "order",
        "not offered",
        "reversal test",
        "less than 1 gwh",
        "built after the release",
    ] {
        assert!(text.contains(needle), "the flows section lacks {needle:?}");
    }
    assert!(!text.contains('\u{2014}'), "no em dashes");
}

// ---- The third review (21 December 2026): where each of its 30 findings stands ----

const THIRD_REVIEW: [&str; 30] = [
    "C1", "C2", "C3", "C4", "M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8", "M9", "M10", "M11",
    "M12", "M13", "M14", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "m10", "n1", "n2",
];

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The entries of the third-review section: (id, text), one per `### R3-` heading.
fn third_review_entries() -> Vec<(String, String)> {
    let page = read("docs/10-limits.md");
    let body = section(&page, "The third review");
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        if let Some(title) = line.strip_prefix("### R3-") {
            let id: String = title
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            entries.push((id, String::new()));
        } else if let Some((_, text)) = entries.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    entries
}

/// The status bullets of an entry: (word, text of the bullet).
fn status_bullets(entry: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut open = false;
    for line in entry.lines() {
        let word = ["fixed", "fenced", "challenge", "limit"]
            .into_iter()
            .find(|w| line.starts_with(&format!("- **{w}.**")));
        if let Some(w) = word {
            out.push((w.to_owned(), line.to_owned()));
            open = true;
        } else if line.trim().is_empty() || line.starts_with("- ") || line.starts_with("**") {
            open = false;
        } else if open && let Some((_, text)) = out.last_mut() {
            text.push(' ');
            text.push_str(line);
        }
    }
    out
}

fn challenge_ids() -> Vec<String> {
    read("claims/challenges.toml")
        .lines()
        .filter_map(|l| l.strip_prefix("id = \""))
        .map(|l| l.trim_end_matches('"').to_owned())
        .collect()
}

#[test]
fn the_third_review_section_has_one_entry_for_each_of_the_thirty_findings() {
    let entries = third_review_entries();
    let ids: Vec<&str> = entries.iter().map(|(id, _)| id.as_str()).collect();
    for wanted in THIRD_REVIEW {
        assert_eq!(
            ids.iter().filter(|i| **i == wanted).count(),
            1,
            "R3-{wanted} must have exactly one entry"
        );
    }
    assert_eq!(ids.len(), 30, "no entry besides the thirty: {ids:?}");
}

#[test]
fn every_entry_says_fixed_fenced_challenge_or_limit_and_says_where() {
    let known = challenge_ids();
    assert!(known.len() >= 19, "challenges.toml read: {known:?}");
    for (id, entry) in third_review_entries() {
        let bullets = status_bullets(&entry);
        assert!(!bullets.is_empty(), "R3-{id} has no status line");
        let whole = squash(&entry);
        for (word, text) in &bullets {
            let text = squash(text);
            match word.as_str() {
                "fixed" => assert!(
                    text.to_lowercase().contains("batch 1")
                        || text.to_lowercase().contains("batch 2"),
                    "R3-{id}: a fixed entry says which batch fixed it"
                ),
                "fenced" => assert!(
                    text.contains("How stores are run") || text.contains("Flows between zones"),
                    "R3-{id}: a fenced entry points to its section"
                ),
                "challenge" => {
                    assert!(
                        text.contains("docs/11-claims.md"),
                        "R3-{id}: a challenge entry points to the claims page"
                    );
                    let named: Vec<&str> = text
                        .split('`')
                        .skip(1)
                        .step_by(2)
                        .filter(|t| t.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
                        .filter(|t| t.contains('-') || known.iter().any(|k| k == t))
                        .collect();
                    assert!(!named.is_empty(), "R3-{id}: names no challenge");
                    for n in named {
                        assert!(
                            known.iter().any(|k| k == n),
                            "R3-{id}: challenge {n:?} is not in claims/challenges.toml"
                        );
                    }
                }
                _ => {
                    assert!(
                        whole.contains("Which way it pushes") && whole.contains("Not offered"),
                        "R3-{id}: a limit says which way it pushes and what is not offered"
                    );
                }
            }
        }
    }
}

#[test]
fn the_limits_written_now_say_what_was_checked_in_the_code_or_data() {
    let entries = third_review_entries();
    let needles: [(&str, &[&str]); 10] = [
        ("M8", &["stores never break down", "sampling interval"]),
        ("M9", &["norway", "denmark", "weekly", "energy not served"]),
        ("M12", &["forty-year", "solver", "starts full"]),
        ("m1", &["straight lines", "winter"]),
        ("m4", &["96", "500"]),
        ("m5", &["pooled", "nuclear", "frozen", "not wind alone"]),
        ("m6", &["pumped storage", "twice"]),
        ("m7", &["own output"]),
        ("m8", &["266"]),
        ("m9", &["utc", "uk clock"]),
    ];
    for (id, words) in needles {
        let text = squash(
            &entries
                .iter()
                .find(|(i, _)| i == id)
                .unwrap_or_else(|| panic!("no entry R3-{id}"))
                .1,
        )
        .to_lowercase();
        for w in words {
            assert!(text.contains(w), "R3-{id} lacks {w:?}");
        }
        assert!(!text.contains('\u{2014}'), "no em dashes");
    }
}

#[test]
fn the_top_of_the_page_and_the_readme_point_to_the_claims_page() {
    let page = read("docs/10-limits.md");
    let top = page.split("\n## ").next().unwrap();
    assert!(
        top.contains("11-claims.md"),
        "the top of the page points to the claims page"
    );
    assert!(read("README.md").contains("11-claims.md"));
}

#[test]
fn the_constraint_limit_does_not_set_the_models_wind_beside_all_plant() {
    // 11.0 TWh is the thermal constraint volume of every plant (the review's n2);
    // wind alone is the 8.3 to 10.5 TWh of the reference file.
    let page = read("docs/10-limits.md");
    let text = squash(&section(&page, "The ten limits of the second review"));
    assert!(
        !text.contains("against 11.0 TWh and"),
        "F-21 still sets wind against all plant"
    );
    assert!(text.contains("8.3 to 10.5"), "F-21 gives the wind figure");
}

// ---- The fourth review (21 December 2026) ----

/// The entries of the fourth-review section: (id, text), one per `### R4-` heading.
fn fourth_review_entries() -> (String, Vec<(String, String)>) {
    let page = read("docs/10-limits.md");
    let body = section(&page, "The fourth review");
    let mut opening = String::new();
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        if let Some(title) = line.strip_prefix("### R4-") {
            let id: String = title.chars().take_while(|c| c.is_ascii_digit()).collect();
            entries.push((id, String::new()));
        } else if let Some((_, text)) = entries.last_mut() {
            text.push_str(line);
            text.push('\n');
        } else {
            opening.push_str(line);
            opening.push('\n');
        }
    }
    (squash(&opening), entries)
}

#[test]
fn the_fourth_review_section_says_what_was_asked_what_broke_and_what_was_done() {
    let (opening, _) = fourth_review_entries();
    for needle in [
        "broke eleven",
        "thirteen claims",
        "Every claim written as a range broke",
        "stood",
        "the ranges are dropped",
        "central figures",
        "no fifth blind review",
    ] {
        assert!(
            opening.contains(needle),
            "the opening lacks {needle:?}: {opening}"
        );
    }
}

#[test]
fn the_fourth_review_has_fourteen_entries_each_saying_which_way_it_pushes() {
    let (_, entries) = fourth_review_entries();
    let ids: Vec<&str> = entries.iter().map(|(id, _)| id.as_str()).collect();
    let wanted: Vec<String> = (1..=14).map(|n| n.to_string()).collect();
    assert_eq!(ids, wanted.iter().map(String::as_str).collect::<Vec<_>>());
    for (id, text) in &entries {
        let text = squash(text);
        assert!(text.contains("**What it does not do.**"), "R4-{id}");
        assert!(text.contains("**Which way it pushes.**"), "R4-{id}");
        assert!(text.contains("**Not offered.**"), "R4-{id}");
        assert!(!text.contains('\u{2014}'), "R4-{id}: no em dashes");
    }
}

/// Each limit is checked against the code or the file it names.
#[test]
fn each_fourth_review_entry_is_held_against_the_code_or_file_it_names() {
    let (_, entries) = fourth_review_entries();
    let entry = |n: &str| squash(&entries.iter().find(|(id, _)| id == n).unwrap().1);
    let bookends = read("grid-adequacy/src/bookends.rs");
    let ccc = read("scenarios/ccc-cb7-bp-2050-40y-heated-central.toml");
    let cp = read("scenarios/cp2030-gb-copperplate.toml");
    let corners = read("grid-adequacy/tests/claims_common/mod.rs");
    let challenges = read("claims/challenges.toml");
    // R4-1 and R4-11: the blocks are cut from the first half-hour, on demand alone.
    assert!(bookends.contains("values.chunks_mut(window)"));
    assert!(entry("1").contains("`shift_load`") && entry("11").contains("first half-hour"));
    // R4-2: commercial vehicles on the home profile; R4-3: no vehicle-to-grid.
    assert!(ccc.contains("vehicles use the home shape, heavy goods included"));
    assert!(ccc.contains("No vehicle-to-grid"));
    assert!(entry("2").contains("`commercial-vehicle-charging`"));
    // R4-4 and R4-6: the header's own words on heat.
    assert!(ccc.contains("NON-RESIDENTIAL heat (commercial + public)"));
    assert!(ccc.contains("CLIMATE BASIS"));
    // R4-5: one zone.
    assert_eq!(
        ccc.matches("\n[[zones]]\n").count() + usize::from(ccc.starts_with("[[zones]]")),
        1
    );
    // R4-7 to R4-9: the Clean Power 2030 header's conventions.
    assert!(cp.contains("(4) DEMAND SHAPE") && cp.contains("(3) PHES RULING"));
    assert!(cp.contains("Electrolysis (14.9 TWh, 3.65 GW) is LEFT OUT"));
    assert!(entry("9").contains("3.65 GW") && entry("8").contains("4 to 6 GW"));
    // R4-10: a tie goes to the as-built setting.
    assert!(corners.contains("A tie goes to the as-built setting."));
    // R4-12: the challenge says the heat is not recalibrated.
    assert!(challenges.contains("the heat is not recalibrated"));
    assert!(entry("12").contains("recalibrate"));
    // R4-13 and R4-14.
    assert!(entry("13").contains("How stores are run") && entry("13").contains("R3-C2"));
    assert!(challenges.contains("The engine splits the round trip evenly"));
    assert!(entry("14").contains("`store-unit`"));
}

#[test]
fn the_page_no_longer_describes_a_range_or_a_pass_mark_for_ranges_in_the_present_tense() {
    let page = read("docs/10-limits.md");
    assert!(!page.contains("is now a range"));
    assert!(!page.contains("three hostile reviews"));
    assert!(!page.contains("a pass mark for ranges"));
}
