//! F-07, F-08, F-09, F-26: a price, a capture price, a cost stack and a
//! cost per MWh are offered only for a scenario on the written list of
//! files that have a check against 2024 prices.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use grid_adequacy::{
    PriceCheckedScenarios, load_pricing_inputs, load_run_inputs, offer_prices, price_run,
    price_run_unvalidated, run,
};
use grid_core::GridError;
use grid_core::scenario::Scenario;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn scenario(file: &str) -> Scenario {
    Scenario::load(&root().join("scenarios").join(file)).unwrap()
}

#[test]
fn the_list_names_each_scenario_and_the_check_it_rests_on() {
    let list = PriceCheckedScenarios::built_in().unwrap();
    assert_eq!(list.names(), vec!["GB-2024-reference"]);
    for entry in list.entries() {
        let file = entry.check.split_whitespace().next().unwrap();
        assert!(
            root().join(file).exists(),
            "the check {file} named for {} is not a file",
            entry.name
        );
        assert!(!entry.what_it_checks.is_empty());
    }
}

#[test]
fn a_pathway_scenario_is_refused_a_price_and_the_reason_is_given() {
    for file in [
        "ccc-cb7-bp-2050.toml",
        "fes2025-ee-2035.toml",
        "royal-society-37y-lean.toml",
    ] {
        let err = offer_prices(&scenario(file)).unwrap_err();
        assert!(
            matches!(err, GridError::PriceNotOffered { .. }),
            "{file}: {err:?}"
        );
        let text = err.to_string();
        assert!(
            text.contains("no check against outturn exists for this file"),
            "{text}"
        );
        assert!(text.contains(&scenario(file).name), "{text}");
    }
}

#[test]
fn the_checked_reference_scenario_is_offered_prices_and_gives_the_same_numbers() {
    let scenario = scenario("gb-2024-reference.toml");
    let proof = offer_prices(&scenario).unwrap();
    let inputs = load_run_inputs(&scenario, &root()).unwrap();
    let pricing =
        load_pricing_inputs(&scenario, scenario.pricing.as_ref().unwrap(), &root()).unwrap();
    let result = run(&scenario, &inputs).unwrap();
    assert_eq!(
        price_run(&result, &pricing, &proof).unwrap(),
        price_run_unvalidated(&result, &pricing).unwrap()
    );
}

#[test]
fn a_copy_with_one_capacity_changed_and_the_name_kept_is_refused_a_price() {
    let text = std::fs::read_to_string(root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let edited = text.replacen("capacity_gw = 14.7", "capacity_gw = 15.7", 1);
    assert_ne!(edited, text, "the capacity line moved; fix this test");
    let copy = Scenario::from_toml_str(&edited).unwrap();
    assert_eq!(copy.name, "GB-2024-reference");
    let err = offer_prices(&copy).unwrap_err();
    assert!(matches!(err, GridError::PriceNotOffered { .. }), "{err:?}");
}

#[test]
fn a_comment_added_to_the_2024_file_does_not_take_its_price_away() {
    let text = std::fs::read_to_string(root().join("scenarios/gb-2024-reference.toml")).unwrap();
    let copy = Scenario::from_toml_str(&format!("# a note\n{text}")).unwrap();
    assert!(offer_prices(&copy).is_ok());
}
