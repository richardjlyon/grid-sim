//! Headers must not say what the code no longer does (third blind review, R3-n1).
//!
//! 1. The 2024 scenario's header quotes no result digest. The digest is
//!    pinned in `grid-adequacy/tests/pins.toml` (`gb2024.result_digest`),
//!    which a test checks against the run; a second copy in a comment went
//!    stale.
//! 2. `data/reference/fes-pathway.toml` says of oil, waste and hydrogen
//!    turbines what `grid-core/src/inertia.rs` does: synchronous, H = 4.0 s.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The comment block that opens a line like `# oil <- ...`, up to the next
/// blank comment line.
fn paragraph<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text
        .find(&format!("\n# {name} <-"))
        .unwrap_or_else(|| panic!("no paragraph for {name}"));
    let rest = &text[start + 1..];
    let end = rest.find("\n#\n").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn the_2024_scenario_header_quotes_no_result_digest() {
    let text = read("scenarios/gb-2024-reference.toml");
    for line in text.lines().take_while(|l| l.starts_with('#')) {
        let has_hex_run = line
            .split(|c: char| !c.is_ascii_hexdigit())
            .any(|w| w.len() >= 8 && w.chars().any(|c| c.is_ascii_digit()));
        assert!(!has_hex_run, "header quotes a digest: {line}");
    }
}

#[test]
fn the_fes_file_says_oil_waste_and_hydrogen_plant_are_synchronous() {
    let text = read("data/reference/fes-pathway.toml");
    for name in ["oil", "waste", "hydrogen_turbine"] {
        let p = paragraph(&text, name);
        assert!(
            !p.contains("non-synchronous"),
            "{name}: still says non-synchronous:\n{p}"
        );
        assert!(
            p.contains("synchronous") && p.contains("4.0 s"),
            "{name}: does not say synchronous, 4.0 s:\n{p}"
        );
    }
}

/// R3-C3: the headers of the three- and five-zone files said the file leaves
/// the flow rule at its default, but each sets `flow_signal = "joint"`.
#[test]
fn no_scenario_header_says_the_flow_rule_is_left_at_its_default_when_the_file_sets_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut checked = 0;
    for entry in std::fs::read_dir(root.join("scenarios")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let sets_it = text
            .lines()
            .any(|l| l.trim_start().starts_with("flow_signal"));
        if !sets_it {
            continue;
        }
        checked += 1;
        for line in text.lines().filter(|l| l.starts_with('#')) {
            assert!(
                !line.contains("stays at the DEFAULT"),
                "{}: {line}",
                path.display()
            );
        }
    }
    assert!(
        checked >= 5,
        "found only {checked} files that set a flow rule"
    );
    for file in ["gb-2024-3zone", "gb-2024-5zone"] {
        let text = read(&format!("scenarios/{file}.toml"));
        let header: String = text
            .lines()
            .take_while(|l| !l.starts_with("schema_version"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            header.contains("flow_signal = \"joint\""),
            "{file}: the header does not say the file sets flow_signal = \"joint\""
        );
    }
}
