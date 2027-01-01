//! The claims test, shared parts: the two lists (`claims/claims.toml` and
//! `claims/challenges.toml`) read into plain types, and the structure check
//! that refuses a list that is not well formed.
//!
//! Words for the test only: claim, challenge, direction, central figure, corner
//! (`openspec/changes/claims-test/proposal.md`).

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub mod page;

/// The repository root, from any crate's tests.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// One sentence the project publishes, with how it is tested.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub id: String,
    #[serde(default)]
    pub system: String,
    #[serde(default)]
    pub status: String,
    pub kind: Option<String>,
    #[serde(default)]
    pub sentence: String,
    pub measure: Option<String>,
    pub holds_if: Option<String>,
    /// No claim is a range. The field is read only so that a list that still
    /// carries one is refused with a plain line, not a parse error.
    pub range: Option<toml::Value>,
    /// The figures a central claim's sentence prints, each beside where it
    /// comes from.
    #[serde(default)]
    pub figure: Vec<Figure>,
    #[serde(default)]
    pub pins: Vec<String>,
    #[serde(default)]
    pub challenges: Vec<String>,
    #[serde(default)]
    pub not_challenged: BTreeMap<String, String>,
    /// Challenge id to the index of the setting this claim's own case takes,
    /// where that is not what the challenge's marks say.
    #[serde(default)]
    pub own_case: BTreeMap<String, usize>,
    /// Another claim whose two corners this claim is also judged at.
    pub also_judged_at_corners_of: Option<String>,
}

/// One figure a central claim's sentence prints, and where it comes from:
/// a pin (ours, held to the pin rounded to the digits printed), a reviewer's
/// figure (held to the figure the lists record as the reviewer's, written
/// `<challenge>.<setting index>`), or an input (the file it is read from).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// Exactly as printed in the sentence: `103 GW`, `46%`, `forty`.
    pub text: String,
    pub pin: Option<String>,
    pub reviewer: Option<String>,
    pub input: Option<String>,
}

impl Figure {
    /// A figure that is an input, read from `path`.
    pub fn input(text: &str, path: &str) -> Self {
        Self {
            text: text.to_owned(),
            pin: None,
            reviewer: None,
            input: Some(path.to_owned()),
        }
    }
}

/// The claims file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimsFile {
    #[serde(default)]
    pub claim: Vec<Claim>,
}

/// One other defensible way of making a choice the model makes.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub id: String,
    #[serde(default)]
    pub systems: Vec<String>,
    #[serde(default)]
    pub choice: String,
    #[serde(default)]
    pub settings: Vec<toml::Value>,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub built: bool,
    /// The index of the setting the published figures are run at, where that
    /// is not what the scenario files carry.
    pub published_case: Option<usize>,
}

/// A combination of listed settings that a reviewer found, kept so it is run
/// and pinned for the claims it names like any other case. A challenge it
/// does not name takes its as-built setting.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combination {
    pub id: String,
    #[serde(default)]
    pub claims: Vec<String>,
    /// Challenge id to the index of the setting it takes.
    #[serde(default)]
    pub settings: BTreeMap<String, usize>,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub source: String,
}

/// A setting a reviewer used that is not on the list, and why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refused {
    pub challenge: String,
    pub setting: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub reason: String,
}

/// The challenges file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChallengesFile {
    #[serde(default)]
    pub challenge: Vec<Challenge>,
    #[serde(default)]
    pub combination: Vec<Combination>,
    #[serde(default)]
    pub refused: Vec<Refused>,
}

/// Read the committed claims file.
pub fn load_claims() -> ClaimsFile {
    parse_claims(&std::fs::read_to_string(root().join("claims/claims.toml")).unwrap())
}

/// Read the committed challenges file.
pub fn load_challenges() -> ChallengesFile {
    parse_challenges(&std::fs::read_to_string(root().join("claims/challenges.toml")).unwrap())
}

/// Parse claims text.
pub fn parse_claims(text: &str) -> ClaimsFile {
    toml::from_str(text).unwrap()
}

/// Parse challenges text.
pub fn parse_challenges(text: &str) -> ChallengesFile {
    toml::from_str(text).unwrap()
}

