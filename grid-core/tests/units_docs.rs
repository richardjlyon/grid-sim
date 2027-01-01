//! F-32: the documentation of `units.rs` says what the unit types
//! guarantee and what they do not, with a doc-test for each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn module_docs() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/units.rs");
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .take_while(|l| l.starts_with("//!") || l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of the section that starts at `heading`, up to the next
/// `//! #` heading.
fn section(docs: &str, heading: &str) -> String {
    let after = docs
        .split(heading)
        .nth(1)
        .unwrap_or_else(|| panic!("the module docs have no section {heading:?}"));
    after
        .lines()
        .skip(1)
        .take_while(|l| !l.starts_with("//! #"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_docs_say_what_the_types_guarantee_with_a_doc_test() {
    let docs = module_docs();
    let guaranteed = section(&docs, "//! # What the types guarantee");
    assert!(guaranteed.contains("gigawatt-hours"), "{guaranteed}");
    assert!(guaranteed.contains("public interface"), "{guaranteed}");
    assert!(guaranteed.contains("compile_fail"), "needs a doc-test");
}

#[test]
fn the_docs_say_what_the_types_do_not_guarantee_with_a_doc_test() {
    let docs = module_docs();
    let not_guaranteed = section(&docs, "//! # What the types do not guarantee");
    assert!(not_guaranteed.contains("PerUnit"), "{not_guaranteed}");
    assert!(
        not_guaranteed.contains("between 0 and 1"),
        "{not_guaranteed}"
    );
    assert!(
        not_guaranteed.contains("scenario validation"),
        "{not_guaranteed}"
    );
    assert!(
        not_guaranteed.contains("```\n//! use grid_core::units::PerUnit"),
        "needs a doc-test that runs"
    );
}
