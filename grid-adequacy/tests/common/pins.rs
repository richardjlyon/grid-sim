//! The pinned numbers, in one data file: `tests/pins.toml`.
//!
//! A test names a pin and hands over what it measured; the check is the
//! same exact comparison the literals used to make. Keeping the values in
//! one file means a deliberate change moves them in one reviewable diff.
//!
//! Re-pinning is never automatic. `scripts/repin.py` runs the tests with
//! `GRIDSIM_PIN_LOG` set, which makes them RECORD old and new values
//! instead of failing; it then lists every move, and writes the file only
//! when told to. `tools/test.sh` never sets the variable.
//!
//! Figures quoted in test comments carry their own date. The live value
//! is always the one in `pins.toml`.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;

const LOG_VARIABLE: &str = "GRIDSIM_PIN_LOG";

fn table() -> &'static BTreeMap<String, toml::Value> {
    static TABLE: OnceLock<BTreeMap<String, toml::Value>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../grid-adequacy/tests/pins.toml");
        let text = std::fs::read_to_string(&path).expect("tests/pins.toml is readable");
        toml::from_str(&text).expect("tests/pins.toml parses")
    })
}

/// True while `scripts/repin.py` is measuring. A test that needs a search
/// to find a new value runs it only then.
pub fn measuring() -> bool {
    std::env::var_os(LOG_VARIABLE).is_some()
}

fn record(key: &str, new: &toml::Value) {
    let path = std::env::var_os(LOG_VARIABLE).expect("checked by measuring()");
    let old = table()
        .get(key)
        .map_or("-".to_owned(), toml::Value::to_string);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("pin log opens");
    file.write_all(format!("{key}\t{old}\t{new}\n").as_bytes())
        .expect("pin log writes");
}

/// The pinned value itself, for a test that needs it as an input.
#[track_caller]
pub fn value(key: &str) -> f64 {
    match table().get(key) {
        Some(toml::Value::Float(v)) => *v,
        _ => panic!("no numeric pin named {key} in tests/pins.toml"),
    }
}

/// `measured` equals the pin `key` to within `tolerance`.
#[track_caller]
pub fn num(key: &str, measured: f64, tolerance: f64) {
    if measuring() {
        return record(key, &toml::Value::Float(measured));
    }
    let pinned = value(key);
    // Equal figures agree, infinite ones included ("no size serves all demand").
    assert!(
        measured == pinned || (measured - pinned).abs() <= tolerance,
        "PINNED {key} moved: measured {measured:?}, pinned {pinned:?}. Find out why first; \
         a deliberate change is re-pinned with scripts/repin.py and the publication gate"
    );
}

/// `measured` is exactly the pinned text (an instant, a year, a count).
#[track_caller]
pub fn text(key: &str, measured: impl ToString) {
    let measured = measured.to_string();
    if measuring() {
        return record(key, &toml::Value::String(measured));
    }
    let pinned = table()
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("no text pin named {key} in tests/pins.toml"));
    assert_eq!(measured, pinned, "PINNED {key} moved");
}