/// Every key of `grid-adequacy/tests/pins.toml`.
pub fn pin_keys() -> Vec<String> {
    let text = std::fs::read_to_string(root().join("grid-adequacy/tests/pins.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    table.keys().cloned().collect()
}

/// Whether `key` is `prefix` or lies under it (a dot between).
pub fn pin_matches(prefix: &str, key: &str) -> bool {
    key == prefix || (key.starts_with(prefix) && key[prefix.len()..].starts_with('.'))
}

/// Everything wrong with the two lists, one line each, each naming the claim
/// (and the challenge where there is one). Empty when they are well formed.
pub fn refusals(
    claims: &ClaimsFile,
    challenges: &ChallengesFile,
    pin_keys: &[String],
) -> Vec<String> {
    let mut said = Vec::new();
    let known = |id: &str| challenges.challenge.iter().any(|c| c.id == id);
    for claim in &claims.claim {
        let id = &claim.id;
        match claim.kind.as_deref() {
            None => said.push(format!("claim {id}: has no kind")),
            Some(kind @ ("direction" | "central" | "record")) => {
                if kind == "record" && claim.system != "record" {
                    said.push(format!(
                        "claim {id}: is about a future system ({}) but its kind is record; a lone figure is allowed only for the recorded past or an input",
                        claim.system
                    ));
                }
                if kind == "direction" {
                    match claim.holds_if.as_deref().map(Condition::parse) {
                        None => said.push(format!("claim {id}: is a direction with no holds_if")),
                        Some(Err(why)) => said.push(format!("claim {id}: {why}")),
                        Some(Ok(_)) => {}
                    }
                }
                if kind == "central" {
                    said.extend(central_refusals(claim, challenges, pin_keys));
                }
            }
            Some(other) => said.push(format!(
                "claim {id}: kind {other:?} is not direction, central or record (there is no kind range)"
            )),
        }
        if claim.range.is_some() {
            said.push(format!(
                "claim {id}: has a range; no claim is a range, so a figure is a central figure"
            ));
        }
        if !matches!(claim.status.as_str(), "draft" | "published") {
            said.push(format!(
                "claim {id}: status {:?} is neither draft nor published",
                claim.status
            ));
        }
        if claim.pins.is_empty() {
            said.push(format!("claim {id}: has no pins"));
        }
        for prefix in &claim.pins {
            if !pin_keys.iter().any(|key| pin_matches(prefix, key)) {
                said.push(format!(
                    "claim {id}: pin prefix {prefix} matches no key in pins.toml"
                ));
            }
        }
        for name in claim.challenges.iter().chain(claim.not_challenged.keys()) {
            if !known(name) {
                said.push(format!(
                    "claim {id}: challenge {name} is not in the challenges file"
                ));
            }
        }
        for (name, reason) in &claim.not_challenged {
            if claim.challenges.contains(name) {
                said.push(format!(
                    "claim {id}: challenge {name} is both named and excused"
                ));
            }
            if reason.trim().is_empty() {
                said.push(format!(
                    "claim {id}: challenge {name} is excused with no reason"
                ));
            }
        }
        for (name, index) in &claim.own_case {
            let settings = challenges
                .challenge
                .iter()
                .find(|c| &c.id == name)
                .map(|c| c.settings.len());
            if !claim.challenges.contains(name) {
                said.push(format!(
                    "claim {id}: own_case names {name}, which the claim does not name as a challenge"
                ));
            } else if settings.is_some_and(|n| *index >= n) {
                said.push(format!(
                    "claim {id}: own_case {name} = {index} is outside the challenge's settings"
                ));
            }
        }
        if let Some(other) = &claim.also_judged_at_corners_of {
            match claims.claim.iter().find(|c| &c.id == other) {
                None => said.push(format!(
                    "claim {id}: also_judged_at_corners_of names {other}, which is not a claim"
                )),
                Some(found) => {
                    if found.system != claim.system {
                        said.push(format!(
                            "claim {id}: also_judged_at_corners_of {other} is of another system ({})",
                            found.system
                        ));
                    }
                    let sorted = |c: &Claim| {
                        let mut names = c.challenges.clone();
                        names.sort();
                        names
                    };
                    if sorted(found) != sorted(claim) {
                        said.push(format!(
                            "claim {id}: also_judged_at_corners_of {other} does not name the same challenges, so its corners are not this claim's"
                        ));
                    }
                }
            }
        }
        for challenge in &challenges.challenge {
            if challenge.systems.contains(&claim.system)
                && !claim.challenges.contains(&challenge.id)
                && !claim.not_challenged.contains_key(&challenge.id)
            {
                said.push(format!(
                    "claim {id}: challenge {} bears on system {} and the claim neither names nor excuses it",
                    challenge.id, claim.system
                ));
            }
        }
    }
    for challenge in &challenges.challenge {
        if challenge
            .published_case
            .is_some_and(|i| i >= challenge.settings.len())
        {
            said.push(format!(
                "challenge {}: published_case is outside its settings",
                challenge.id
            ));
        }
    }
    for (n, combo) in challenges.combination.iter().enumerate() {
        let id = &combo.id;
        if challenges.combination[..n].iter().any(|c| &c.id == id) {
            said.push(format!("combination {id}: is on the list twice"));
        }
        if combo.claims.is_empty() {
            said.push(format!("combination {id}: names no claim"));
        }
        if combo.source.trim().is_empty() || combo.from.trim().is_empty() {
            said.push(format!(
                "combination {id}: has no source or no `from` (where it came from)"
            ));
        }
        for name in &combo.claims {
            let Some(claim) = claims.claim.iter().find(|c| &c.id == name) else {
                said.push(format!("combination {id}: {name} is not a claim"));
                continue;
            };
            for (challenge_id, index) in &combo.settings {
                let Some(challenge) = challenges.challenge.iter().find(|c| &c.id == challenge_id)
                else {
                    said.push(format!(
                        "combination {id}: challenge {challenge_id} is not in the challenges file"
                    ));
                    continue;
                };
                if *index >= challenge.settings.len() {
                    said.push(format!(
                        "combination {id}: {challenge_id} = {index} is outside the challenge's settings"
                    ));
                    continue;
                }
                if !claim.challenges.contains(challenge_id) {
                    said.push(format!(
                        "combination {id}: claim {name} does not name challenge {challenge_id}"
                    ));
                    continue;
                }
                for measure in measures_of(claim) {
                    let planned = plan(claim, measure, challenges);
                    let slot = planned
                        .iter()
                        .find(|row| &row.challenge == challenge_id)
                        .and_then(|row| row.settings.get(*index))
                        .map(|(_, _, slot)| slot);
                    if matches!(slot, Some(Slot::NotRun(_))) {
                        said.push(format!(
                            "combination {id}: claim {name}, {challenge_id} = {index} is a setting that is not run"
                        ));
                    }
                }
            }
        }
    }
    for entry in &challenges.refused {
        if !challenges.challenge.iter().any(|c| c.id == entry.challenge) {
            said.push(format!(
                "refused {:?}: challenge {} is not in the challenges file",
                entry.setting, entry.challenge
            ));
        }
        if entry.reason.trim().is_empty() {
            said.push(format!(
                "refused {} {:?}: refused with no reason",
                entry.challenge, entry.setting
            ));
        }
    }
    said
}

// ---------------------------------------------------------------------
// The central figure: every number its sentence prints is named, beside
// where it comes from; no bound is printed.
// ---------------------------------------------------------------------

/// The number words a sentence may print, and what they stand for. A number
/// written in words is named like one written in digits.
const NUMBER_WORDS: [(&str, f64); 3] = [("two", 2.0), ("three", 3.0), ("forty", 40.0)];

/// Every number a text prints, as printed: `1,800`, `6.0`, `2050`, `forty`.
/// A percent sign is not part of the number. Digits written against letters
/// (`CO2`) are not numbers.
pub fn numbers_in(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphabetic()) {
            let mut j = i;
            while j < chars.len() {
                let more = chars[j].is_ascii_digit()
                    || ((chars[j] == ',' || chars[j] == '.')
                        && chars.get(j + 1).is_some_and(char::is_ascii_digit));
                if !more {
                    break;
                }
                j += 1;
            }
            found.push(chars[i..j].iter().collect());
            i = j;
        } else if c.is_alphabetic() && (i == 0 || !chars[i - 1].is_alphanumeric()) {
            let mut j = i;
            while j < chars.len() && chars[j].is_alphanumeric() {
                j += 1;
            }
            let word: String = chars[i..j].iter().collect::<String>().to_lowercase();
            if NUMBER_WORDS.iter().any(|(w, _)| *w == word) {
                found.push(word);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

/// The value a printed number stands for, and how many decimals it prints.
fn printed_value(token: &str) -> Option<(f64, usize)> {
    if let Some((_, value)) = NUMBER_WORDS.iter().find(|(w, _)| *w == token) {
        return Some((*value, 0));
    }
    let plain = token.replace(',', "");
    let decimals = plain.split_once('.').map_or(0, |(_, d)| d.len());
    plain.parse().ok().map(|v| (v, decimals))
}

/// Whether `value`, rounded to the digits `token` prints, is `token`.
fn rounds_to(value: f64, token: &str, percent: bool) -> bool {
    let Some((printed, decimals)) = printed_value(token) else {
        return false;
    };
    let value = if percent { value * 100.0 } else { value };
    format!("{value:.decimals$}") == format!("{printed:.decimals$}")
}

/// The sentence of `claim` (split at a full stop and a space) that holds `text`.
fn sentence_with<'a>(claim: &'a Claim, text: &str) -> Option<&'a str> {
    claim.sentence.split(". ").find(|part| part.contains(text))
}

/// Words that put a bound on a figure. "Between" is a bound only before a
/// number or number word ("shared between filling and emptying" is not).
fn bound_in(sentence: &str) -> Option<&'static str> {
    let low = sentence.to_lowercase();
    for phrase in ["at least", "at most", "across every case run"] {
        if low.contains(phrase) {
            return Some(phrase);
        }
    }
    let boundary = |at: usize, len: usize| {
        let before = low[..at].chars().next_back();
        let after = low[at + len..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    };
    if low.match_indices("range").any(|(at, _)| boundary(at, 5)) {
        return Some("range");
    }
    for (at, _) in low.match_indices("between ") {
        let next = &low[at + "between ".len()..];
        if numbers_in(next.split_whitespace().next().unwrap_or("")).len() == 1
            || next.starts_with(|c: char| c.is_ascii_digit())
        {
            return Some("between");
        }
    }
    None
}

/// The first number in the figure the lists record as a reviewer's for a
/// setting of a challenge, for this claim.
fn recorded_reviewer_figure(
    claim: &Claim,
    challenges: &ChallengesFile,
    at: &str,
) -> Result<String, String> {
    let (challenge_id, index) = at
        .rsplit_once('.')
        .and_then(|(c, i)| i.parse::<usize>().ok().map(|i| (c, i)))
        .ok_or_else(|| format!("{at:?} is not <challenge>.<setting index>"))?;
    let challenge = challenges
        .challenge
        .iter()
        .find(|c| c.id == challenge_id)
        .filter(|_| claim.challenges.iter().any(|n| n == challenge_id))
        .ok_or_else(|| format!("the claim names no challenge {challenge_id}"))?;
    let note = not_run(claim, None, challenge, index)
        .filter(|note| !note.reviewers.is_empty())
        .ok_or_else(|| format!("the lists record no reviewer's figure at {at}"))?;
    numbers_in(note.reviewers)
        .into_iter()
        .find(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit()) && !t.contains(','))
        .ok_or_else(|| format!("the reviewer's figure at {at} has no number"))
}

/// Everything wrong with a central claim, one line each.
fn central_refusals(
    claim: &Claim,
    challenges: &ChallengesFile,
    pin_keys: &[String],
) -> Vec<String> {
    let id = &claim.id;
    let mut said = Vec::new();
    if claim.holds_if.is_some() {
        said.push(format!(
            "claim {id}: a central claim has a pass mark (holds_if); it has none"
        ));
    }
    if let Some(phrase) = bound_in(&claim.sentence) {
        said.push(format!(
            "claim {id}: the sentence puts a bound on the figure ({phrase:?}); a central claim names none"
        ));
    }
    let named: Vec<String> = claim
        .figure
        .iter()
        .filter_map(|f| numbers_in(&f.text).into_iter().next())
        .collect();
    for token in numbers_in(&claim.sentence) {
        if !named.contains(&token) {
            said.push(format!(
                "claim {id}: the sentence prints {token}, which no figure names"
            ));
        }
    }
    for figure in &claim.figure {
        let text = &figure.text;
        let sources = [&figure.pin, &figure.reviewer, &figure.input]
            .iter()
            .filter(|s| s.is_some())
            .count();
        if sources != 1 {
            said.push(format!(
                "claim {id}: figure {text}: needs exactly one source (pin, reviewer or input)"
            ));
        }
        let Some(sentence) = sentence_with(claim, text) else {
            said.push(format!(
                "claim {id}: figure {text}: its text is not in the sentence"
            ));
            continue;
        };
        if let Some(pin) = &figure.pin
            && !pin_keys.iter().any(|key| key == pin)
        {
            said.push(format!(
                "claim {id}: figure {text}: pin {pin} is not a key in pins.toml"
            ));
        }
        if let Some(path) = &figure.input
            && !root().join(path).is_file()
        {
            said.push(format!(
                "claim {id}: figure {text}: input {path} is not a file in the repository"
            ));
        }
        if let Some(at) = &figure.reviewer {
            if !sentence.to_lowercase().contains("reviewer") {
                said.push(format!(
                    "claim {id}: figure {text}: is a reviewer's but its sentence does not say it is a reviewer's"
                ));
            }
            match recorded_reviewer_figure(claim, challenges, at) {
                Err(why) => said.push(format!("claim {id}: figure {text}: {why}")),
                Ok(recorded) => {
                    let token = numbers_in(text).into_iter().next().unwrap_or_default();
                    let value = recorded.parse::<f64>().unwrap_or(f64::NAN);
                    if !rounds_to(value, &token, text.trim_end().ends_with('%')) {
                        said.push(format!(
                            "claim {id}: figure {text}: the recorded reviewer's figure is {recorded}, which does not round to it"
                        ));
                    }
                }
            }
        }
    }
    said
}

/// Every central figure that is not its pin rounded to the digits printed.
/// `read` gives a pin's value.
pub fn figure_faults(claims: &ClaimsFile, read: &dyn Fn(&str) -> f64) -> Vec<String> {
    let mut said = Vec::new();
    for claim in claims
        .claim
        .iter()
        .filter(|c| c.kind.as_deref() == Some("central"))
    {
        for figure in &claim.figure {
            let Some(pin) = &figure.pin else { continue };
            let value = read(pin);
            let token = numbers_in(&figure.text)
                .into_iter()
                .next()
                .unwrap_or_default();
            if !rounds_to(value, &token, figure.text.trim_end().ends_with('%')) {
                said.push(format!(
                    "claim {}: figure {} is not the pin {pin} ({value}) rounded to the digits printed",
                    claim.id, figure.text
                ));
            }
        }
    }
    said
}

// ---------------------------------------------------------------------
// The pass mark (mark 5) and the corners (mark 3), as plain functions of
// the numbers. They read no file and run no model.
// ---------------------------------------------------------------------

/// What a direction claim asks of a result (its `holds_if`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Condition {
    /// The result equals the figure.
    Equals(f64),
    /// The result is above the figure.
    Above(f64),
    /// The result is below the figure.
    Below(f64),
    /// The result lies between the two figures, ends included.
    Between(f64, f64),
}

