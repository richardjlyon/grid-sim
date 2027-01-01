//! F-17: the split of a store's size by timescale follows the windows
//! chosen, so it is reported against its windows. These tests are the
//! library's side: the words that name each band's windows, and the one
//! sentence that says the split follows them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use grid_adequacy::{Band, BandAttribution, SPLIT_FOLLOWS_WINDOWS, StorageAttribution};
use grid_core::analysis::DecompositionWindows;
use grid_core::units::{Duration, Energy};

fn attribution(windows: DecompositionWindows) -> StorageAttribution {
    let gwh = Energy::gigawatt_hours;
    let band = |band, value| BandAttribution {
        band,
        requirement: gwh(value),
    };
    StorageAttribution {
        windows,
        total: gwh(100.0),
        level_requirements: [gwh(100.0), gwh(90.0), gwh(40.0), gwh(0.0)],
        bands: [
            band(Band::Diurnal, 10.0),
            band(Band::Synoptic, 50.0),
            band(Band::Seasonal, 40.0),
            band(Band::InterAnnual, 0.0),
        ],
    }
}

#[test]
fn each_band_names_the_window_lengths_that_define_it() {
    let standard = attribution(DecompositionWindows::standard());
    assert_eq!(standard.band_window(Band::Diurnal), "faster than 24 h");
    assert_eq!(standard.band_window(Band::Synoptic), "24 h to 14 d");
    assert_eq!(standard.band_window(Band::Seasonal), "14 d to 365 d");
    assert_eq!(standard.band_window(Band::InterAnnual), "slower than 365 d");

    let week = attribution(DecompositionWindows {
        diurnal: Duration::hours(24.0),
        synoptic: Duration::hours(7.0 * 24.0),
        seasonal: Duration::hours(365.0 * 24.0),
    });
    assert_eq!(week.band_window(Band::Synoptic), "24 h to 7 d");
    assert_eq!(week.band_window(Band::Seasonal), "7 d to 365 d");
}

#[test]
fn one_sentence_says_the_split_follows_the_windows_chosen() {
    assert!(SPLIT_FOLLOWS_WINDOWS.contains("follows the windows chosen"));
    assert_eq!(
        SPLIT_FOLLOWS_WINDOWS.matches(". ").count(),
        0,
        "one sentence"
    );
}
