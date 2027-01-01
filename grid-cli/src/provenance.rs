//! Checks on the reproducibility identity
//! `results = f(scenario, data-pack checksum, engine git hash)` (ADR-5)
//! before a command does any work (M-13).
//!
//! - **Inputs.** A trace outside every manifested pack tree has no
//!   checksum to be held to. It used to run in silence; it is now refused
//!   unless `--allow-unpinned-inputs` is given, and then warned about and
//!   marked `UNPINNED` beside its hash in every artefact.
//! - **Engine.** A binary built where git was unavailable, or from a
//!   modified tree, says so on stderr each time it is used.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use grid_core::integrity::{PackStatus, pack_status};
use grid_core::scenario::Scenario;

/// Set once, from the command line, before any subcommand runs.
static ALLOW_UNPINNED: AtomicBool = AtomicBool::new(false);

/// Record the `--allow-unpinned-inputs` flag.
pub(crate) fn allow_unpinned_inputs(allow: bool) {
    ALLOW_UNPINNED.store(allow, Ordering::Relaxed);
}

/// Whether no committed manifest tree governs this input.
pub(crate) fn is_unpinned(path: &Path) -> Result<bool, String> {
    Ok(pack_status(path).map_err(|e| e.to_string())? == PackStatus::Ungoverned)
}

/// Load a scenario for a command that will compute with it: refuse
/// unpinned inputs before any of them is read.
pub(crate) fn load_scenario(path: &Path, base_dir: &Path) -> Result<Scenario, String> {
    let scenario = Scenario::load(path).map_err(|e| e.to_string())?;
    let mut unpinned = Vec::new();
    for rel in crate::run::scenario_input_paths(&scenario) {
        if is_unpinned(&base_dir.join(&rel))? {
            unpinned.push(rel);
        }
    }
    if unpinned.is_empty() {
        return Ok(scenario);
    }
    let list = unpinned.join(", ");
    if !ALLOW_UNPINNED.load(Ordering::Relaxed) {
        return Err(format!(
            "no data-pack manifest pins these inputs: {list}. Results from them cannot be \
             reproduced from a checksum. Put the files in the pack tree with a manifest entry, \
             or pass --allow-unpinned-inputs to run anyway and mark them in the outputs"
        ));
    }
    eprintln!("warning: unpinned inputs, marked UNPINNED in the outputs: {list}");
    Ok(scenario)
}

/// Warn when the embedded engine hash does not name a clean commit.
pub(crate) fn warn_if_engine_unidentified() {
    let hash = env!("GRID_ENGINE_GIT_HASH");
    if hash.starts_with("unknown") {
        eprintln!(
            "warning: engine_git_hash is {hash}: git was unavailable when this binary was \
             built, so its outputs do not identify the engine"
        );
    } else if hash.ends_with("-dirty") {
        eprintln!("warning: engine_git_hash is {hash}: this binary was built from a modified tree");
    }
}