impl Condition {
    /// Read a `holds_if` text: "equals 40", "above 38 on both measures",
    /// "below 1,800", "lies between 0.3 and 0.9".
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim().replace(',', "");
        let text = text.strip_suffix(" on both measures").unwrap_or(&text);
        let number = |word: &str| {
            word.trim()
                .parse::<f64>()
                .map_err(|_| format!("holds_if {text:?}: {word:?} is not a number"))
        };
        if let Some(rest) = text.strip_prefix("equals ") {
            Ok(Self::Equals(number(rest)?))
        } else if let Some(rest) = text.strip_prefix("above ") {
            Ok(Self::Above(number(rest)?))
        } else if let Some(rest) = text.strip_prefix("below ") {
            Ok(Self::Below(number(rest)?))
        } else if let Some(rest) = text.strip_prefix("lies between ") {
            let (low, high) = rest
                .split_once(" and ")
                .ok_or_else(|| format!("holds_if {text:?}: no \"and\""))?;
            Ok(Self::Between(number(low)?, number(high)?))
        } else {
            Err(format!(
                "holds_if {text:?} is not equals, above, below or lies between"
            ))
        }
    }

    /// Whether `value` meets the condition.
    pub fn holds(&self, value: f64) -> bool {
        match *self {
            Self::Equals(x) => value == x,
            Self::Above(x) => value > x,
            Self::Below(x) => value < x,
            Self::Between(low, high) => value >= low && value <= high,
        }
    }
}

/// One challenge as the corners see it: its name, the index of its as-built
/// setting, and every setting that has a result (the as-built one included,
/// with the claim's own-case result).
pub struct Candidates {
    pub challenge: String,
    pub as_built: usize,
    pub results: Vec<(usize, f64)>,
}

/// The setting each challenge takes at a corner: the one whose one-at-a-time
/// result was highest (or lowest). A tie goes to the as-built setting.
pub fn corner_picks(candidates: &[Candidates], highest: bool) -> Vec<(String, usize)> {
    candidates
        .iter()
        .map(|c| {
            let own = c
                .results
                .iter()
                .find(|(index, _)| *index == c.as_built)
                .map(|(_, value)| *value);
            let mut best = (c.as_built, own);
            for (index, value) in &c.results {
                let better = match best.1 {
                    None => true,
                    Some(held) => {
                        if highest {
                            *value > held
                        } else {
                            *value < held
                        }
                    }
                };
                if better {
                    best = (*index, Some(*value));
                }
            }
            (c.challenge.clone(), best.0)
        })
        .collect()
}

/// How a claim stands after its runs.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Every result met the pass mark.
    Passes,
    /// These results broke it, each as "label: value".
    Fails(Vec<String>),
    /// A central figure: no pass mark, so neither holds nor fails.
    Central,
    /// A figure about the recorded past: no challenge, no pass mark.
    Record,
}

/// Judge a claim from its labelled results, one list per measure (the own
/// case, every setting run, both corners).
pub fn judge(claim: &Claim, measures: &[Vec<(String, f64)>]) -> Verdict {
    let all = || measures.iter().flatten();
    match claim.kind.as_deref() {
        Some("record") => Verdict::Record,
        Some("direction") => {
            let Some(Ok(condition)) = claim.holds_if.as_deref().map(Condition::parse) else {
                return Verdict::Fails(vec!["holds_if cannot be read".to_owned()]);
            };
            fails_unless(all(), |v| condition.holds(v))
        }
        Some("central") => Verdict::Central,
        _ => Verdict::Fails(vec!["the claim has no kind".to_owned()]),
    }
}

fn fails_unless<'a>(
    results: impl Iterator<Item = &'a (String, f64)>,
    meets: impl Fn(f64) -> bool,
) -> Verdict {
    let broken: Vec<String> = results
        .filter(|(_, v)| !meets(*v))
        .map(|(label, v)| format!("{label}: {v}"))
        .collect();
    if broken.is_empty() {
        Verdict::Passes
    } else {
        Verdict::Fails(broken)
    }
}

// ---------------------------------------------------------------------
// The plan: for each claim and measure, which settings are as built, which
// are run and which are left unrun (mark 4), and the pin keys (mark 6).
// ---------------------------------------------------------------------

/// A setting that is not run, why, and the way it would push the figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotRun {
    pub reason: &'static str,
    pub push: &'static str,
    /// The fourth review's own figures for this setting, printed beside it as
    /// the reviewer's and not ours. Empty where the reviewer ran none.
    pub reviewers: &'static str,
}

/// What becomes of one setting of a challenge for one claim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
    /// The setting the claim's own case already carries.
    AsBuilt,
    /// Run, on its own, from the own case.
    Run,
    /// Left unrun.
    NotRun(NotRun),
}

/// One named challenge of a claim, setting by setting.
#[derive(Debug, Clone, PartialEq)]
pub struct RowPlan {
    pub challenge: String,
    pub choice: String,
    pub as_built: usize,
    /// Index, its words, and what becomes of it.
    pub settings: Vec<(usize, String, Slot)>,
}

/// The names of a claim's measures: one (`None`), or two for the claim that
/// is tested on two measures.
pub fn measures_of(claim: &Claim) -> Vec<Option<&'static str>> {
    if claim.id == "ccc2050-backup-exceeds-published" {
        vec![Some("no_shortfall"), Some("at_standard")]
    } else {
        vec![None]
    }
}

/// The index of the setting marked "(as built)" in a challenge's own words.
pub fn as_built_mark(challenge: &Challenge) -> Option<usize> {
    challenge
        .settings
        .iter()
        .position(|s| setting_label(s).contains("as built)"))
}

/// The setting the scenario files of a system carry. The mark in the list
/// comes first. Where the list marks none, this table says (a test reads each
/// against the files; the lists have no words for these yet).
pub fn files_carry(system: &str, challenge: &Challenge) -> Option<usize> {
    if let Some(index) = as_built_mark(challenge) {
        return Some(index);
    }
    let index = match (system, challenge.id.as_str()) {
        ("ccc2050", "store-rule") => 0,
        ("ccc2050" | "cp2030", "nuclear-minimum") => 2,
        ("ccc2050", "cables") => 2,
        ("ccc2050", "electrolysis") => 1,
        ("cp2030", "store-rule") => 2,
        ("cp2030", "trade-in-surplus") => 1,
        ("royal-society", "store-efficiency") => 1,
        (
            "ccc2050" | "cp2030",
            "vehicle-charging" | "heat-pump-performance" | "zone-order" | "flow-rule",
        )
        | ("stability", "store-rule") => 0,
        _ => return None,
    };
    Some(index)
}

/// The index of the setting a claim's own case takes for a challenge: the
/// claim's own_case, then the challenge's published_case, then what the
/// files carry.
pub fn own_index(claim: &Claim, challenge: &Challenge) -> Option<usize> {
    claim
        .own_case
        .get(&challenge.id)
        .copied()
        .or(challenge.published_case)
        .or_else(|| files_carry(&claim.system, challenge))
}

/// The own case of a system's claims for a challenge, read from the lists
/// (a test holds the claims of one system to agree).
pub fn own_for_system(system: &str, challenge: &str) -> Option<usize> {
    let (claims, challenges) = (load_claims(), load_challenges());
    let challenge = challenges.challenge.iter().find(|c| c.id == challenge)?;
    let claim = claims
        .claim
        .iter()
        .find(|c| c.system == system && c.challenges.contains(&challenge.id))?;
    own_index(claim, challenge)
}

macro_rules! fourth {
    ($figures:literal) => {
        concat!(
            "The fourth review's figures, the reviewer's and not ours: ",
            $figures
        )
    };
}

const CYCLING_REASON: &str = "The design record's rule (ADR-6 amendment of 20 December 2026) is that no capacity figure is quoted under the cycling rule, so the engine refuses a capacity requirement under it and the setting is not run on this measure.";
const CYCLING_PUSH: &str =
    "Up: a store emptied on a small deficit is not there for the shortage (third review C2).";

/// The cycling rule on a backup measure, with the reviewer's figures for it.
fn cycling_refused(measure: Option<&str>) -> NotRun {
    NotRun {
        reason: CYCLING_REASON,
        push: CYCLING_PUSH,
        reviewers: match measure {
            Some("at_standard") => fourth!(
                "with the engine's refusal lifted in its own copy, the fleet at the standard is 111 GW in the own case, 174 GW at the page's highest corner and 83 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it."
            ),
            _ => fourth!(
                "with the engine's refusal lifted in its own copy, the backup for no shortfall is 149 GW in the own case, 211 GW at the page's highest corner and 91 GW at its lowest (the corners the page had before this pass). We have not run it, and the design record does not let us quote it."
            ),
        },
    }
}

/// What the reviewer found for NESO's electrolysers on one of the three
/// Clean Power 2030 measures (index 1: all in England and Wales, 2: sited by
/// share of demand, 3: wherever the surplus is).
fn electrolysis_2030(claim_id: &str, index: usize) -> &'static str {
    match (claim_id, index) {
        ("cp2030-wind-thrown-away-2024-wires", 1) => fourth!(
            "2024 wires, all in England and Wales: 51.816 TWh a year in the own case (53.297 without) and 40.895 at the page's old lowest corner (41.333 without)."
        ),
        ("cp2030-wind-thrown-away-2024-wires", 2) => fourth!(
            "2024 wires, sited by share of demand: 50.389 TWh a year in the own case (53.297 without) and 39.684 at the page's old lowest corner (41.333 without)."
        ),
        ("cp2030-wind-thrown-away-2024-wires", _) => fourth!(
            "2024 wires, wherever the surplus is (an upper bound on the electrolysers' effect): 38.397 TWh a year in the own case (53.297 without) and 26.445 at the page's old lowest corner (41.333 without)."
        ),
        ("cp2030-wind-thrown-away-planned-wires", 1) => fourth!(
            "planned wires, all in England and Wales: 37.712 TWh a year in the own case (40.990 without) and 15.535 at the page's old lowest corner (17.902 without)."
        ),
        ("cp2030-wind-thrown-away-planned-wires", 2) => fourth!(
            "planned wires, sited by share of demand: 36.954 TWh a year in the own case (40.990 without) and 15.227 at the page's old lowest corner (17.902 without)."
        ),
        ("cp2030-wind-thrown-away-planned-wires", _) => fourth!(
            "planned wires, wherever the surplus is (an upper bound on the electrolysers' effect): 26.164 TWh a year in the own case (40.990 without) and 9.489 at the page's old lowest corner (17.902 without)."
        ),
        ("cp2030-wind-thrown-away-no-internal-limits", _) => fourth!(
            "no limits inside Britain, one zone so siting does not arise: 19.553 TWh a year in the own case (26.709 without) and 9.171 at the page's old lowest corner (12.923 without)."
        ),
        ("cp2030-planned-wires-recover-part", 1) => fourth!(
            "share recovered 0.4372 in the own case (0.4629 without), 0.2569 at the page's old lowest-share corner (0.2717 without) and 0.8781 at its highest-share corner (0.8966 without), all in England and Wales."
        ),
        ("cp2030-planned-wires-recover-part", 2) => fourth!(
            "share recovered 0.4357 in the own case (0.4629 without), 0.2577 at the page's old lowest-share corner (0.2717 without) and 0.8835 at its highest-share corner (0.8966 without), sited by share of demand."
        ),
        ("cp2030-planned-wires-recover-part", _) => fourth!(
            "share recovered 0.6492 in the own case (0.4629 without), 0.3598 at the page's old lowest-share corner (0.2717 without) and 1.0839 at its highest-share corner (0.8966 without), wherever the surplus is: an upper bound, and more than all of it."
        ),
        _ => "",
    }
}

/// Why a setting is left unrun for a claim's measure, if it is.
pub fn not_run(
    claim: &Claim,
    measure: Option<&str>,
    challenge: &Challenge,
    index: usize,
) -> Option<NotRun> {
    match (claim.id.as_str(), challenge.id.as_str(), index) {
        (
            "ccc2050-backup-exceeds-published"
            | "ccc2050-backup-no-shortfall"
            | "ccc2050-backup-at-standard",
            "store-rule",
            2,
        ) => Some(cycling_refused(match claim.id.as_str() {
            "ccc2050-backup-at-standard" => Some("at_standard"),
            _ => measure,
        })),
        ("rs-store-size", "store-power", 1) => Some(NotRun {
            reason: "The file format has one rating for charging and for discharging; separate ratings need a change to the scenario schema and the store code (the challenges file marks this one not built).",
            push: "Up: with electrolysers below 100 GW and turbines at 100 GW the store has to be larger. The third review found no size that serves all demand at those ratings on the files of its day; the fourth review, re-running the store rule outside the engine on the current files, found a size at each rating from 89 down to 58 GW. We have not run it.",
            reviewers: fourth!(
                "43.1 TWh at 89 GW of electrolysers, 43.3 at 80 GW, 43.8 at 70 GW and 45.4 at 58 GW, turbines at 100 GW, against 42.9 at 100 GW. They come from a re-run of the store rule outside the engine, which gave 42.907 against the engine's 42.912 in the own case."
            ),
        }),
        ("rs-store-size", "wind-lift", 1) => Some(NotRun {
            reason: "The Royal Society files name no yearly energy or load factor for the wind to be scaled to, so there is nothing to scale to: scaled to its own yearly energy, the file is the file.",
            push: "None: it is the as-built case.",
            reviewers: "",
        }),
        ("rs-store-size", "store-unit", 1) => Some(NotRun {
            reason: "The engine splits the round trip evenly and has no separate legs; a store sized in hydrogen needs separate legs in the store code.",
            push: "Up: the reviewer found the same store larger when counted in hydrogen.",
            reviewers: fourth!(
                "50.2 TWh of hydrogen for the own case's 42.9 with 0.74 in and 0.54 out (49.1 TWh with 0.74 in and 0.55 out). They come from a re-run of the store rule outside the engine."
            ),
        }),
        ("gb2050-largest-loss", "response-counted", 1) => Some(NotRun {
            reason: "The 2019 holdings (fast frequency response, primary and secondary response) contain no Dynamic Containment, so counting Dynamic Containment only counts nothing on them.",
            push: "Down or none: counting nothing can only lower the loss survived.",
            reviewers: fourth!(
                "counting no response at all gives 638.4 MW at the as-built damping, 54.9 MW at none and 869.8 MW at 2.5 %/Hz, against 1,620.5 MW in the own case."
            ),
        }),
        (id, "electrolysis-2030", i) if id.starts_with("cp2030") => Some(NotRun {
            reason: "The engine has surplus-only electrolysers on its one-zone path only, and the multi-zone path the claims are run on refuses an electrolysis load, even on a one-zone file. The no-limits file is one zone, but the one-zone path does not take the import rule the pinned own case uses, so running it there would be a different case and new plumbing, not the pinned own case with one setting changed. NESO's electrolysers are therefore left out of the three files, as their headers say, and the setting is not run.",
            push: "Down: electrolysers take surplus that would otherwise be thrown away, so every figure here would be lower and the share recovered would move with where they sit.",
            reviewers: electrolysis_2030(id, i),
        }),
        _ if !challenge.built => Some(NotRun {
            reason: "The challenges file marks this challenge as not built.",
            push: "Not known.",
            reviewers: "",
        }),
        _ => None,
    }
}

/// Whether a challenge bears on a measure of a claim at all. Reserve enters
/// only the measure counting unit breakdowns; for the other measure it has no row.
pub fn bears_on_measure(measure: Option<&str>, challenge_id: &str) -> bool {
    !(challenge_id == "reserve" && measure == Some("no_shortfall"))
}

/// The number a setting stands for: the setting itself where the list gives a
/// number, or the number its words start with ("0.9297: NESO's factor ...").
pub fn setting_number(challenge: &str, index: usize) -> f64 {
    let file = load_challenges();
    let found = file
        .challenge
        .iter()
        .find(|c| c.id == challenge)
        .unwrap_or_else(|| panic!("no challenge {challenge}"));
    let value = &found.settings[index];
    value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
        .unwrap_or_else(|| {
            let words = setting_label(value);
            words
                .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("{challenge}[{index}] {words:?} starts with no number"))
        })
}

/// A setting's words.
pub fn setting_label(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The plan for one measure of one claim: one row per named challenge.
pub fn plan(claim: &Claim, measure: Option<&str>, challenges: &ChallengesFile) -> Vec<RowPlan> {
    claim
        .challenges
        .iter()
        .filter(|name| bears_on_measure(measure, name))
        .filter_map(|name| {
            let challenge = challenges.challenge.iter().find(|c| &c.id == name)?;
            let built = own_index(claim, challenge)?;
            let settings = challenge
                .settings
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let slot = if index == built {
                        Slot::AsBuilt
                    } else if let Some(note) = not_run(claim, measure, challenge, index) {
                        Slot::NotRun(note)
                    } else {
                        Slot::Run
                    };
                    (index, setting_label(value), slot)
                })
                .collect();
            Some(RowPlan {
                challenge: name.clone(),
                choice: challenge.choice.clone(),
                as_built: built,
                settings,
            })
        })
        .collect()
}

/// The pin key for a result of a claim (mark 6): `claims.<id>.<tail>`, with
/// the measure's name between them for a claim with two measures.
pub fn key(claim_id: &str, measure: Option<&str>, tail: &str) -> String {
    match measure {
        Some(measure) => format!("claims.{claim_id}.{measure}.{tail}"),
        None => format!("claims.{claim_id}.{tail}"),
    }
}

// ---------------------------------------------------------------------
// The outcome of one measure of one claim: the own case, each setting on
// its own, and the two corners. Built the same way by the runs (which
// measure) and by the page (which reads the pins).
// ---------------------------------------------------------------------

/// What the one-at-a-time run of a setting gave.
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// The own case itself.
    AsBuilt,
    /// A result.
    Result(f64),
    /// Not run.
    NotRun(NotRun),
}

/// One setting's row.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingOutcome {
    pub index: usize,
    pub label: String,
    pub state: State,
}

/// One challenge's rows.
#[derive(Debug, Clone, PartialEq)]
pub struct RowOutcome {
    pub challenge: String,
    pub choice: String,
    pub as_built: usize,
    pub settings: Vec<SettingOutcome>,
}

/// A corner: the setting each challenge took, and the result.
#[derive(Debug, Clone, PartialEq)]
pub struct Corner {
    pub picks: Vec<(String, usize)>,
    pub value: f64,
    /// Whether a run was made: false when every pick is the own case, so the
    /// corner is the own case and nothing further was run.
    pub ran: bool,
}

/// The cases of another claim's two corners, with this claim's result at each
/// (mark 3 as changed on 21 December 2026, `also_judged_at_corners_of`).
#[derive(Debug, Clone, PartialEq)]
pub struct AlsoCorners {
    pub other: String,
    pub highest: Corner,
    pub lowest: Corner,
}

/// Work out a claim's result at the corners of another claim. `other` is that
/// claim's outcome; `own` is this claim's own-case result; `ask` gives the
/// result for the picks that are not the own case (asked only when the other
/// claim's corner was itself a run).
pub fn also_corners(
    other_id: &str,
    other: &Outcome,
    own: f64,
    ask: &mut CornerAsk<'_>,
) -> AlsoCorners {
    let mut at = |highest: bool, corner: &Corner| {
        let picks: Vec<(String, usize)> = corner.picks.clone();
        if !corner.ran {
            return Corner {
                picks,
                value: own,
                ran: false,
            };
        }
        let changed: Vec<(String, usize)> = picks
            .iter()
            .zip(&other.rows)
            .filter(|((_, index), row)| *index != row.as_built)
            .map(|(pick, _)| pick.clone())
            .collect();
        Corner {
            value: ask(highest, &changed),
            picks,
            ran: true,
        }
    };
    AlsoCorners {
        other: other_id.to_owned(),
        highest: at(true, &other.highest),
        lowest: at(false, &other.lowest),
    }
}

/// One measure of one claim, whole.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub measure: Option<&'static str>,
    pub own: f64,
    pub rows: Vec<RowOutcome>,
    pub highest: Corner,
    pub lowest: Corner,
    /// The results at another claim's corners, for a claim that is also
    /// judged there.
    pub also: Option<AlsoCorners>,
    /// The combinations a reviewer found that name this claim, each run.
    pub combinations: Vec<CombinationResult>,
}

/// One named combination, run for one measure of one claim.
#[derive(Debug, Clone, PartialEq)]
pub struct CombinationResult {
    pub id: String,
    pub settings: Vec<(String, usize)>,
    pub value: f64,
}

/// The combinations of the challenges file that name a claim, in file order.
pub fn combinations_of<'a>(claim: &Claim, challenges: &'a ChallengesFile) -> Vec<&'a Combination> {
    challenges
        .combination
        .iter()
        .filter(|c| c.claims.contains(&claim.id))
        .collect()
}

impl Outcome {
    /// Every result, labelled: the own case, each setting run, both corners.
    pub fn labelled(&self) -> Vec<(String, f64)> {
        let mut all = vec![("own case".to_owned(), self.own)];
        for row in &self.rows {
            for setting in &row.settings {
                if let State::Result(value) = setting.state {
                    all.push((format!("{} = {}", row.challenge, setting.label), value));
                }
            }
        }
        all.push(("corner, highest".to_owned(), self.highest.value));
        all.push(("corner, lowest".to_owned(), self.lowest.value));
        for combo in &self.combinations {
            all.push((format!("combination {}", combo.id), combo.value));
        }
        if let Some(also) = &self.also {
            all.push((
                format!("corner of {}, highest", also.other),
                also.highest.value,
            ));
            all.push((
                format!("corner of {}, lowest", also.other),
                also.lowest.value,
            ));
        }
        all
    }
}

/// What a corner is asked: whether it is the highest, and its settings.
pub type CornerAsk<'a> = dyn FnMut(bool, &[(String, usize)]) -> f64 + 'a;

/// Build an outcome. `own` is the own-case result; `one` gives the result of
/// one challenge set to one setting (asked only for settings the plan runs);
/// `corner` gives the result with every challenge at the picks (asked only
/// when a pick is not as built; told whether it is the highest corner).
pub fn outcome(
    claim: &Claim,
    measure: Option<&'static str>,
    challenges: &ChallengesFile,
    own: f64,
    one: &mut dyn FnMut(&str, usize) -> f64,
    corner: &mut CornerAsk<'_>,
) -> Outcome {
    let mut rows = Vec::new();
    let mut candidates = Vec::new();
    for row in plan(claim, measure, challenges) {
        let mut settings = Vec::new();
        let mut results = vec![(row.as_built, own)];
        for (index, label, slot) in &row.settings {
            let state = match slot {
                Slot::AsBuilt => State::AsBuilt,
                Slot::NotRun(note) => State::NotRun(*note),
                Slot::Run => {
                    let value = one(&row.challenge, *index);
                    results.push((*index, value));
                    State::Result(value)
                }
            };
            settings.push(SettingOutcome {
                index: *index,
                label: label.clone(),
                state,
            });
        }
        candidates.push(Candidates {
            challenge: row.challenge.clone(),
            as_built: row.as_built,
            results,
        });
        rows.push(RowOutcome {
            challenge: row.challenge,
            choice: row.choice,
            as_built: row.as_built,
            settings,
        });
    }
    let mut at_corner = |highest: bool| {
        let picks = corner_picks(&candidates, highest);
        let all_as_built = picks
            .iter()
            .zip(&rows)
            .all(|((_, index), row)| *index == row.as_built);
        let value = if all_as_built {
            own
        } else {
            corner(highest, &picks)
        };
        Corner {
            picks,
            value,
            ran: !all_as_built,
        }
    };
    let highest = at_corner(true);
    let lowest = at_corner(false);
    Outcome {
        measure,
        own,
        rows,
        highest,
        lowest,
        also: None,
        combinations: Vec::new(),
    }
}

// ---------------------------------------------------------------------
// Running a claim: every measure, its own case, each setting one at a time
// and both corners, each result handed to `pin` under its key (mark 6).
// ---------------------------------------------------------------------

/// A case: the index of the setting each challenge takes. A challenge not in
/// the map takes its as-built setting.
pub type Case = BTreeMap<String, usize>;

/// Work out and pin every result of one claim. `measure` gives the result
/// of one named measure for a case; `pin` is told each key and result.
pub fn run_claim(
    claim: &Claim,
    challenges: &ChallengesFile,
    measure: &mut dyn FnMut(Option<&'static str>, &Case) -> f64,
    pin: &mut dyn FnMut(&str, f64),
) -> Vec<Outcome> {
    let measure = std::cell::RefCell::new(measure);
    let mut outcomes = Vec::new();
    for name in measures_of(claim) {
        let own = (measure.borrow_mut())(name, &Case::new());
        pin(&key(&claim.id, name, "own_case"), own);
        let mut one_at_a_time = Vec::new();
        let mut corners = Vec::new();
        let found = {
            let mut one = |challenge: &str, index: usize| {
                let mut case = Case::new();
                case.insert(challenge.to_owned(), index);
                let value = (measure.borrow_mut())(name, &case);
                one_at_a_time.push((format!("{challenge}.{index}"), value));
                value
            };
            let mut corner = |_highest: bool, picks: &[(String, usize)]| {
                let case: Case = picks
                    .iter()
                    .filter(|(name, index)| {
                        let own = challenges
                            .challenge
                            .iter()
                            .find(|c| &c.id == name)
                            .and_then(|c| own_index(claim, c));
                        own != Some(*index)
                    })
                    .cloned()
                    .collect();
                let value = (measure.borrow_mut())(name, &case);
                corners.push(value);
                value
            };
            outcome(claim, name, challenges, own, &mut one, &mut corner)
        };
        for (tail, value) in &one_at_a_time {
            pin(&key(&claim.id, name, tail), *value);
        }
        pin(&key(&claim.id, name, "corner_highest"), found.highest.value);
        pin(&key(&claim.id, name, "corner_lowest"), found.lowest.value);
        let mut found = found;
        for combo in combinations_of(claim, challenges) {
            let case: Case = combo.settings.clone();
            let value = (measure.borrow_mut())(name, &case);
            pin(
                &key(&claim.id, name, &format!("combination.{}", combo.id)),
                value,
            );
            found.combinations.push(CombinationResult {
                id: combo.id.clone(),
                settings: combo
                    .settings
                    .iter()
                    .map(|(n, i)| (n.clone(), *i))
                    .collect(),
                value,
            });
        }
        outcomes.push(found);
    }
    outcomes
}
